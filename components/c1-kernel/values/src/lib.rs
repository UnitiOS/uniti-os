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
//! | **Keys** | The journal's references: a fact's identifier, `<action>/name`, `<action>/reason` |
//! | **What is kept** | The key, the position of the action that wrote it, and the value's writing (`kernel-journal`'s `value`) |
//! | **Durable** | Every group in one transaction, forced to the disk before the journal's records are written: a value is always there for a confirmed record |
//! | **A crash between the two** | Values of positions past the journal's last are of a group never confirmed: [`Values::forget_after`] removes them on opening |
//! | **What was confirmed** | With every group, in the same transaction, the position it follows: a confirmed one, so a journal that ends before it has lost records (F-15) |
//! | **Destroyed** (D-55; physical form, row 4) | A redacted value is replaced by [`REDACTED`], so that it is told from one missing; the old writing is overwritten in the file (`secure_delete`), and the file's log, where it was written first, emptied at once |
//! | **A chain found broken** | Noted until the whole chain holds again (D-240; F-30) |
//!
//! **The kernel's register** — its kind, its zone, one value or many per
//! address, whether it is searchable — is kept in the same file
//! (`register.rs`).

use std::cell::Cell;
use std::path::Path;

mod register;

use rusqlite::{Connection, OptionalExtension, params};

pub use register::{Kind, Property, Refused};
pub use rusqlite::Error;

/// The name in the register's table of the position last known confirmed.
const CONFIRMED: &str = "confirmed";

/// The name in the register's table of where the chain was found broken.
const BROKEN: &str = "chain_broken";

/// What is kept in place of a value destroyed by a redaction. No value is
/// written so.
pub const REDACTED: &str = r#"{"redacted":true}"#;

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

impl Values {
    /// Opens the store at `path`, made if it is not there.
    pub fn open(path: &Path) -> Result<Values, Error> {
        let db = Connection::open(path)?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "FULL")?;
        db.pragma_update(None, "secure_delete", "ON")?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS held_value (
                 key TEXT PRIMARY KEY NOT NULL,
                 position INTEGER NOT NULL,
                 value TEXT NOT NULL
             ) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS held_value_position ON held_value (position);",
        )?;
        db.execute_batch(register::TABLES)?;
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
            let mut insert =
                tx.prepare("INSERT INTO held_value (key, position, value) VALUES (?1, ?2, ?3)")?;
            for e in entries {
                insert.execute(params![e.key, position(e.position)?, e.value])?;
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

    /// The value kept under a key; `None` if there is none, or if what is
    /// kept is not text any more: one value damaged, not the store (F-21).
    pub fn get(&self, key: &str) -> Result<Option<String>, Error> {
        let text = self
            .db
            .prepare("SELECT value FROM held_value WHERE key = ?1")?
            .query_row(params![key], |row| {
                Ok(row.get_ref(0)?.as_str().ok().map(str::to_owned))
            })
            .optional()?;
        Ok(text.flatten())
    }

    /// Destroys the values under `keys`, redacted by the action at `by`, for
    /// good (D-55). Asked again, it does nothing more; stopped half way, it
    /// is asked again.
    pub fn destroy(&self, keys: &[&str], by: u64) -> Result<(), Error> {
        let tx = self.db.unchecked_transaction()?;
        for key in keys {
            let changed = tx
                .prepare(
                    "INSERT INTO held_value (key, position, value) VALUES (?1, ?2, ?3)
                     ON CONFLICT (key) DO UPDATE SET value = excluded.value
                     WHERE value <> excluded.value",
                )?
                .execute(params![key, position(by)?, REDACTED])?;
            if changed > 0 {
                self.unwiped.set(true);
            }
        }
        tx.commit()?;
        if self.unwiped.get() {
            wipe(&self.db)?;
            self.unwiped.set(false);
        }
        Ok(())
    }

    /// Notes that the chain was found broken, and where.
    pub fn note_broken(&self, place: &str) -> Result<(), Error> {
        register::set(&self.db, BROKEN, place)
    }

    /// Whether the chain was found broken and has not held since.
    pub fn was_broken(&self) -> Result<bool, Error> {
        Ok(self.setting(BROKEN)?.is_some())
    }

    /// The whole chain holds again.
    pub fn note_whole(&self) -> Result<(), Error> {
        self.db.execute(
            "DELETE FROM register_kernel WHERE name = ?1",
            params![BROKEN],
        )?;
        Ok(())
    }

    /// Removes the values written by positions past `last`: a group whose
    /// records never reached the journal. Gives how many were removed.
    pub fn forget_after(&mut self, last: u64) -> Result<usize, Error> {
        self.db.execute(
            "DELETE FROM held_value WHERE position > ?1",
            params![position(last)?],
        )
    }
}

#[cfg(test)]
mod tests {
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
        assert_eq!(v.get("a").unwrap().as_deref(), Some(r#"{"text":"a"}"#));
        assert_eq!(v.get("c").unwrap(), None);
    }

    #[test]
    fn a_value_whose_bytes_are_no_text_is_not_given() {
        let (_, mut v) = store("bytes");
        v.put(0, &[entry("a", 1), entry("b", 1)]).unwrap();
        for damaged in ["CAST(x'22ff22' AS TEXT)", "x'22ff22'"] {
            let sql = format!("UPDATE held_value SET value = {damaged} WHERE key = 'a'");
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

    #[test]
    fn a_value_destroyed_is_in_no_file() {
        let (path, mut v) = store("destroyed");
        let long = "Siti Rahmawati, ".repeat(2000);
        let mut entries: Vec<Entry> = (0..200).map(|n| entry(&format!("k{n}"), 1)).collect();
        entries[7].value = long.clone();
        entries[8].value = "Siti Rahmawati".into();
        v.put(0, &entries).unwrap();
        for _ in 0..2 {
            v.destroy(&["k7", "k8", "lost"], 2).unwrap();
            for key in ["k7", "k8", "lost"] {
                assert_eq!(v.get(key).unwrap().as_deref(), Some(REDACTED));
            }
        }
        assert!(v.get("k9").unwrap().unwrap().contains("k9"));
        for file in std::fs::read_dir(path.parent().unwrap()).unwrap() {
            let bytes = std::fs::read(file.unwrap().path()).unwrap();
            assert!(!bytes.windows(9).any(|w| w == b"Rahmawati"));
        }
    }

    #[test]
    fn values_of_a_group_never_confirmed_are_forgotten() {
        let (_, mut v) = store("forget");
        v.put(0, &[entry("a", 1)]).unwrap();
        v.put(1, &[entry("b", 2), entry("c", 3)]).unwrap();
        assert_eq!(v.forget_after(1).unwrap(), 2);
        assert!(v.get("a").unwrap().is_some() && v.get("c").unwrap().is_none());
    }
}
