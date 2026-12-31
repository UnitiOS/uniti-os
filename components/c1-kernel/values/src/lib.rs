//! **C1 — Kernel: the value store** (physical form, row 3): every value of
//! a fact, and every action's own words, kept apart from the journal, which
//! holds only references to them (D-117, F-2). Truth, like the journal: it
//! is backed up, never rebuilt.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c1-kernel/05-physical-form.md`,
//! "Physical form", the layers and rows 3 – 4; the seams of personal data in
//! `02-boundaries-and-life-cycle.md` (D-42). Stored in SQLite (D-151; the
//! guide, the stack of v1).
//!
//! | | |
//! |---|---|
//! | **Keys** | The journal's references: a fact's identifier, `<action>/name` and the action's other words |
//! | **What is kept** | The key, the position of the action that wrote it, and the value's writing (`kernel-journal`'s `value`) |
//! | **Durable** | Every group in one transaction, forced to the disk before the journal's records are written: a value is always there for a confirmed record |
//! | **A crash between the two** | Values of positions past the journal's last are of a group never confirmed: [`Values::forget_after`] removes them on opening |
//! | **What was confirmed** | With every group, in the same transaction, the position it follows: a confirmed one, so a journal that ends before it has lost records (F-15) |
//! | **Destroyed** (D-55; physical form, row 4) | A redacted value is written over **where it lies**, at its own length, and its key marked, so that it is told from one missing; the file's log, where it was written first, is emptied at once |
//!
//! **The kernel's register** — its kind, its zone, one value or many per
//! address, whether it is searchable — is kept in the same file
//! (`register.rs`).

use std::cell::Cell;
use std::path::Path;

mod register;

use rusqlite::{Connection, OptionalExtension, Statement, Transaction, params};

pub use register::{Kind, Property, Refused};
pub use rusqlite::Error;

/// The name in the register's table of the position last known confirmed.
const CONFIRMED: &str = "confirmed";

/// **A value is written once, and stays where it lies.** SQLite moves the
/// rows of a page when one is taken out, or comes between two others, and
/// may leave a copy behind that nothing finds again — `secure_delete` does
/// not reach it. So the values are rows only ever added at the end; one
/// forgotten or destroyed is written over with as many spaces, never taken
/// out. The keys, which come in any order, are a table of their own.
const TABLES: &str = "
    CREATE TABLE IF NOT EXISTS held_value (
        row INTEGER PRIMARY KEY,
        value TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS held_key (
        key TEXT PRIMARY KEY NOT NULL,
        position INTEGER NOT NULL,
        row INTEGER,
        redacted INTEGER NOT NULL
    ) WITHOUT ROWID;
    CREATE INDEX IF NOT EXISTS held_key_position ON held_key (position);";

/// The version of these tables, written at birth.
pub const FORMAT: &str = "1";

/// What is kept under a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    Value(String),
    /// Destroyed by a redaction (D-55).
    Redacted,
}

/// One organisation's value store.
#[derive(Debug)]
pub struct Values {
    db: Connection,
    /// The file's log may still hold a value destroyed.
    unwiped: Cell<bool>,
}

/// Empties the log of a database: what was overwritten in the file is in no
/// older copy of its pages either.
pub fn wipe(db: &Connection) -> Result<(), Error> {
    let busy: bool = db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
    if busy {
        let why = rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY);
        return Err(Error::SqliteFailure(why, None));
    }
    Ok(())
}

/// One value to keep: its key, the position of its action, its writing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub position: u64,
    pub value: String,
}

fn position(p: u64) -> Result<i64, Error> {
    i64::try_from(p).map_err(|_| Error::IntegralValueOutOfRange(1, i64::MAX))
}

/// Gets values, one after another ([`Values::getting`]).
pub struct Getting<'a>(Statement<'a>);

impl Getting<'_> {
    /// As [`Values::get`].
    pub fn get(&mut self, key: &str) -> Result<Option<Kept>, Error> {
        let kept = self.0.query_row(params![key], |row| {
            if row.get(0)? {
                return Ok(Some(Kept::Redacted));
            }
            let text = row.get_ref(1)?.as_str().ok().map(str::to_owned);
            Ok(text.map(Kept::Value))
        });
        Ok(kept.optional()?.flatten())
    }
}

impl Values {
    /// Opens the store at `path`, made if it is not there.
    pub fn open(path: &Path) -> Result<Values, Error> {
        let db = Connection::open(path)?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "FULL")?;
        db.pragma_update(None, "secure_delete", "ON")?;
        // No value is written to a temporary file outside the folder.
        db.pragma_update(None, "temp_store", "MEMORY")?;
        // Only in a new file: one of another format is left as it is.
        let made: bool =
            db.query_row("SELECT EXISTS (SELECT 1 FROM sqlite_master)", [], |row| {
                row.get(0)
            })?;
        if !made {
            let tx = db.unchecked_transaction()?;
            tx.execute_batch(TABLES)?;
            tx.execute_batch(register::TABLES)?;
            tx.commit()?;
        }
        // A crash may have come between destroying and emptying the log.
        wipe(&db)?;
        Ok(Values {
            db,
            unwiped: Cell::new(false),
        })
    }

    /// Keeps the values of one group, all or nothing, durably, and with them
    /// that position `follows`, the one the group follows, was confirmed. A
    /// key is never kept twice: the identifiers it is made of are used once.
    pub fn put(&mut self, follows: u64, entries: &[Entry]) -> Result<(), Error> {
        let tx = self.db.transaction()?;
        register::set(&tx, CONFIRMED, &follows.to_string())?;
        {
            let mut value = tx.prepare("INSERT INTO held_value (value) VALUES (?1)")?;
            let mut key = tx.prepare(
                "INSERT INTO held_key (key, position, row, redacted) VALUES (?1, ?2, ?3, 0)",
            )?;
            for e in entries {
                let row = value.insert(params![e.value])?;
                key.execute(params![e.key, position(e.position)?, row])?;
            }
        }
        tx.commit()
    }

    /// A position known to be confirmed, the last but the group after it; 0
    /// if none was noted.
    pub fn confirmed(&self) -> Result<u64, Error> {
        let noted = self.setting(CONFIRMED)?;
        Ok(noted.and_then(|p| p.parse().ok()).unwrap_or(0))
    }

    /// The last position a value was kept for; 0 if none.
    pub fn reach(&self) -> Result<u64, Error> {
        let reach: Option<i64> =
            self.db
                .query_row("SELECT max(position) FROM held_key", [], |row| row.get(0))?;
        Ok(reach.and_then(|p| u64::try_from(p).ok()).unwrap_or(0))
    }

    /// The keys of every value destroyed.
    pub fn destroyed(&self) -> Result<Vec<String>, Error> {
        self.db
            .prepare("SELECT key FROM held_key WHERE redacted = 1")?
            .query_map([], |row| row.get(0))?
            .collect()
    }

    /// What is kept under a key; `None` if there is nothing, or if it is not
    /// text any more: one value damaged, not the store (F-21).
    pub fn get(&self, key: &str) -> Result<Option<Kept>, Error> {
        self.getting()?.get(key)
    }

    /// To get many, one after another: the question is written once for all
    /// of them, which costs more than each answer.
    pub fn getting(&self) -> Result<Getting<'_>, Error> {
        let one = self.db.prepare(
            "SELECT k.redacted, v.value FROM held_key k
             LEFT JOIN held_value v ON v.row = k.row WHERE k.key = ?1",
        )?;
        Ok(Getting(one))
    }

    /// The position of the action that wrote a key, destroyed or not.
    pub fn position_of(&self, key: &str) -> Result<Option<u64>, Error> {
        let find = "SELECT position FROM held_key WHERE key = ?1";
        let found: Option<i64> = self
            .db
            .prepare(find)?
            .query_row(params![key], |row| row.get(0))
            .optional()?;
        Ok(found.and_then(|p| u64::try_from(p).ok()))
    }

    /// The key that ends in `ending`, if any, that the action wrote which
    /// wrote the value under `key`.
    pub fn beside(&self, key: &str, ending: &str) -> Result<Option<String>, Error> {
        self.db
            .prepare(
                "SELECT b.key FROM held_key a JOIN held_key b ON b.position = a.position
                 WHERE a.key = ?1 AND a.row IS NOT NULL
                 AND substr(b.key, -length(?2)) = ?2",
            )?
            .query_row(params![key, ending], |row| row.get(0))
            .optional()
    }

    /// Destroys the values under `keys`, redacted by the action at `by`, for
    /// good (D-55). Asked again, it does nothing more; stopped half way, it
    /// is asked again. *Stated openly:* how long a value was can still be
    /// seen in the file.
    pub fn destroy(&self, keys: &[&str], by: u64) -> Result<(), Error> {
        let tx = self.db.unchecked_transaction()?;
        for key in keys {
            let found: Option<(Option<i64>, bool)> = tx
                .prepare("SELECT row, redacted FROM held_key WHERE key = ?1")?
                .query_row(params![key], |row| Ok((row.get(0)?, row.get(1)?)))
                .optional()?;
            match found {
                Some((_, true)) => continue,
                Some((row, false)) => {
                    if let Some(row) = row {
                        write_over(&tx, row)?;
                    }
                    tx.prepare("UPDATE held_key SET redacted = 1 WHERE key = ?1")?
                        .execute(params![key])?;
                }
                // Missing, and not to be put back.
                None => {
                    tx.prepare(
                        "INSERT INTO held_key (key, position, row, redacted)
                         VALUES (?1, ?2, NULL, 1)",
                    )?
                    .execute(params![key, position(by)?])?;
                }
            }
            self.unwiped.set(true);
        }
        tx.commit()?;
        self.wipe()
    }

    fn wipe(&self) -> Result<(), Error> {
        if self.unwiped.get() {
            wipe(&self.db)?;
            self.unwiped.set(false);
        }
        Ok(())
    }

    /// Forgets the values written by positions past `last`: a group whose
    /// records never reached the journal. Gives how many were forgotten.
    pub fn forget_after(&mut self, last: u64) -> Result<usize, Error> {
        let last = position(last)?;
        let tx = self.db.transaction()?;
        let rows: Vec<Option<i64>> = tx
            .prepare("SELECT row FROM held_key WHERE position > ?1")?
            .query_map(params![last], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        for row in rows.iter().flatten() {
            write_over(&tx, *row)?;
        }
        tx.execute("DELETE FROM held_key WHERE position > ?1", params![last])?;
        tx.commit()?;
        // They are forgotten already: if the log cannot be emptied now, it is
        // with the next value destroyed, or on opening.
        self.unwiped.set(!rows.is_empty() || self.unwiped.get());
        let _ = self.wipe();
        Ok(rows.len())
    }
}

/// Writes spaces over a value where it lies: as many as it had bytes, so
/// that its row does not move.
fn write_over(tx: &Transaction<'_>, row: i64) -> Result<(), Error> {
    let length: Option<i64> = tx
        .prepare("SELECT length(CAST(value AS BLOB)) FROM held_value WHERE row = ?1")?
        .query_row(params![row], |r| r.get(0))
        .optional()?;
    let blank = " ".repeat(usize::try_from(length.unwrap_or(0)).unwrap_or(0));
    tx.prepare("UPDATE held_value SET value = ?1 WHERE row = ?2")?
        .execute(params![blank, row])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn entry(key: &str, position: u64) -> Entry {
        Entry {
            key: key.into(),
            position,
            value: format!(r#"{{"text":"{key}"}}"#),
        }
    }

    fn store(name: &str) -> (std::path::PathBuf, Values) {
        let dir = std::env::temp_dir().join(format!("uniti-values-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("values.sqlite");
        let v = Values::open(&path).unwrap();
        (path, v)
    }

    #[test]
    fn values_are_kept_and_found_again() {
        let (path, mut v) = store("kept");
        v.put(0, &[entry("a", 1), entry("b", 1)]).unwrap();
        v.put(1, &[]).unwrap();
        drop(v);
        let v = Values::open(&path).unwrap();
        assert_eq!(v.confirmed().unwrap(), 1, "noted with no value too");
        assert_eq!(
            v.get("a").unwrap(),
            Some(Kept::Value(r#"{"text":"a"}"#.into()))
        );
        assert_eq!(v.get("c").unwrap(), None);
    }

    #[test]
    fn a_value_whose_bytes_are_no_text_is_not_given() {
        let (_, mut v) = store("bytes");
        v.put(0, &[entry("a", 1), entry("b", 1)]).unwrap();
        for damaged in ["CAST(x'22ff22' AS TEXT)", "x'22ff22'"] {
            let sql = format!("UPDATE held_value SET value = {damaged} WHERE row = 1");
            v.db.execute(&sql, []).unwrap();
            assert_eq!(v.get("a").unwrap(), None, "{damaged}");
        }
        assert!(v.get("b").unwrap().is_some());
    }

    #[test]
    fn a_group_is_kept_all_or_nothing() {
        let (_, mut v) = store("group");
        v.put(0, &[entry("a", 1)]).unwrap();
        assert!(v.put(1, &[entry("b", 2), entry("a", 2)]).is_err());
        assert_eq!(v.get("b").unwrap(), None);
        assert_eq!(v.confirmed().unwrap(), 0);
    }

    /// Twenty thousand values under keys in no order, as real ones are, some
    /// groups forgotten on the way; then every second one destroyed. Each
    /// begins with a mark of its own, looked for in every file.
    #[test]
    fn a_value_destroyed_is_in_no_file() {
        let (path, mut v) = store("destroyed");
        let mut x = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let (mut kept, mut gone) = (Vec::new(), Vec::new());
        let mut last = 0;
        for group in 0..400 {
            let entries: Vec<Entry> = (0..50)
                .map(|n| {
                    let long = if n == 7 { 9000 } else { next() % 300 };
                    let fill = "z".repeat(usize::try_from(long).unwrap());
                    Entry {
                        key: format!("{:016x}", next()),
                        position: last + 1,
                        value: format!("{:016x}{fill}", next()),
                    }
                })
                .collect();
            v.put(last, &entries).unwrap();
            if group % 10 == 3 {
                v.forget_after(last).unwrap();
                gone.extend(entries);
            } else {
                last += 1;
                kept.extend(entries);
            }
        }
        let half: Vec<Entry> = kept.iter().step_by(2).cloned().collect();
        let keys: Vec<&str> = half.iter().map(|e| e.key.as_str()).collect();
        for some in keys.chunks(30).chain([&["lost"][..], &keys[..9]]) {
            v.destroy(some, last + 1).unwrap();
        }
        // Each lies where it lay, at its own length: no row moves.
        let spaces: i64 =
            v.db.query_row(
                "SELECT sum(length(value)) FROM held_value WHERE trim(value) = ''",
                [],
                |row| row.get(0),
            )
            .unwrap();
        gone.extend(half.iter().cloned());
        let length: usize = gone.iter().map(|e| e.value.len()).sum();
        assert_eq!(usize::try_from(spaces).unwrap(), length);
        let gone: HashSet<&[u8]> = gone.iter().map(|e| &e.value.as_bytes()[..16]).collect();
        for file in std::fs::read_dir(path.parent().unwrap()).unwrap() {
            let bytes = std::fs::read(file.unwrap().path()).unwrap();
            let left = bytes.windows(16).filter(|w| gone.contains(w)).count();
            assert_eq!(left, 0);
        }
        for key in keys.iter().chain(&["lost"]) {
            assert_eq!(v.get(key).unwrap(), Some(Kept::Redacted));
        }
        for e in kept.iter().skip(1).step_by(2) {
            let value = Some(Kept::Value(e.value.clone()));
            assert_eq!(v.get(&e.key).unwrap(), value);
        }
    }

    #[test]
    fn values_of_a_group_never_confirmed_are_forgotten() {
        let (path, mut v) = store("forget");
        v.put(0, &[entry("a", 1)]).unwrap();
        v.put(1, &[entry("b", 2), entry("c", 3)]).unwrap();
        assert_eq!(v.forget_after(1).unwrap(), 2);
        for file in std::fs::read_dir(path.parent().unwrap()).unwrap() {
            let bytes = std::fs::read(file.unwrap().path()).unwrap();
            assert!(!bytes.windows(10).any(|w| w == br#"{"text":"c"#));
        }
        assert!(v.get("a").unwrap().is_some() && v.get("c").unwrap().is_none());
    }
}
