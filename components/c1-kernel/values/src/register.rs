//! **The kernel's register** (D-46, D-364): what reading needs to know and
//! the kernel must not ask the model — kept in the same file as the values,
//! truth like them, backed up, never rebuilt.
//!
//! | Entry | Written by | Changes |
//! |---|---|---|
//! | The kind of the kernel (D-40) | Its birth (door 9) | Never |
//! | The default time zone, an offset such as `+07:00` (VALUE-10) | Its birth; its correction by the write gate (door 9) | Only while no fact has a date as its valid time (D-54) — checked by the kernel's store, which knows the facts |
//! | One value or many, per property address | The installation path, for every address a module version brings (door 9) | Never: changing it needs a new address (`form/04` §2.9). Written again the same, it is kept; written otherwise, refused |

use rusqlite::{OptionalExtension, params};

use crate::{Error, Values};

/// The kind of a kernel, fixed at its birth (D-40). A scenario is a layer
/// over the main kernel, not a kernel born in a folder of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Main,
    Test,
    Example,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Main => "main",
            Kind::Test => "test",
            Kind::Example => "example",
        }
    }

    fn parse(s: &str) -> Option<Kind> {
        [Kind::Main, Kind::Test, Kind::Example]
            .into_iter()
            .find(|k| k.as_str() == s)
    }
}

/// Why the register refused an entry.
#[derive(Debug)]
pub enum Refused {
    /// The kernel was born already; its kind never changes.
    Born,
    /// The number of values of an address never changes.
    Changed {
        address: String,
        many: bool,
    },
    Store(Error),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::Born => write!(f, "the kernel was born already"),
            Refused::Changed { address, many } => write!(
                f,
                "{address} holds {} value(s) already; changing it needs a new address",
                if *many { "many" } else { "one" }
            ),
            Refused::Store(e) => write!(f, "the value store: {e}"),
        }
    }
}

impl From<Error> for Refused {
    fn from(e: Error) -> Refused {
        Refused::Store(e)
    }
}

pub(crate) const TABLES: &str = "
    CREATE TABLE IF NOT EXISTS register_kernel (
        name TEXT PRIMARY KEY NOT NULL,
        value TEXT NOT NULL
    ) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS register_property (
        address TEXT PRIMARY KEY NOT NULL,
        many INTEGER NOT NULL
    ) WITHOUT ROWID;";

impl Values {
    fn setting(&self, name: &str) -> Result<Option<String>, Error> {
        self.db
            .prepare("SELECT value FROM register_kernel WHERE name = ?1")?
            .query_row(params![name], |row| row.get(0))
            .optional()
    }

    fn set(&self, name: &str, value: &str) -> Result<(), Error> {
        self.db.execute(
            "INSERT INTO register_kernel (name, value) VALUES (?1, ?2)
             ON CONFLICT (name) DO UPDATE SET value = excluded.value",
            params![name, value],
        )?;
        Ok(())
    }

    /// The kind written at birth; `None` if the kernel was never born. A
    /// kind this code does not know reads as `None` too.
    pub fn kind(&self) -> Result<Option<Kind>, Error> {
        Ok(self.setting("kind")?.as_deref().and_then(Kind::parse))
    }

    /// The default time zone, as an offset.
    pub fn zone(&self) -> Result<Option<String>, Error> {
        self.setting("zone")
    }

    /// Writes the kind and the zone of a kernel being born, together.
    pub fn birth(&mut self, kind: Kind, zone: &str) -> Result<(), Refused> {
        if self.setting("kind")?.is_some() {
            return Err(Refused::Born);
        }
        let tx = self.db.transaction().map_err(Refused::Store)?;
        for (name, value) in [("kind", kind.as_str()), ("zone", zone)] {
            tx.execute(
                "INSERT INTO register_kernel (name, value) VALUES (?1, ?2)",
                params![name, value],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Writes a corrected zone; the caller has checked that it may.
    pub fn correct_zone(&mut self, zone: &str) -> Result<(), Error> {
        self.set("zone", zone)
    }

    /// Whether an address holds many values; `None` if it was never
    /// registered.
    pub fn many(&self, address: &str) -> Result<Option<bool>, Error> {
        self.db
            .prepare("SELECT many FROM register_property WHERE address = ?1")?
            .query_row(params![address], |row| row.get(0))
            .optional()
    }

    /// Registers the number of values of addresses, all or nothing.
    pub fn register(&mut self, addresses: &[(String, bool)]) -> Result<(), Refused> {
        for (address, many) in addresses {
            if self.many(address)?.is_some_and(|held| held != *many) {
                return Err(Refused::Changed {
                    address: address.clone(),
                    many: !*many,
                });
            }
        }
        let tx = self.db.transaction()?;
        {
            let mut insert = tx.prepare(
                "INSERT INTO register_property (address, many) VALUES (?1, ?2)
                 ON CONFLICT (address) DO NOTHING",
            )?;
            for (address, many) in addresses {
                insert.execute(params![address, many])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> Values {
        let dir =
            std::env::temp_dir().join(format!("uniti-register-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Values::open(&dir.join("values.sqlite")).unwrap()
    }

    #[test]
    fn a_kernel_is_born_once() {
        let mut v = store("born");
        assert_eq!(v.kind().unwrap(), None);
        v.birth(Kind::Example, "+07:00").unwrap();
        assert!(matches!(v.birth(Kind::Main, "+00:00"), Err(Refused::Born)));
        assert_eq!(v.kind().unwrap(), Some(Kind::Example));
        v.correct_zone("+08:00").unwrap();
        assert_eq!(v.zone().unwrap().as_deref(), Some("+08:00"));
    }

    #[test]
    fn the_number_of_values_never_changes() {
        let mut v = store("many");
        let tags = ("alex/rental/tags".to_owned(), true);
        let name = ("alex/rental/name".to_owned(), false);
        v.register(&[tags.clone(), name.clone()]).unwrap();
        v.register(std::slice::from_ref(&tags)).unwrap();
        let other = ("alex/rental/other".to_owned(), false);
        let changed = v.register(&[other.clone(), (name.0.clone(), true)]);
        assert!(matches!(changed, Err(Refused::Changed { .. })));
        assert_eq!(v.many(&other.0).unwrap(), None, "all or nothing");
        assert_eq!(v.many(&tags.0).unwrap(), Some(true));
    }
}
