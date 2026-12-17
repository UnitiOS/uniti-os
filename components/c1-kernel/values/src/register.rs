//! **The kernel's register** (D-46, D-364): what reading needs to know and
//! the kernel must not ask the model — kept in the same file as the values,
//! truth like them, backed up, never rebuilt.
//!
//! | Entry | Written by | Changes |
//! |---|---|---|
//! | The kind of the kernel (D-40) | Its birth (door 9) | Never |
//! | The default time zone, an offset such as `+07:00` (VALUE-10) | Its birth; its correction by the write gate (door 9) | Only while no fact has a date as its valid time (D-54) — checked by the kernel's store, which knows the facts |
//! | One value or many, per property address | The installation path, for every address a module version brings (door 9); the property *type*, which no module brings, at birth: many (`form/04` §2.5; F-30) | Never: changing it needs a new address (`form/04` §2.9). Written again the same, it is kept; written otherwise, refused |
//! | The last position known to be confirmed (F-15) | Every group added, with its values | With every group |
//! | Whether a property is **searchable**, per address (D-198; F-6) | The installation path, with the number of values (door 9) | With any version: the last written holds, and the search index follows it |

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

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

/// What the register holds of one property address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Property {
    pub address: String,
    /// One value (`false`) or many (`true`).
    pub many: bool,
    /// Marked `searchable` in its module: its text is in the search index.
    pub searchable: bool,
}

impl Property {
    pub fn new(address: &str, many: bool, searchable: bool) -> Property {
        Property {
            address: address.to_owned(),
            many,
            searchable,
        }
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
    /// One call says both of an address: one value, and many.
    Twice(String),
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
            Refused::Twice(address) => write!(f, "{address} is given as one value and as many"),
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
        many INTEGER NOT NULL,
        searchable INTEGER NOT NULL
    ) WITHOUT ROWID;";

/// Writes one entry of the kernel's own.
pub(crate) fn set(db: &Connection, name: &str, value: &str) -> Result<(), Error> {
    db.prepare(
        "INSERT INTO register_kernel (name, value) VALUES (?1, ?2)
         ON CONFLICT (name) DO UPDATE SET value = excluded.value",
    )?
    .execute(params![name, value])?;
    Ok(())
}

impl Values {
    pub(crate) fn setting(&self, name: &str) -> Result<Option<String>, Error> {
        self.db
            .prepare("SELECT value FROM register_kernel WHERE name = ?1")?
            .query_row(params![name], |row| row.get(0))
            .optional()
    }

    /// The kind written at birth; `None` if the kernel was never born. A
    /// kind this code does not know reads as `None` too.
    pub fn kind(&self) -> Result<Option<Kind>, Error> {
        Ok(self.setting("kind")?.as_deref().and_then(Kind::parse))
    }

    /// The version of the value store's tables; `None` if none was written.
    pub fn format(&self) -> Result<Option<String>, Error> {
        self.setting("format")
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
        let entries = [
            ("format", crate::FORMAT),
            ("kind", kind.as_str()),
            ("zone", zone),
        ];
        for (name, value) in entries {
            tx.execute(
                "INSERT INTO register_kernel (name, value) VALUES (?1, ?2)",
                params![name, value],
            )?;
        }
        tx.execute(
            "INSERT INTO register_property (address, many, searchable) VALUES (?1, 1, 0)",
            params![kernel_form::TYPE_PROPERTY],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Writes a corrected zone; the caller has checked that it may.
    pub fn correct_zone(&mut self, zone: &str) -> Result<(), Error> {
        set(&self.db, "zone", zone)
    }

    /// Whether an address holds many values; `None` if it was never
    /// registered.
    pub fn many(&self, address: &str) -> Result<Option<bool>, Error> {
        self.db
            .prepare("SELECT many FROM register_property WHERE address = ?1")?
            .query_row(params![address], |row| row.get(0))
            .optional()
    }

    /// Registers properties, all or nothing: the number of values never
    /// changes; the mark `searchable` takes the value written last.
    pub fn register(&mut self, properties: &[Property]) -> Result<(), Refused> {
        let mut given: HashMap<&str, bool> = HashMap::new();
        for p in properties {
            if given
                .insert(&p.address, p.many)
                .is_some_and(|m| m != p.many)
            {
                return Err(Refused::Twice(p.address.clone()));
            }
            if self.many(&p.address)?.is_some_and(|held| held != p.many) {
                return Err(Refused::Changed {
                    address: p.address.clone(),
                    many: !p.many,
                });
            }
        }
        let tx = self.db.transaction()?;
        {
            let mut insert = tx.prepare(
                "INSERT INTO register_property (address, many, searchable) VALUES (?1, ?2, ?3)
                 ON CONFLICT (address) DO UPDATE SET searchable = excluded.searchable",
            )?;
            for p in properties {
                insert.execute(params![p.address, p.many, p.searchable])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The addresses marked `searchable`, in order.
    pub fn searchable(&self) -> Result<Vec<String>, Error> {
        self.db
            .prepare("SELECT address FROM register_property WHERE searchable ORDER BY address")?
            .query_map([], |row| row.get(0))?
            .collect()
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
        let tags = Property::new("alex/rental/tags", true, false);
        let name = Property::new("alex/rental/name", false, false);
        v.register(&[tags.clone(), name.clone()]).unwrap();
        v.register(std::slice::from_ref(&tags)).unwrap();
        let other = Property::new("alex/rental/other", false, false);
        let changed = v.register(&[other.clone(), Property::new(&name.address, true, false)]);
        assert!(matches!(changed, Err(Refused::Changed { .. })));
        assert_eq!(v.many(&other.address).unwrap(), None, "all or nothing");
        assert_eq!(v.many(&tags.address).unwrap(), Some(true));
        let both = v.register(&[
            Property::new("alex/rental/new", true, false),
            Property::new("alex/rental/new", false, false),
        ]);
        assert!(matches!(both, Err(Refused::Twice(_))));
        assert_eq!(v.many("alex/rental/new").unwrap(), None);
    }

    #[test]
    fn the_mark_searchable_follows_the_last_version() {
        let mut v = store("searchable");
        let name = |searchable| Property::new("alex/rental/name", false, searchable);
        v.register(&[name(true), Property::new("alex/rental/tags", true, false)])
            .unwrap();
        assert_eq!(v.searchable().unwrap(), ["alex/rental/name"]);
        v.register(&[name(false)]).unwrap();
        assert!(v.searchable().unwrap().is_empty());
    }
}
