//! **The search index** (physical form, "search by written values"; door 11;
//! D-122, D-198, D-364; F-6): the text values of the properties the
//! register marks `searchable`, for finding where to start — "which Budi?".
//! Derived like the rest of the indexes, rebuilt from the journal and the
//! value store.
//!
//! | Table | Holds |
//! |---|---|
//! | `indexed_searchable` | The addresses the index was built for — the register's marks, as last followed |
//! | `indexed_searched` | One row per text value searched: its fact, entity, property, and the text as written |
//! | `indexed_text` | The text folded as matching folds it, in SQLite's full-text search with the tokenizer `trigram` — case folded, any three letters in a row found without reading every value |
//!
//! **It keeps only what can still hold at the latest *R*.** A correction, a
//! retraction, or a redaction takes the fact it touches out; a replacement
//! or an ending does not, since the old value still holds before it —
//! reading at *T* decides. A redacted value leaves no trace: SQLite's
//! `secure_delete`, and the full-text index's own, overwrite it in the file.
//!
//! **Matching**, with letters folded to small — `İ` to `i`, and the two small
//! forms of sigma to one, so that a word is found however it was typed —:
//! **exact** — the whole value;
//! **the start of a word** — after the start or a sign that is not a letter
//! or a digit; **a part of a word** — anywhere. A text of three letters or
//! more is looked up; a shorter one reads the values of the properties
//! asked. No tolerance of typing errors in v1 (D-122).

use std::collections::BTreeSet;

use kernel_form::{Fact, FactKind, Id, Value};
use rusqlite::{Transaction, params};

use crate::{Error, Index, id};

pub(crate) const TABLES: &str = "
    CREATE TABLE IF NOT EXISTS indexed_searchable (
        address TEXT PRIMARY KEY NOT NULL
    ) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS indexed_searched (
        row INTEGER PRIMARY KEY,
        fact TEXT NOT NULL UNIQUE,
        entity TEXT NOT NULL,
        property TEXT NOT NULL,
        written TEXT NOT NULL
    );
    CREATE INDEX IF NOT EXISTS indexed_searched_property ON indexed_searched (property);
    CREATE VIRTUAL TABLE IF NOT EXISTS indexed_text USING fts5 (folded, tokenize = 'trigram');";

pub(crate) const DROP: &str = "
    DROP TABLE IF EXISTS indexed_searchable;
    DROP TABLE IF EXISTS indexed_searched;
    DROP TABLE IF EXISTS indexed_text;";

/// Set once when the tables are made: a deleted text is overwritten in the
/// full-text index too.
pub(crate) const SECURE: &str =
    "INSERT INTO indexed_text (indexed_text, rank) VALUES ('secure-delete', 1)";

/// The search index copied to new tables, the old dropped (`write_anew` of
/// the indexes).
pub(crate) fn write_anew(tx: &Transaction<'_>) -> Result<(), Error> {
    tx.execute_batch(
        "ALTER TABLE indexed_searched RENAME TO before_searched;
         DROP INDEX indexed_searched_property;
         ALTER TABLE indexed_text RENAME TO before_text;",
    )?;
    tx.execute_batch(TABLES)?;
    tx.execute(SECURE, [])?;
    tx.execute_batch(
        "INSERT INTO indexed_searched (row, fact, entity, property, written)
             SELECT row, fact, entity, property, written FROM before_searched ORDER BY row;
         INSERT INTO indexed_text (rowid, folded)
             SELECT rowid, folded FROM before_text ORDER BY rowid;
         DROP TABLE before_searched;
         DROP TABLE before_text;",
    )
}

/// The kind of match (D-122).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Match {
    /// The whole value.
    Exact,
    /// The start of a word: "budi" finds "Pak Budiman".
    WordStart,
    /// Any part of a word: "iman" finds "Budiman".
    Part,
}

/// A text value that matches, before reading decides whether it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub fact: Id,
    pub entity: Id,
    pub property: String,
    /// How well it matches: an exact match first, then the start of a word.
    pub rank: Match,
    pub written: String,
}

/// How `written` matches `asked`, both folded; `None` if it does not.
fn how(written: &str, asked: &str) -> Option<Match> {
    if written == asked {
        return Some(Match::Exact);
    }
    let mut part = false;
    for (i, _) in written.match_indices(asked) {
        let starts = written[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        if starts {
            return Some(Match::WordStart);
        }
        part = true;
    }
    part.then_some(Match::Part)
}

/// How a text matches another, letters folded to small; `None` if it does
/// not. Nothing matches an empty text.
pub fn matches(written: &str, asked: &str) -> Option<Match> {
    let asked = fold(asked);
    (!asked.is_empty())
        .then(|| how(&fold(written), &asked))
        .flatten()
}

fn fold(s: &str) -> String {
    s.to_lowercase().replace("i\u{307}", "i").replace('ς', "σ")
}

impl Index {
    /// The addresses the search index follows.
    pub fn searchable(&self) -> &BTreeSet<String> {
        &self.searchable
    }

    /// Follows the register's marks. A mark taken away removes the values
    /// at once, whatever comes of the rest. A mark added to a property that
    /// has facts needs the values of the past: no mark is added yet, and it
    /// gives `true` — the caller builds the indexes again, following `wanted`
    /// ([`Index::build_again`]). So they never follow a mark whose values
    /// they lack.
    pub fn follow(&mut self, wanted: &BTreeSet<String>) -> Result<bool, Error> {
        let tx = self.db.transaction()?;
        let mut past = false;
        for added in wanted.difference(&self.searchable) {
            past |= tx
                .prepare("SELECT EXISTS (SELECT 1 FROM indexed_fact WHERE property = ?1)")?
                .query_row(params![added], |row| row.get::<_, bool>(0))?;
        }
        for gone in self.searchable.difference(wanted) {
            tx.execute(
                "DELETE FROM indexed_text WHERE rowid IN
                 (SELECT row FROM indexed_searched WHERE property = ?1)",
                params![gone],
            )?;
            tx.execute(
                "DELETE FROM indexed_searched WHERE property = ?1",
                params![gone],
            )?;
        }
        tx.execute("DELETE FROM indexed_searchable", [])?;
        let followed: BTreeSet<String> = if past {
            self.searchable.intersection(wanted).cloned().collect()
        } else {
            wanted.clone()
        };
        write_searchable(&tx, &followed)?;
        tx.commit()?;
        self.searchable = followed;
        Ok(past)
    }

    pub(crate) fn read_searchable(&mut self) -> Result<(), Error> {
        self.searchable = self
            .db
            .prepare("SELECT address FROM indexed_searchable")?
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(())
    }

    /// The text values of `properties` that match `text` at least as well
    /// as `matching`, best first; then by the value, the entity, the
    /// property. Whether each still holds is for reading to say.
    pub fn search(
        &self,
        text: &str,
        matching: Match,
        properties: &[String],
    ) -> Result<Vec<Candidate>, Error> {
        let asked = fold(text);
        if asked.is_empty() {
            return Ok(Vec::new());
        }
        let looked_up = asked.chars().count() >= 3;
        let sql = if looked_up {
            "SELECT s.fact, s.entity, s.written
             FROM indexed_text t JOIN indexed_searched s ON s.row = t.rowid
             WHERE indexed_text MATCH ?2 AND s.property = ?1"
        } else {
            "SELECT s.fact, s.entity, s.written FROM indexed_searched s WHERE s.property = ?1"
        };
        // One phrase: the trigrams of the whole text, in a row.
        let phrase = format!("\"{}\"", asked.replace('"', "\"\""));
        let mut q = self.db.prepare(sql)?;
        let mut out = Vec::new();
        for property in properties {
            let rows = if looked_up {
                q.query_map(params![property, phrase], read)?
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                q.query_map(params![property], read)?
                    .collect::<Result<Vec<_>, _>>()?
            };
            for (fact, entity, written) in rows {
                let Some(rank) = how(&fold(&written), &asked) else {
                    continue;
                };
                if rank <= matching {
                    out.push(Candidate {
                        fact: id(&fact)?,
                        entity: id(&entity)?,
                        property: property.clone(),
                        rank,
                        written,
                    });
                }
            }
        }
        out.sort_by(|a, b| {
            (a.rank, fold(&a.written), &a.entity, &a.property, &a.fact).cmp(&(
                b.rank,
                fold(&b.written),
                &b.entity,
                &b.property,
                &b.fact,
            ))
        });
        Ok(out)
    }
}

/// Notes the addresses the search index follows.
pub(crate) fn write_searchable(
    tx: &Transaction<'_>,
    searchable: &BTreeSet<String>,
) -> Result<(), Error> {
    for address in searchable {
        tx.execute(
            "INSERT OR IGNORE INTO indexed_searchable (address) VALUES (?1)",
            params![address],
        )?;
    }
    Ok(())
}

fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<(String, String, String)> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
}

/// Takes one fact into the search index, or a fact it touches out.
pub(crate) fn add_fact(
    tx: &Transaction<'_>,
    searchable: &BTreeSet<String>,
    f: &Fact,
) -> Result<(), Error> {
    let touches = matches!(
        f.kind,
        FactKind::Correction | FactKind::Retraction | FactKind::Redaction
    );
    if let (true, Some(target)) = (touches, &f.target) {
        tx.prepare(
            "DELETE FROM indexed_text WHERE rowid IN
             (SELECT row FROM indexed_searched WHERE fact = ?1)",
        )?
        .execute(params![target.as_str()])?;
        tx.prepare("DELETE FROM indexed_searched WHERE fact = ?1")?
            .execute(params![target.as_str()])?;
    }
    if let Some(Value::Text { text, .. }) = &f.value
        && searchable.contains(&f.property)
    {
        tx.prepare(
            "INSERT INTO indexed_searched (fact, entity, property, written)
             VALUES (?1, ?2, ?3, ?4)",
        )?
        .execute(params![f.id.as_str(), f.entity.as_str(), f.property, text])?;
        tx.prepare("INSERT INTO indexed_text (rowid, folded) VALUES (?1, ?2)")?
            .execute(params![tx.last_insert_rowid(), fold(text)])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_with_two_small_forms_are_one() {
        assert_eq!(matches("İstanbul", "istanbul"), Some(Match::Exact));
        assert_eq!(matches("ΟΔΟΣ ΑΒ", "οδος"), Some(Match::WordStart));
        assert_eq!(matches("οδος", "ΔΟΣ"), Some(Match::Part));
    }

    #[test]
    fn words_start_after_a_sign() {
        assert_eq!(how("budi", "budi"), Some(Match::Exact));
        assert_eq!(how("pak budiman", "budi"), Some(Match::WordStart));
        assert_eq!(how("o'budi", "budi"), Some(Match::WordStart));
        assert_eq!(how("abudi budiman", "budi"), Some(Match::WordStart));
        assert_eq!(how("budiman", "iman"), Some(Match::Part));
        assert_eq!(how("bdui", "budi"), None);
    }
}
