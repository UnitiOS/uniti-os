//! **C1 — Kernel: the derived indexes** (physical form, row 11): what makes
//! reading fast, rebuilt from the journal and the value store at any time,
//! never backed up, never truth (D-117, D-142).
//!
//! Specification (v1.0.6): `specification/spec/3-components/c1-kernel/05-physical-form.md`,
//! row 11, paths 1, 2, 7, and "search by written values"; `04-doors.md`,
//! doors 2, 3, 4, 5, 10, 11, and finding an action by its actor and request key
//! (D-28, D-48, D-122, D-198, D-364; F-6). In SQLite (D-151), the file
//! `index.sqlite` of the organisation's folder.
//!
//! | Table | One row per | Serves |
//! |---|---|---|
//! | `indexed_action` | Action: its position, identifier, actor, request key, recorded time, and its frame — the action without its facts and what it proposes, written as in the journal | Provenance; the guard's knowledge of actions; finding an action by actor and request key |
//! | `indexed_fact` | Fact, keyed by entity, property, position, place — **the per-entity index** | Doors 2, 4, 5; the guard's knowledge of facts and entities |
//! | — its indexes by property | The same, keyed by property, then entity; and by property, then position | Door 3; the last fact of a property (door 2) |
//! | `indexed_type` | Type fact, keyed by the concept it names, then its entity; by none where what it names is not known | Door 3, the entities of a concept: what is of another costs nothing (F-97) |
//! | `indexed_reference` | Fact whose value refers to an entity, keyed by the entity referred to | Door 10 |
//! | `indexed_named` | Entity an action names as its actor, its approver, the one acted for, or its task | The guard: one identifier, one thing (F-1, 2) |
//! | `indexed_proposed` | Fact proposed, by its identifier alone (F-61) | The guard: one identifier, one thing. **Of what is proposed, only these and the files it names are here**, so no door that reads what holds finds it |
//! | `indexed_attachment` | File an action names, or proposes to name, with the action's position | Door 7: a file's holders (D-306); keeping a file named |
//! | `indexed_searchable`, `indexed_searched`, `indexed_text` | Text value of a property marked `searchable` | Door 11 (`search.rs`) |
//! | `indexed_unread` | Fact whose value the value store did not give, unless redacted | Doors 10 and 11 refuse rather than leave it out in silence (F-21) |
//! | `indexed_mark` | The format of these tables, and the last position taken | Catching up, rebuilding |
//!
//! **No value is kept here** but the identifier a reference names, the
//! concept a type names, and the text of a searchable property: the rest
//! stays in the value store (D-42). A redaction removes the reference, the
//! concept, and the text of the fact it redacts,
//! overwritten in the file (`secure_delete`), and empties the file's log,
//! which held them too (D-55). **The tables that held them are then written
//! anew** (physical form, row 4; F-30): SQLite moves the rows of a page as
//! others come and go, and may leave a copy behind that `secure_delete` does
//! not reach — 35 of 55,000 texts were found again —; a table dropped is
//! overwritten whole. This takes time with the number of texts held, at every
//! group that redacts, and with the number of references when one of them was
//! redacted, or a type; once for all the groups taken in catching up ([`Index::finish`]).
//!
//! **It follows the journal**: a group is added once its records are on the
//! disk, with no wait of its own for the disk (path 1). What it lacks after a
//! crash is taken again from the journal on opening; a format this code does
//! not write is dropped and built again. Indexes of this format are built
//! again **beside the old, then swapped** (path 7): in one transaction, so
//! that one that cannot be finished leaves the old as they were.

mod held;
mod search;

use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::Path;

use kernel_form::{Action, Fact, FactKind, Fingerprint, Id, TYPE_PROPERTY, Time, Value};
use rusqlite::{Connection, OptionalExtension, Statement, StatementStatus, Transaction, params};

pub use held::Snapshot;
pub use rusqlite::Error;
pub use search::{Candidate, Match, matches};

/// The version of these tables. Another one is dropped and built again.
pub const FORMAT: &str = "11";

/// Under what a type fact stands whose concept is not known: not read, or
/// redacted. Its entity may be of any (F-97).
const NOT_KNOWN: &str = "";

/// The mark of what is still to be written anew.
const ANEW: &str = "anew";

const REFERENCES: &str = "
    CREATE TABLE IF NOT EXISTS indexed_reference (
        referred TEXT NOT NULL,
        entity TEXT NOT NULL,
        property TEXT NOT NULL,
        fact TEXT NOT NULL,
        PRIMARY KEY (referred, entity, property, fact)
    ) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS indexed_type (
        concept TEXT NOT NULL,
        entity TEXT NOT NULL,
        fact TEXT NOT NULL,
        PRIMARY KEY (concept, entity, fact)
    ) WITHOUT ROWID;";

const TABLES: &str = "
    CREATE TABLE IF NOT EXISTS indexed_mark (
        name TEXT PRIMARY KEY NOT NULL,
        value TEXT NOT NULL
    ) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS indexed_action (
        position INTEGER PRIMARY KEY NOT NULL,
        id TEXT NOT NULL UNIQUE,
        actor TEXT NOT NULL,
        request_key TEXT,
        recorded INTEGER NOT NULL,
        frame BLOB NOT NULL
    );
    CREATE INDEX IF NOT EXISTS indexed_action_request
        ON indexed_action (actor, request_key) WHERE request_key IS NOT NULL;
    CREATE TABLE IF NOT EXISTS indexed_fact (
        entity TEXT NOT NULL,
        property TEXT NOT NULL,
        position INTEGER NOT NULL,
        place INTEGER NOT NULL,
        id TEXT NOT NULL UNIQUE,
        kind TEXT NOT NULL,
        valid TEXT NOT NULL,
        target TEXT,
        version TEXT NOT NULL,
        recorded INTEGER NOT NULL,
        PRIMARY KEY (entity, property, position, place)
    ) WITHOUT ROWID;
    CREATE INDEX IF NOT EXISTS indexed_fact_property ON indexed_fact (property);
    CREATE INDEX IF NOT EXISTS indexed_fact_last ON indexed_fact (property, position, place);
    CREATE INDEX IF NOT EXISTS indexed_fact_valid ON indexed_fact (valid);
    CREATE INDEX IF NOT EXISTS indexed_reference_fact ON indexed_reference (fact);
    CREATE INDEX IF NOT EXISTS indexed_type_fact ON indexed_type (fact);
    CREATE TABLE IF NOT EXISTS indexed_named (
        entity TEXT PRIMARY KEY NOT NULL
    ) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS indexed_proposed (
        fact TEXT PRIMARY KEY NOT NULL
    ) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS indexed_attachment (
        fingerprint TEXT NOT NULL,
        position INTEGER NOT NULL,
        PRIMARY KEY (fingerprint, position)
    ) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS indexed_unread (
        fact TEXT PRIMARY KEY NOT NULL,
        position INTEGER NOT NULL,
        entity TEXT NOT NULL,
        property TEXT NOT NULL
    ) WITHOUT ROWID;";

const DROP: &str = "
    DROP TABLE IF EXISTS indexed_mark;
    DROP TABLE IF EXISTS indexed_action;
    DROP TABLE IF EXISTS indexed_fact;
    DROP TABLE IF EXISTS indexed_reference;
    DROP TABLE IF EXISTS indexed_type;
    DROP TABLE IF EXISTS indexed_named;
    DROP TABLE IF EXISTS indexed_proposed;
    DROP TABLE IF EXISTS indexed_attachment;
    DROP TABLE IF EXISTS indexed_unread;";

/// A fact taken without its value, and not redacted: what its value refers
/// to, or says, the indexes do not know (F-21).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub fact: Id,
    pub position: u64,
    pub entity: Id,
    pub property: String,
}

/// The indexes being built again beside the ones in use
/// ([`Index::build_again`]).
pub struct Building<'a> {
    tx: &'a Transaction<'a>,
    searchable: &'a BTreeSet<String>,
    anew: Cell<Option<Anew>>,
}

/// What was redacted, so what is to be written anew: the texts — one taken
/// out before, by a correction, may have left a copy too —, or the
/// references and the types with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Anew {
    Texts,
    All,
}

impl Anew {
    fn name(self) -> &'static str {
        match self {
            Anew::Texts => "texts",
            Anew::All => "all",
        }
    }
}

impl Building<'_> {
    /// Takes the next action, as [`Index::add`] does.
    pub fn take(&self, position: u64, a: &Action) -> Result<(), Error> {
        let anew = add_action(self.tx, self.searchable, position, a)?;
        self.anew.set(self.anew.get().max(anew));
        Ok(())
    }
}

/// A fact as the index holds it — its value left out —, with what reading
/// needs of its action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub fact: Fact,
    pub position: u64,
    /// The action's recorded time, in seconds.
    pub recorded: i64,
    /// Its place in the action, from 0.
    pub place: usize,
}

/// A type fact, with the concept the indexes took from it: `None` where it
/// has no value, or its value was not known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typed {
    pub row: Row,
    pub concept: Option<String>,
}

/// One organisation's derived indexes.
#[derive(Debug)]
pub struct Index {
    db: Connection,
    steps: Cell<u64>,
    /// The addresses the search index follows.
    searchable: BTreeSet<String>,
    /// The file's log may still hold a text or a reference redacted.
    unwiped: bool,
    /// Redacted while catching up, and not yet written anew; noted in the
    /// indexes too, so that a crash does not lose it.
    due: Option<Anew>,
}

/// Gives frames, one after another ([`Index::framing`]).
pub struct Framing<'a>(Statement<'a>);

impl Framing<'_> {
    /// The frame of the action at `position`: the action with no fact; each of
    /// its own words, which the value store holds, an empty text.
    pub fn frame(&mut self, position: u64) -> Result<Option<Action>, Error> {
        let bytes: Option<Vec<u8>> = self
            .0
            .query_row(params![int(position)?], |row| row.get(0))
            .optional()?;
        bytes
            .map(|b| kernel_journal::read_frame(&b).map_err(|why| bad(why.to_owned())))
            .transpose()
    }
}

/// An entity and a property, with its facts that refer to the one asked.
pub type Referring = (Id, String, Vec<Id>);

fn int(n: u64) -> Result<i64, Error> {
    i64::try_from(n).map_err(|_| Error::IntegralValueOutOfRange(0, i64::MAX))
}

fn uint(n: i64) -> u64 {
    u64::try_from(n).unwrap_or(0)
}

fn id(s: &str) -> Result<Id, Error> {
    Id::parse(s).ok_or_else(|| bad(format!("not an identifier: {s}")))
}

fn bad(why: String) -> Error {
    Error::InvalidParameterName(format!("the index holds what it never wrote: {why}"))
}

fn seconds(recorded: &str) -> i64 {
    shared::written::instant_seconds(recorded).unwrap_or(i64::MIN)
}

impl Index {
    /// Opens the indexes at `path`, made if they are not there; dropped and
    /// made again if they are of another format.
    pub fn open(path: &Path) -> Result<Index, Error> {
        let db = Connection::open(path)?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        // Derived: a crash loses at most what is taken again on opening.
        db.pragma_update(None, "synchronous", "NORMAL")?;
        // A searchable text redacted is overwritten, not only unlinked.
        db.pragma_update(None, "secure_delete", "ON")?;
        db.pragma_update(None, "temp_store", "MEMORY")?;
        for tables in [REFERENCES, TABLES, search::TABLES] {
            db.execute_batch(tables)?;
        }
        let mut index = Index {
            db,
            steps: Cell::new(0),
            searchable: BTreeSet::new(),
            // A crash may have come before the log was emptied.
            unwiped: true,
            due: None,
        };
        if index.mark("format")?.as_deref() != Some(FORMAT) {
            index.clear()?;
        }
        index.read_searchable()?;
        index.due = match index.mark(ANEW)?.as_deref() {
            None => None,
            Some("texts") => Some(Anew::Texts),
            Some(_) => Some(Anew::All),
        };
        index.wipe();
        Ok(index)
    }

    /// Empties the file's log once something was redacted. If that fails —
    /// what was taken is taken —, it is tried again with the next group, and
    /// on opening.
    fn wipe(&mut self) {
        if self.unwiped {
            let done = self
                .db
                .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
                    row.get::<_, bool>(0)
                });
            self.unwiped = !matches!(done, Ok(false));
        }
    }

    /// Empties every table: what they hold is of another format.
    fn clear(&mut self) -> Result<(), Error> {
        let tx = self.db.transaction()?;
        make_again(&tx, &self.searchable)?;
        tx.commit()
    }

    /// Builds every table again, the search index following `searchable`:
    /// `fill` takes the actions from the first, and answers whether it took
    /// them all. If it did, the new tables replace the old at once, and this
    /// gives `true`; if not, or after a crash, the old stay as they were.
    pub fn build_again(
        &mut self,
        searchable: &BTreeSet<String>,
        fill: impl FnOnce(&Building<'_>) -> bool,
    ) -> Result<bool, Error> {
        let tx = self.db.transaction()?;
        make_again(&tx, searchable)?;
        let building = Building {
            tx: &tx,
            searchable,
            anew: Cell::new(None),
        };
        let whole = fill(&building);
        if whole {
            write_anew(&tx, building.anew.get())?;
            tx.commit()?;
            self.searchable = searchable.clone();
            self.due = None;
            self.unwiped = true;
            self.wipe();
        }
        Ok(whole)
    }

    fn mark(&self, name: &str) -> Result<Option<String>, Error> {
        self.db
            .prepare("SELECT value FROM indexed_mark WHERE name = ?1")?
            .query_row(params![name], |row| row.get(0))
            .optional()
    }

    /// The last action taken: its position and recorded time in seconds.
    pub fn last(&self) -> Result<Option<(u64, i64)>, Error> {
        self.db
            .prepare(
                "SELECT position, recorded FROM indexed_action ORDER BY position DESC LIMIT 1",
            )?
            .query_row([], |row| Ok((uint(row.get(0)?), row.get(1)?)))
            .optional()
    }

    /// Takes actions in order of position, each with the values it states;
    /// a fact whose value is missing is noted ([`Index::unread`]). In one
    /// transaction.
    pub fn add(&mut self, actions: &[(u64, &Action)]) -> Result<(), Error> {
        self.take(actions, true)
    }

    /// Takes actions as [`Index::add`] does, one batch of many: what they
    /// redact is out of the answers, and leaves the file with
    /// [`Index::finish`], once for all of them.
    pub fn add_batch(&mut self, actions: &[(u64, &Action)]) -> Result<(), Error> {
        self.take(actions, false)
    }

    fn take(&mut self, actions: &[(u64, &Action)], whole: bool) -> Result<(), Error> {
        let tx = self.db.transaction()?;
        let mut anew = None;
        for (position, a) in actions {
            anew = anew.max(add_action(&tx, &self.searchable, *position, a)?);
        }
        let mut due = self.due;
        if whole {
            write_anew(&tx, anew)?;
        } else if let Some(more) = anew.max(due) {
            set_mark(&tx, ANEW, more.name())?;
            due = Some(more);
        }
        tx.commit()?;
        self.due = due;
        self.unwiped |= anew.is_some();
        if whole {
            self.wipe();
        }
        Ok(())
    }

    /// Writes anew what the batches redacted, if they did.
    pub fn finish(&mut self) -> Result<(), Error> {
        if self.due.is_some() {
            let tx = self.db.transaction()?;
            write_anew(&tx, self.due)?;
            tx.execute("DELETE FROM indexed_mark WHERE name = ?1", params![ANEW])?;
            tx.commit()?;
            self.due = None;
            self.unwiped = true;
        }
        self.wipe();
        Ok(())
    }

    /// The facts of one entity and property, in order of position.
    pub fn facts(&self, entity: &Id, property: &str) -> Result<Vec<Row>, Error> {
        let mut q = self.db.prepare(
            "SELECT id, kind, valid, target, version, position, place, recorded
             FROM indexed_fact WHERE entity = ?1 AND property = ?2
             ORDER BY position, place",
        )?;
        let mut rows = q.query(params![entity.as_str(), property])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(read_row(row, entity, property)?);
        }
        Ok(out)
    }

    /// The fact of this identifier, in force or not.
    pub fn fact(&self, fact: &Id) -> Result<Option<Row>, Error> {
        let mut q = self.db.prepare(
            "SELECT id, kind, valid, target, version, position, place, recorded, entity, property
             FROM indexed_fact WHERE id = ?1",
        )?;
        let mut rows = q.query(params![fact.as_str()])?;
        let Some(row) = rows.next()? else {
            return Ok(None);
        };
        let (entity, property): (String, String) = (row.get(8)?, row.get(9)?);
        read_row(row, &id(&entity)?, &property).map(Some)
    }

    /// The valid times written at `day` (`2026-12-20`) or after it, each
    /// writing once.
    pub fn valid_from(&self, day: &str) -> Result<Vec<Time>, Error> {
        let mut q = self
            .db
            .prepare("SELECT DISTINCT valid FROM indexed_fact WHERE valid >= ?1")?;
        let mut rows = q.query(params![day])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let valid: String = row.get(0)?;
            out.push(Time::parse(&valid).ok_or_else(|| bad(valid))?);
        }
        Ok(out)
    }

    /// Every entity with facts of a property, in order of its identifier,
    /// each given to `each` with its facts in order of position, until
    /// `each` answers `false`.
    pub fn each_with(
        &self,
        property: &str,
        each: impl FnMut(Id, Vec<Row>) -> bool,
    ) -> Result<(), Error> {
        let mut q = self.db.prepare(
            "SELECT id, kind, valid, target, version, position, place, recorded, entity
             FROM indexed_fact WHERE property = ?1
             ORDER BY entity, position, place",
        )?;
        let read = |row: &rusqlite::Row<'_>, entity: &Id| read_row(row, entity, property);
        each_entity(q.query(params![property])?, read, each)?;
        self.counted(&q);
        Ok(())
    }

    /// The types, as [`Index::each_with`] gives them, only of the entities
    /// that a type fact, in force or not, says are of one of these concepts,
    /// and of those with a type not known: reading decides. **Nothing is read
    /// of the others**.
    pub fn each_of(
        &self,
        concepts: &[String],
        each: impl FnMut(Id, Vec<Typed>) -> bool,
    ) -> Result<(), Error> {
        let marks = vec!["?"; 1 + concepts.len()].join(", ");
        let mut q = self.db.prepare(&format!(
            "{TYPED} WHERE f.property = ? AND f.entity IN (
                 SELECT entity FROM indexed_type WHERE concept IN ({marks}))
             ORDER BY f.entity, f.position, f.place"
        ))?;
        let all = [TYPE_PROPERTY, NOT_KNOWN]
            .into_iter()
            .chain(concepts.iter().map(String::as_str));
        each_entity(q.query(rusqlite::params_from_iter(all))?, read_typed, each)?;
        self.counted(&q);
        Ok(())
    }

    /// The same, of these entities, one after another, each looked up by its
    /// identifier, until `each` answers `false`: one with no type is not
    /// given.
    pub fn types_of<'i>(
        &self,
        entities: impl IntoIterator<Item = &'i Id>,
        mut each: impl FnMut(Id, Vec<Typed>) -> bool,
    ) -> Result<(), Error> {
        let mut q = self.db.prepare(&format!(
            "{TYPED} WHERE f.property = ?1 AND f.entity = ?2 ORDER BY f.position, f.place"
        ))?;
        let mut more = true;
        for entity in entities {
            let rows = q.query(params![TYPE_PROPERTY, entity.as_str()])?;
            each_entity(rows, read_typed, |e, held| {
                more = each(e, held);
                more
            })?;
            if !more {
                break;
            }
        }
        self.counted(&q);
        Ok(())
    }

    /// How many steps SQLite has taken for the questions of a whole property
    /// and of types: what they read, whatever the machine. For the tests.
    pub fn steps(&self) -> u64 {
        self.steps.get()
    }

    fn counted(&self, q: &Statement<'_>) {
        let steps = u64::try_from(q.get_status(StatementStatus::VmStep));
        self.steps.set(self.steps.get() + steps.unwrap_or(0));
    }

    /// The properties an entity has facts of, in order of address.
    pub fn properties(&self, entity: &Id) -> Result<Vec<String>, Error> {
        self.db
            .prepare(
                "SELECT DISTINCT property FROM indexed_fact WHERE entity = ?1 ORDER BY property",
            )?
            .query_map(params![entity.as_str()], |row| row.get(0))?
            .collect()
    }

    /// The facts whose value refers to `referred`, by their entity and
    /// property, in this order — in force or not: reading decides.
    pub fn referring(&self, referred: &Id) -> Result<Vec<Referring>, Error> {
        let mut q = self.db.prepare(
            "SELECT entity, property, fact FROM indexed_reference
             WHERE referred = ?1 ORDER BY entity, property, fact",
        )?;
        let mut rows = q.query(params![referred.as_str()])?;
        let mut out: Vec<Referring> = Vec::new();
        while let Some(row) = rows.next()? {
            let (entity, property) = (id(row.get_ref(0)?.as_str()?)?, row.get(1)?);
            let fact = id(row.get_ref(2)?.as_str()?)?;
            match out.last_mut() {
                Some((e, p, facts)) if *e == entity && *p == property => facts.push(fact),
                _ => out.push((entity, property, vec![fact])),
            }
        }
        Ok(out)
    }

    /// The facts taken without their value, and not redacted since, in
    /// order of position.
    pub fn unread(&self) -> Result<Vec<Unread>, Error> {
        let mut q = self.db.prepare(
            "SELECT fact, position, entity, property FROM indexed_unread
             ORDER BY position, fact",
        )?;
        let mut rows = q.query([])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(Unread {
                fact: id(row.get_ref(0)?.as_str()?)?,
                position: uint(row.get(1)?),
                entity: id(row.get_ref(2)?.as_str()?)?,
                property: row.get(3)?,
            });
        }
        Ok(out)
    }

    /// One frame ([`Framing::frame`]).
    pub fn frame(&self, position: u64) -> Result<Option<Action>, Error> {
        self.framing()?.frame(position)
    }

    /// The frames of actions, one after another: the question is written once
    /// for all of them.
    pub fn framing(&self) -> Result<Framing<'_>, Error> {
        let one = self
            .db
            .prepare("SELECT frame FROM indexed_action WHERE position = ?1")?;
        Ok(Framing(one))
    }

    /// The action of `actor` that holds `key`: its position and identifier
    /// (D-28, D-97).
    pub fn by_request_key(&self, actor: &Id, key: &str) -> Result<Option<(u64, Id, i64)>, Error> {
        let found: Option<(i64, String, i64)> = self
            .db
            .prepare(
                "SELECT position, id, recorded FROM indexed_action
                 WHERE actor = ?1 AND request_key = ?2 ORDER BY position LIMIT 1",
            )?
            .query_row(params![actor.as_str(), key], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .optional()?;
        let found = found.map(|(p, i, at)| Ok((uint(p), id(&i)?, at)));
        found.transpose()
    }

    /// The position of an action, by its identifier.
    pub fn position(&self, action: &Id) -> Result<Option<u64>, Error> {
        self.db
            .prepare("SELECT position FROM indexed_action WHERE id = ?1")?
            .query_row(params![action.as_str()], |row| {
                row.get::<_, i64>(0).map(uint)
            })
            .optional()
    }

    /// The positions of the actions that name a file, in order.
    pub fn holders(&self, file: &Fingerprint) -> Result<Vec<u64>, Error> {
        self.db
            .prepare(
                "SELECT position FROM indexed_attachment WHERE fingerprint = ?1 ORDER BY position",
            )?
            .query_map(params![file.as_str()], |row| row.get::<_, i64>(0).map(uint))?
            .collect()
    }

    /// Whether any fact has a date as its valid time (D-54).
    pub fn any_date(&self) -> Result<bool, Error> {
        self.db
            .prepare("SELECT EXISTS (SELECT 1 FROM indexed_fact WHERE instr(valid, 'T') = 0)")?
            .query_row([], |row| row.get(0))
    }
}

/// The type facts, each with the concept the indexes took from it.
const TYPED: &str = "
    SELECT f.id, f.kind, f.valid, f.target, f.version, f.position, f.place, f.recorded, f.entity,
           t.concept
    FROM indexed_fact f LEFT JOIN indexed_type t ON t.fact = f.id";

fn read_typed(row: &rusqlite::Row<'_>, entity: &Id) -> Result<Typed, Error> {
    let concept: Option<String> = row.get(9)?;
    Ok(Typed {
        row: read_row(row, entity, TYPE_PROPERTY)?,
        concept: concept.filter(|c| c != NOT_KNOWN),
    })
}

/// The rows of one property, ordered by entity, given entity by entity.
fn each_entity<T>(
    mut rows: rusqlite::Rows<'_>,
    read: impl Fn(&rusqlite::Row<'_>, &Id) -> Result<T, Error>,
    mut each: impl FnMut(Id, Vec<T>) -> bool,
) -> Result<(), Error> {
    let mut now: Option<(Id, Vec<T>)> = None;
    while let Some(row) = rows.next()? {
        let entity = row.get_ref(8)?.as_str()?;
        match &mut now {
            Some((e, held)) if e.as_str() == entity => {
                held.push(read(row, e)?);
            }
            _ => {
                let entity = id(entity)?;
                let first = read(row, &entity)?;
                if let Some((e, held)) = now.replace((entity, vec![first]))
                    && !each(e, held)
                {
                    return Ok(());
                }
            }
        }
    }
    if let Some((e, held)) = now {
        each(e, held);
    }
    Ok(())
}

/// A fact from its row: its identifier, kind, valid time, target, version,
/// position, place, and recorded time, in this order.
fn read_row(row: &rusqlite::Row<'_>, entity: &Id, property: &str) -> Result<Row, Error> {
    let (fact, kind, valid): (String, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?);
    let target: Option<String> = row.get(3)?;
    Ok(Row {
        fact: Fact {
            id: id(&fact)?,
            entity: entity.clone(),
            property: property.to_owned(),
            value: None,
            valid: Time::parse(&valid).ok_or_else(|| bad(valid))?,
            kind: FactKind::named(&kind).ok_or_else(|| bad(kind))?,
            target: target.as_deref().map(id).transpose()?,
            version: row.get(4)?,
        },
        position: uint(row.get(5)?),
        recorded: row.get(7)?,
        place: usize::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
    })
}

/// Every table dropped and made again, empty, the search index following
/// `searchable`.
pub(crate) fn make_again(tx: &Transaction<'_>, searchable: &BTreeSet<String>) -> Result<(), Error> {
    for tables in [DROP, search::DROP, REFERENCES, TABLES, search::TABLES] {
        tx.execute_batch(tables)?;
    }
    tx.execute(search::SECURE, [])?;
    set_mark(tx, "format", FORMAT)?;
    search::write_searchable(tx, searchable)
}

fn set_mark(tx: &Transaction<'_>, name: &str, value: &str) -> Result<(), Error> {
    tx.execute(
        "INSERT INTO indexed_mark (name, value) VALUES (?1, ?2)
         ON CONFLICT (name) DO UPDATE SET value = excluded.value",
        params![name, value],
    )?;
    Ok(())
}

/// The tables that hold what a fact says — its text, its reference — copied
/// to new ones, the old dropped: what was taken out of them is nowhere.
fn write_anew(tx: &Transaction<'_>, what: Option<Anew>) -> Result<(), Error> {
    if what == Some(Anew::All) {
        tx.execute_batch(
            "ALTER TABLE indexed_reference RENAME TO before_reference;
             DROP INDEX indexed_reference_fact;
             ALTER TABLE indexed_type RENAME TO before_type;
             DROP INDEX indexed_type_fact;",
        )?;
        tx.execute_batch(REFERENCES)?;
        tx.execute_batch(
            "INSERT INTO indexed_reference (referred, entity, property, fact)
                 SELECT referred, entity, property, fact FROM before_reference
                 ORDER BY referred, entity, property, fact;
             DROP TABLE before_reference;
             INSERT INTO indexed_type (concept, entity, fact)
                 SELECT concept, entity, fact FROM before_type
                 ORDER BY concept, entity, fact;
             DROP TABLE before_type;",
        )?;
        // Their indexes, made once they are full.
        tx.execute_batch(TABLES)?;
    }
    if what.is_some() {
        search::write_anew(tx)?;
    }
    Ok(())
}

/// Takes one action; gives what it redacted.
fn add_action(
    tx: &Transaction<'_>,
    searchable: &BTreeSet<String>,
    position: u64,
    a: &Action,
) -> Result<Option<Anew>, Error> {
    let recorded = seconds(&a.recorded);
    let mut anew = None;
    tx.execute(
        "INSERT INTO indexed_action (position, id, actor, request_key, recorded, frame)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            int(position)?,
            a.id.as_str(),
            a.actor.as_str(),
            a.request_key,
            recorded,
            kernel_journal::write_frame(a),
        ],
    )?;
    let mut named = tx.prepare("INSERT OR IGNORE INTO indexed_named (entity) VALUES (?1)")?;
    for entity in a.named() {
        named.execute(params![entity.as_str()])?;
    }
    let mut file = tx.prepare(
        "INSERT OR IGNORE INTO indexed_attachment (fingerprint, position) VALUES (?1, ?2)",
    )?;
    for f in a.files() {
        file.execute(params![f.as_str(), int(position)?])?;
    }
    let mut proposed = tx.prepare("INSERT INTO indexed_proposed (fact) VALUES (?1)")?;
    for f in a.proposed_facts() {
        proposed.execute(params![f.id.as_str()])?;
    }
    let mut fact = tx.prepare(
        "INSERT INTO indexed_fact
         (entity, property, position, place, id, kind, valid, target, version, recorded)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
    )?;
    let mut refers = tx.prepare(
        "INSERT OR IGNORE INTO indexed_reference (referred, entity, property, fact)
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    let mut forget = tx.prepare("DELETE FROM indexed_reference WHERE fact = ?1")?;
    let mut typed =
        tx.prepare("INSERT INTO indexed_type (concept, entity, fact) VALUES (?1, ?2, ?3)")?;
    let mut untyped =
        tx.prepare("UPDATE indexed_type SET concept = ?2 WHERE fact = ?1 AND concept <> ?2")?;
    let mut unread = tx.prepare(
        "INSERT INTO indexed_unread (fact, position, entity, property) VALUES (?1, ?2, ?3, ?4)",
    )?;
    // Destroyed on purpose, not missing.
    let mut redacted = tx.prepare("DELETE FROM indexed_unread WHERE fact = ?1")?;
    for (place, f) in a.facts.iter().enumerate() {
        fact.execute(params![
            f.entity.as_str(),
            f.property,
            int(position)?,
            int(place as u64)?,
            f.id.as_str(),
            f.kind.name(),
            f.valid.as_str(),
            f.target.as_ref().map(Id::as_str),
            f.version,
            recorded,
        ])?;
        if let Some(Value::Reference(referred)) = &f.value {
            refers.execute(params![
                referred.as_str(),
                f.entity.as_str(),
                f.property,
                f.id.as_str()
            ])?;
        }
        if f.kind.has_value() && f.property == TYPE_PROPERTY {
            let concept = match &f.value {
                Some(Value::Choice(concept)) => concept,
                _ => NOT_KNOWN,
            };
            typed.execute(params![concept, f.entity.as_str(), f.id.as_str()])?;
        }
        if f.kind.has_value() && f.value.is_none() {
            unread.execute(params![
                f.id.as_str(),
                int(position)?,
                f.entity.as_str(),
                f.property
            ])?;
        }
        if let (FactKind::Redaction, Some(target)) = (f.kind, &f.target) {
            let referred = forget.execute(params![target.as_str()])?
                + untyped.execute(params![target.as_str(), NOT_KNOWN])?
                > 0;
            anew = anew.max(Some(if referred { Anew::All } else { Anew::Texts }));
            redacted.execute(params![target.as_str()])?;
        }
        search::add_fact(tx, searchable, f)?;
    }
    Ok(anew)
}

#[cfg(test)]
mod tests;
