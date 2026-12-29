//! **C1 — Kernel: one organisation's kernel on disk** — the journal, the
//! value store with the register, and the derived indexes in the
//! organisation's folder, written together under the kernel's guard
//! (door 1), read through the doors that read.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c1-kernel/04-doors.md`,
//! doors 1, 2, 3, 4, 5, 6, 9 (birth, the register, discarding an example's), 10, 11, 13, and finding
//! an action by its actor and request key (D-28, D-48, D-155, D-364);
//! `03-content.md`, reading at two times and the relation to the model
//! (D-45, D-46); `05-physical-form.md`, paths 1, 2, 7 and rows 1 – 3, 10,
//! 11 (D-117, D-142, D-153, D-238, D-306); door 7, attachments (D-34,
//! D-196, D-364); search (D-122, D-198); the approved findings F-2, F-4,
//! F-5, F-6, F-15, F-16, F-21, F-30, F-58, and F-61 (`docs/findings.md`).
//!
//! | In the folder | Holds | Kind |
//! |---|---|---|
//! | `journal/` | The journal's segments (`kernel-journal`) | Truth |
//! | `values.sqlite` | The value store and the register (`kernel-values`) | Truth |
//! | `attachments/`, `files.sqlite` | The attachment store and its waiting room (`kernel-files`) | Truth |
//! | `index.sqlite` | The per-entity index, the references, the actions, the files they name, the search index (`kernel-index`) | Derived |
//! | `rejections/`, `rejected.sqlite` | The rejection records, a journal of their own, and their values (`rejections.rs`; F-58) | Truth |
//! | `kernel.lock` | Nothing: held while the kernel is open | Neither |
//! | `chain-broken` | Where the chain was found broken, until it holds again | Neither |
//!
//! **One at a time** (F-21): a kernel is opened once, by one program; a
//! second opening is refused before it reads or changes anything. Opening
//! forgets the values of a group whose records are not in the journal — a
//! group another program is just storing looks the same.
//!
//! **Adding a group** holds three steps in order (D-97): the guard — still
//! valid? —, numbering, durable storing — the values first, then the
//! journal's records. A group is confirmed once its records are on the disk;
//! a crash before leaves values of positions past the journal's last, which
//! opening forgets. **A group not stored leaves nothing**, and writing goes
//! on; if the disk does not tell whether it is stored, writing closes, and
//! opening the kernel again tells: it is recorded exactly if [`Kernel::last`]
//! reaches it, since no one else writes (F-30). **The indexes follow** with
//! no wait of their own for the disk (D-142): what they lack is taken again
//! from the journal — on opening, and before the next group.
//!
//! **A journal that lost records is not taken for a new one** (F-15): the
//! value store and the indexes say how far it was confirmed, and one that
//! ends before that is a broken chain — nothing is cut, forgotten, or
//! built again. *Stated openly:* the very last group lost, with the indexes
//! lost too, looks like a crash before it was confirmed.
//!
//! **A value that cannot be read is never passed over** (F-21): a value the
//! store lacks, or holds damaged, is refused where it is asked; the indexes,
//! built without it, note its fact, and the doors that find facts by their
//! value — 10, 11 — are refused while that fact holds at the times asked:
//! it could be among the answers. A value that is not what the indexes took
//! from it is damaged too. *Stated openly:* one changed into another valid
//! value, and the indexes lost since, cannot be told from the true one.
//!
//! **A redaction destroys the value it names** (D-55; physical form, row 4),
//! once its record is on the disk and before the indexes take it: so a crash
//! between leaves the indexes behind, and catching up destroys it. Until
//! then it is withheld. The doors that give whole actions — 6, the holders
//! of 7, the whole reading — give such a fact with no value (F-30). From the
//! journal, only a record the chain proves destroys anything; past a break,
//! what any record that can be read redacts is withheld. With a value goes the
//! fingerprint of what its writer sent, from which it could be guessed
//! (F-38). *Not yet, and before anything can be redacted* (stage 3): the
//! fingerprint of another action that was sent with the same value, one that
//! ends or retracts it by naming it; **the same value in the action that
//! proposed it, and the fingerprint of what that one sent** (F-61); the
//! content of a file; the same value in rejection records; backups.
//!
//! **Writing closes** when the chain does not hold (D-238), wherever a
//! reading meets the break: the kernel stays readable — as far as the
//! indexes reach; if they were lost with the chain broken, a question as
//! known later is refused, since the answer may be old —, every write is
//! refused — the register and the files too —, and it opens again only when
//! the chain passes its check again (D-240). The break is noted on the disk,
//! so that the next opening checks **the whole chain**, not only what is
//! checked on every start (D-243; F-30). *Stated openly:* if the disk
//! refuses the note until the program ends, the next opening does not know.

mod attachments;
mod discard;
mod error;
mod reading;
mod rejections;
mod scan;
mod search;
mod writing;

use std::collections::{BTreeSet, HashSet};
use std::fs::{File, TryLockError};
use std::io::Write;
use std::path::{Path, PathBuf};

use kernel_files::Files;
use kernel_form::{
    Action, Fact, FactKind, Guard, Id, KernelError, PROPOSED_WORDS, Proposed, Time, WORDS,
};
use kernel_index::Index;
use kernel_journal::{Failed, Fault, Journal, Record, proposed_word_key, value, word_key};
use kernel_values::{Entry, Kept, Values};
use shared::canonical::canonical;
use shared::json::Json;

pub use discard::NotDiscarded;
pub use error::{AddError, Closed, Error};
pub use kernel_read::AsOf;
pub use kernel_values::{Kind, Property, Refused};
pub use reading::{Ask, Holding, Period};
pub use scan::{Filter, Scan};
pub use search::{Found, Match, Search};

use rejections::Rejections;
use writing::{NOTE, Writing};

const JOURNAL: &str = "journal";
const VALUES: &str = "values.sqlite";
const INDEX: &str = "index.sqlite";
const ATTACHMENTS: &str = "attachments";
const FILES: &str = "files.sqlite";
const REJECTIONS: &str = "rejections";
const REJECTED: &str = "rejected.sqlite";
const LOCK: &str = "kernel.lock";
/// How often a lock is tried whose file is gone when it is taken.
const LOCK_TRIED: usize = 8;
/// What SQLite may keep beside a file of its own.
const BESIDE: [&str; 3] = ["-wal", "-shm", "-journal"];
/// Written and taken away again, to try the disk.
const ROOM_TRIED: &str = "room.tmp";
const ROOM: usize = 1 << 20;

/// The indexes take this many actions in one transaction when catching up.
const BATCH: usize = 1000;

/// For whom an action was done, as it names them (F-72).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DoneFor {
    pub person: Option<Id>,
    pub task: Option<Id>,
}

/// The kernel's state (door 13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// Fixed at birth (D-40).
    pub kind: Kind,
    /// `None` while writing is open; why it is closed otherwise (D-238).
    pub writing_closed: Option<Closed>,
    /// The default time zone, as an offset (VALUE-10).
    pub zone: String,
    /// The position of the last action; 0 for an empty kernel.
    pub last: u64,
    /// The organisation's folder, where its kernel is kept, and what others
    /// keep beside it: the record of releases (D-179).
    pub folder: PathBuf,
}

/// One organisation's kernel.
#[derive(Debug)]
pub struct Kernel {
    folder: PathBuf,
    journal: Journal,
    values: Values,
    index: Index,
    files: Files,
    rejections: Rejections,
    kind: Kind,
    zone: String,
    /// The zone in seconds east of UTC.
    zone_seconds: i64,
    /// The last position the indexes hold.
    indexed: u64,
    /// With the chain broken on opening: the last position of which there is
    /// any sign — in the segments, or in the value store.
    reach: u64,
    writing: Writing,
    /// The keys of values redacted by actions the indexes may not hold: no
    /// door gives them.
    withheld: HashSet<String>,
    /// Held until the kernel is dropped, after everything else it holds;
    /// the system lets it go if the program stops.
    _lock: File,
}

/// Takes the folder for this kernel alone (F-21).
fn lock(folder: &Path) -> Result<File, Error> {
    lock_after(folder, || ())
}

/// `opened`: what happens once the file is open and not yet locked.
///
/// A lock on a file that is no longer in the folder keeps nobody out: whoever
/// held the kernel discarded it meanwhile. It is let go, and the one there
/// now is asked.
fn lock_after(folder: &Path, mut opened: impl FnMut()) -> Result<File, Error> {
    let at = folder.join(LOCK);
    for _ in 0..LOCK_TRIED {
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&at)?;
        opened();
        match file.try_lock() {
            Ok(()) if is_at(&file, &at)? => return Ok(file),
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(Error::InUse),
            Err(TryLockError::Error(e)) => return Err(Error::Io(e)),
        }
    }
    Err(Error::InUse)
}

/// Whether the name leads to this very file.
#[cfg(unix)]
fn is_at(file: &File, at: &Path) -> std::io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let held = file.metadata()?;
    match std::fs::symlink_metadata(at) {
        Ok(named) => Ok((named.dev(), named.ino()) == (held.dev(), held.ino())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Elsewhere it is not known, and no kernel is discarded there.
#[cfg(not(unix))]
fn is_at(_: &File, _: &Path) -> std::io::Result<bool> {
    Ok(true)
}

/// Whether a kernel is, or was, in this folder: everything of it but its
/// lock, and what a birth cut off may leave — empty folders, and a value
/// store that was told nothing.
fn remains(folder: &Path) -> Result<bool, Error> {
    let holds = |name: &str| {
        let mut dir = folder.join(name).read_dir().ok()?;
        dir.next()
    };
    let beside = |name: &str| BESIDE.map(|end| format!("{name}{end}"));
    let files = [INDEX, FILES, REJECTED].iter().flat_map(|name| {
        let [wal, shm, journal] = beside(name);
        [(*name).to_owned(), wal, shm, journal]
    });
    let there = |name: String| folder.join(name).symlink_metadata().is_ok();
    if [JOURNAL, REJECTIONS, ATTACHMENTS]
        .into_iter()
        .any(|name| holds(name).is_some())
        || files.chain([NOTE.to_owned()]).any(there)
    {
        return Ok(true);
    }
    if !folder.join(VALUES).is_file() {
        return Ok(beside(VALUES).into_iter().any(there));
    }
    let values = Values::open(&folder.join(VALUES))?;
    Ok(values.kind()?.is_some() || values.format()?.is_some() || values.reach()? > 0)
}

fn offset(zone: &str) -> Result<i64, Error> {
    shared::written::offset_seconds(zone).ok_or_else(|| Error::NotAnOffset(zone.to_owned()))
}

impl Kernel {
    /// **Door 9 — the birth of a kernel**: an empty kernel of a kind with
    /// its default time zone, in a folder that holds none (D-40, D-41,
    /// D-364). Its first action — the birth action, or an example's
    /// starting facts — is added through door 1.
    pub fn birth(folder: &Path, kind: Kind, zone: &str) -> Result<Kernel, Error> {
        offset(zone)?;
        std::fs::create_dir_all(folder)?;
        let held = lock(folder)?;
        if remains(folder)? {
            return Err(Error::Register(Refused::Born));
        }
        Values::open(&folder.join(VALUES))?.birth(kind, zone)?;
        let kernel = Kernel::open_held(folder, held, false)?;
        // The names of what was made reach the disk too, the folder's own
        // among them.
        kernel_files::sync_dir(folder)?;
        if let Some(parent) = folder.parent().filter(|p| !p.as_os_str().is_empty()) {
            kernel_files::sync_dir(parent)?;
        }
        Ok(kernel)
    }

    /// Opens the kernel born in an organisation's folder, for this caller
    /// alone until it is dropped. A chain that does not hold opens it closed
    /// for writing.
    pub fn open(folder: &Path) -> Result<Kernel, Error> {
        if !folder.join(VALUES).is_file() {
            return Err(Error::NotBorn);
        }
        let held = lock(folder)?;
        Kernel::open_held(folder, held, false)
    }

    /// As [`Kernel::open`], by the program itself after a fault (F-59): where
    /// it met a break since it began, writing stays closed, whatever the
    /// check finds now.
    pub fn open_again(folder: &Path) -> Result<Kernel, Error> {
        if !folder.join(VALUES).is_file() {
            return Err(Error::NotBorn);
        }
        let held = lock(folder)?;
        Kernel::open_held(folder, held, true)
    }

    fn open_held(folder: &Path, held: File, again: bool) -> Result<Kernel, Error> {
        let mut values = Values::open(&folder.join(VALUES))?;
        let (Some(kind), Some(zone)) = (values.kind()?, values.zone()?) else {
            return Err(Error::NotBorn);
        };
        match values.format()? {
            Some(f) if f == kernel_values::FORMAT => {}
            other => return Err(Error::OtherFormat(other.unwrap_or_default())),
        }
        let zone_seconds = offset(&zone)?;
        // How far the journal was confirmed, by what followed it: the
        // indexes take a group only once its records are on the disk.
        let index = Index::open(&folder.join(INDEX)).map_err(Error::Index)?;
        let indexed = index.last().map_err(Error::Index)?.map_or(0, |l| l.0);
        let known = values.confirmed()?.max(indexed);
        let mut journal = Journal::open(&folder.join(JOURNAL), known)?;
        let mut rejections = Rejections::open(folder)?;
        let writing = Writing::open(folder);
        if again {
            let [facts, rejected] = writing.met();
            facts.into_iter().for_each(|b| journal.distrust(b));
            rejected.into_iter().for_each(|b| rejections.distrust(b));
        } else {
            writing.at_a_start();
        }
        let mut broken = journal.broken().cloned();
        let mut also = rejections.broken();
        if broken.is_none() && also.is_none() && writing.was_broken() {
            // Met once, perhaps where opening does not look, in either.
            let met = |read: Result<(), Fault>| match read {
                Ok(()) => Ok(None),
                Err(Fault::Broken(b)) => Ok(Some(b)),
                Err(Fault::Io(e)) => Err(Error::Io(e)),
            };
            broken = met(journal.scan(|_| {}))?;
            also = met(rejections.scan())?;
            if broken.is_none() && also.is_none() {
                writing.whole();
            }
        }
        if broken.is_none() {
            values.forget_after(journal.last())?;
        }
        if also.is_none() {
            // It may read further than opening looked, and meet a break there.
            match rejections.settle() {
                Err(Error::Broken(b)) => also = Some(b),
                settled => settled?,
            }
        }
        if let Some(b) = broken.as_ref().or(also.as_ref()) {
            writing.broken(b);
        }
        let files = Files::open(&folder.join(ATTACHMENTS), &folder.join(FILES))?;
        let mut kernel = Kernel {
            folder: folder.to_owned(),
            journal,
            values,
            index,
            files,
            rejections,
            kind,
            zone,
            zone_seconds,
            indexed,
            reach: 0,
            writing,
            withheld: HashSet::new(),
            _lock: held,
        };
        kernel.take_values_put_back()?;
        kernel.follow_marks()?;
        kernel.catch_up()?;
        kernel.withhold()?;
        Ok(kernel)
    }

    /// The position of the last action; 0 for an empty kernel. With the
    /// chain broken, the last one the indexes hold — they take only what was
    /// confirmed —, which reading reaches.
    pub fn last(&self) -> u64 {
        if self.chain_broken() {
            self.indexed
        } else {
            self.journal.last()
        }
    }

    fn chain_broken(&self) -> bool {
        matches!(self.closed(), Some(Closed::Chain(_)))
    }

    /// Past a break, the indexes may not know every redaction: what any
    /// record past them redacts, proved or not, is withheld, not destroyed;
    /// so is what was destroyed, where its record cannot be read.
    fn withhold(&mut self) -> Result<(), Error> {
        if self.chain_broken() {
            let mut withheld: HashSet<String> = self.values.destroyed()?.into_iter().collect();
            let reach = self.journal.readable(|r| {
                if r.position > self.indexed {
                    withheld.extend(redacted(&r.content));
                }
            });
            self.withheld = withheld;
            self.reach = reach
                .max(self.values.reach()?)
                .max(self.values.confirmed()?);
        }
        Ok(())
    }

    /// Whether the value of a fact is withheld.
    fn withheld(&self, fact: &Id) -> bool {
        !self.withheld.is_empty() && self.withheld.contains(&kernel_journal::value_key(fact))
    }

    /// Why writing is closed, if it is.
    pub fn closed(&self) -> Option<&Closed> {
        self.writing.closed()
    }

    /// Whether it goes on only once it is opened again (F-32, F-59): what
    /// is stored is not known; or the indexes lack what was confirmed, so
    /// that every reading waits. Never where a break was met: that is a
    /// person's to mend (D-240).
    pub fn stuck(&self) -> bool {
        match self.closed() {
            Some(Closed::Storing(_)) => true,
            Some(Closed::Chain(_)) => false,
            None => self.indexed < self.journal.last(),
        }
    }

    /// Whether the disk takes and keeps what opening again may write. Asked
    /// before this kernel is let go, for one that cannot be opened again is
    /// not read either.
    pub fn has_room(&self) -> bool {
        let at = self.folder.join(ROOM_TRIED);
        let tried = File::create(&at).and_then(|mut file| {
            file.write_all(&vec![1; ROOM])?;
            file.sync_all()
        });
        let gone = std::fs::remove_file(&at);
        tried.is_ok() && gone.is_ok()
    }

    /// Refuses when writing is closed.
    fn writable(&self) -> Result<(), Error> {
        match self.closed() {
            Some(c) => Err(Error::WritingClosed(c.clone())),
            None => Ok(()),
        }
    }

    /// What a reading of the journal met: a break closes writing (D-238).
    fn met(&self, f: Fault) -> Error {
        if let Fault::Broken(b) = &f {
            self.writing.broken(b);
        }
        Error::from(f)
    }

    /// **Door 13 — the kernel's state**, from memory (D-364).
    pub fn state(&self) -> State {
        State {
            kind: self.kind,
            writing_closed: self.closed().cloned(),
            zone: self.zone.clone(),
            last: self.last(),
            folder: self.folder.clone(),
        }
    }

    /// The indexes are built again when a value they lacked can be read now:
    /// it was put back (F-21). Past a broken chain they are kept as they are
    /// (F-4, 12).
    fn take_values_put_back(&mut self) -> Result<(), Error> {
        if self.closed().is_some() {
            return Ok(());
        }
        for u in self.index.unread().map_err(Error::Index)? {
            if value_of(&self.values, &u.fact)?.is_some() {
                let followed = self.index.searchable().clone();
                return self.build_again(&followed);
            }
        }
        Ok(())
    }

    /// Builds the indexes again from the first action, the search index
    /// following `searchable`, beside the old, then swapped (path 7). A
    /// chain that breaks on the way closes writing, and the old are kept:
    /// reading goes on (F-4, 12).
    fn build_again(&mut self, searchable: &BTreeSet<String>) -> Result<(), Error> {
        let Kernel {
            journal,
            values,
            index,
            indexed,
            writing,
            ..
        } = self;
        let mut failed = None;
        // What is redacted is destroyed before the new indexes count as
        // holding it, and once the whole chain proved it.
        let mut redactions: Vec<(u64, Vec<String>)> = Vec::new();
        let built = index.build_again(searchable, |new| {
            let read = journal.read_from(1, |r| {
                let position = r.position;
                redactions.extend(redacted_by(position, &r.content));
                let taken = with_values_found(values, r)
                    .and_then(|a| new.take(position, &a).map_err(Error::Index));
                failed = taken.err();
                failed.is_none()
            });
            if failed.is_none() {
                failed = read.err().map(Error::from);
            }
            if failed.is_none() {
                failed = destroy(values, &redactions).err();
            }
            failed.is_none()
        });
        if built.map_err(Error::Index)? {
            *indexed = journal.last();
        }
        match failed {
            None => Ok(()),
            Some(Error::Broken(b)) => {
                writing.broken(&b);
                Ok(())
            }
            Some(e) => Err(e),
        }
    }

    /// Refuses, naming the value, when the indexes were built without the
    /// value of a fact in force at `t` as known at `r`, of one of
    /// `properties` — of any, if none is named: what is found by its value
    /// would lack an answer (F-21).
    fn every_value_read(
        &self,
        t: &Time,
        r: AsOf,
        properties: Option<&[String]>,
    ) -> Result<(), Error> {
        for u in self.index.unread().map_err(Error::Index)? {
            if properties.is_some_and(|ps| !ps.contains(&u.property)) {
                continue;
            }
            let many = self.many(&u.property)?;
            let rows = self.rows(&u.entity, &u.property)?;
            let holds = self
                .in_force(&rows, t, r, many)
                .into_iter()
                .any(|(i, redacted)| !redacted && rows[i].fact.id == u.fact);
            if holds {
                return Err(damaged(u.position, &u.fact));
            }
        }
        Ok(())
    }

    /// The indexes take what the journal holds past them. A chain that
    /// breaks on the way closes writing; the indexes keep what they took.
    fn catch_up(&mut self) -> Result<(), Error> {
        if self.indexed >= self.journal.last() {
            return self.index.finish().map_err(Error::Index);
        }
        let Kernel {
            journal,
            values,
            index,
            indexed,
            writing,
            ..
        } = self;
        let mut batch: Vec<(u64, Action)> = Vec::new();
        // How many of them are groups whole: a group is all or nothing
        // (D-364), also where a break cuts it.
        let mut whole = 0;
        let mut failed = None;
        let read = journal.read_from(*indexed + 1, |r| {
            let (position, closes) = (r.position, r.position == r.group.1);
            match with_values_found(values, r) {
                Ok(a) => batch.push((position, a)),
                Err(e) => {
                    failed = Some(e);
                    return false;
                }
            }
            if closes {
                whole = batch.len();
            }
            if closes && batch.len() >= BATCH {
                if let Err(e) = flush(values, index, &mut batch, indexed) {
                    failed = Some(e);
                    return false;
                }
                whole = 0;
            }
            true
        });
        if let Some(e) = failed {
            return Err(e);
        }
        batch.truncate(whole);
        flush(values, index, &mut batch, indexed)?;
        index.finish().map_err(Error::Index)?;
        match read {
            Ok(()) => Ok(()),
            Err(Fault::Broken(b)) => {
                writing.broken(&b);
                Ok(())
            }
            Err(Fault::Io(e)) => Err(Error::Io(e)),
        }
    }

    /// **Door 1.** Adds a group of actions that follows position `follows`
    /// — 0 in an empty kernel —, all or nothing (D-48, D-364). Gives the
    /// position of its first action; the rest follow one by one.
    pub fn add(&mut self, follows: u64, actions: &[Action]) -> Result<u64, AddError> {
        let disk = |e: Error| AddError::Disk(e.to_string());
        if self.closed().is_none() {
            self.catch_up().map_err(disk)?;
        }
        if let Some(c) = self.closed() {
            return Err(AddError::WritingClosed(c.clone()));
        }
        let held = self
            .index
            .snapshot(actions)
            .map_err(|e| disk(Error::Index(e)))?;
        let first = Guard::check(&held, follows, actions).map_err(AddError::Refused)?;
        if actions.is_empty() {
            return Ok(first);
        }
        // Every file an action names is in the store (D-34), and every
        // property in the register (D-46) — else the doors that read would
        // refuse its entity. The write gate checked both, the kernel again.
        let mut known: BTreeSet<&str> = BTreeSet::new();
        for a in actions {
            let refused = |fact: Option<&Id>, why: &str| {
                AddError::Refused(KernelError::Form {
                    action: a.id.clone(),
                    fact: fact.cloned(),
                    rule: "form",
                    why: why.to_owned(),
                })
            };
            // Its first result stands (D-97, rule b).
            if let Some(key) = &a.request_key
                && self.rejections.holds(&a.actor, key).map_err(disk)?
            {
                return Err(refused(None, "this actor used the request key before"));
            }
            if a.files().any(|f| !self.files.has(f)) {
                return Err(refused(None, "an attachment is not in the store"));
            }
            for f in a.facts.iter().chain(a.proposed_facts()) {
                if known.contains(f.property.as_str()) {
                    continue;
                }
                let many = self.values.many(&f.property).map_err(|e| disk(e.into()))?;
                if many.is_none() {
                    return Err(refused(Some(&f.id), "the property is not in the register"));
                }
                known.insert(&f.property);
            }
        }
        let entries: Vec<Entry> = (first..)
            .zip(actions)
            .flat_map(|(position, a)| values_of(position, a))
            .collect();
        if let Err(e) = self.values.put(follows, &entries) {
            return Err(self.not_stored(follows, e.to_string()));
        }
        match self.journal.append(actions) {
            Ok(()) => {}
            Err(Failed::NotStored(e)) => return Err(self.not_stored(follows, e.to_string())),
            Err(Failed::Unknown(e)) => {
                self.writing.not_known(e.to_string());
                return Err(AddError::Unknown(e.to_string()));
            }
            Err(Failed::Broken(b)) => {
                self.writing.broken(&b);
                self.not_stored(follows, b.to_string());
                return Err(AddError::WritingClosed(Closed::Chain(b)));
            }
        }
        // Confirmed. What it redacts is destroyed, then the indexes follow;
        // if either cannot, they catch up with the next group, or on opening;
        // the doors that read them wait, and the value is withheld.
        let group: Vec<(u64, &Action)> = (first..).zip(actions).collect();
        let redactions: Vec<_> = group
            .iter()
            .filter_map(|(p, a)| redacted_by(*p, a))
            .collect();
        if destroy(&self.values, &redactions).is_ok() && self.index.add(&group).is_ok() {
            self.indexed = self.journal.last();
        } else {
            self.withheld
                .extend(redactions.into_iter().flat_map(|r| r.1));
        }
        Ok(first)
    }

    /// A group that reached no record of the journal: its values are
    /// forgotten, so that it can be sent again. If they cannot be, writing
    /// closes, and opening the kernel again forgets them.
    fn not_stored(&mut self, follows: u64, why: String) -> AddError {
        if let Err(e) = self.values.forget_after(follows) {
            self.writing.not_known(e.to_string());
        }
        AddError::Disk(why)
    }

    /// **Finding an action by its actor and request key** (D-28, D-97): its
    /// position and identifier, so that the write gate gives the first
    /// result to a request sent again. `None` — never used — is answered
    /// only while writing is open: past a break, or while it is not known
    /// whether a group was stored, the action may be there (F-30).
    pub fn by_request_key(&self, actor: &Id, key: &str) -> Result<Option<(u64, Id, i64)>, Error> {
        self.ready()?;
        let found = self
            .index
            .by_request_key(actor, key)
            .map_err(Error::Index)?;
        if found.is_none() {
            self.writable()?;
        }
        Ok(found)
    }

    /// For whom an action was done (F-72): the person it names, and the task.
    /// `None` — no such action — is answered only while writing is open: past
    /// a break, or while it is not known whether a group was stored, it may
    /// be there (F-30). Read from the indexes, which hold neither a value nor
    /// a word: nothing redacted changes the answer.
    pub fn done_for(&self, action: &Id) -> Result<Option<DoneFor>, Error> {
        self.ready()?;
        let Some(at) = self.index.position(action).map_err(Error::Index)? else {
            self.writable()?;
            return Ok(None);
        };
        let frame = self.index.frame(at).map_err(Error::Index)?;
        Ok(frame.map(|a| DoneFor {
            person: a.on_behalf_of,
            task: a.task,
        }))
    }

    /// The fingerprint of what the writer of an action sent (F-38); `None`
    /// where none was kept, or it was destroyed with a value.
    pub fn sent(&self, action: &Id) -> Result<Option<String>, Error> {
        let kept = self.values.get(&word_key(action, "sent"))?;
        let Some(Kept::Value(text)) = kept else {
            return Ok(None);
        };
        let json = shared::json::read(&text).ok();
        Ok(json.and_then(|j| j.as_text().map(str::to_owned)))
    }

    /// **Door 6 — the stream of changes**: up to `most` actions from
    /// position `from`, in order, each whole — its facts, values, and
    /// words (D-48, D-109); a value redacted is left out. Where it meets a
    /// break of the chain it gives the records before the break, or, asked
    /// from the break on, refuses.
    pub fn changes(&self, from: u64, most: usize) -> Result<Vec<(u64, Action)>, Error> {
        let mut out = Vec::new();
        let mut failed = None;
        if most == 0 {
            return Ok(out);
        }
        let read = self.journal.read_from(from.max(1), |r| {
            match self.whole(r) {
                Ok(pa) => out.push(pa),
                Err(e) => failed = Some(e),
            }
            failed.is_none() && out.len() < most
        });
        if let Some(e) = failed {
            return Err(e);
        }
        match read.map_err(|f| self.met(f)) {
            Err(Error::Broken(_)) if !out.is_empty() => Ok(out),
            Err(e) => Err(e),
            Ok(()) => Ok(out),
        }
    }

    /// **Door 1, what an action proposes** (F-61), with its values and words;
    /// `None` where it proposes nothing, or is not recorded.
    pub fn proposed(&self, action: &Id) -> Result<Option<Proposed>, Error> {
        Ok(self.action(action)?.and_then(|a| a.proposed).map(|p| *p))
    }

    /// **Door 12, one action by its identifier**, whole, with what it
    /// proposes; `None` where it is not recorded.
    pub fn action(&self, action: &Id) -> Result<Option<Action>, Error> {
        self.ready()?;
        let at = self.index.position(action).map_err(Error::Index)?;
        let Some(at) = at else { return Ok(None) };
        Ok(self.changes(at, 1)?.pop().map(|(_, a)| a))
    }

    /// Reads every action from the first, with its values and words, the
    /// whole chain checked, in order of position.
    pub fn scan(&self, mut each: impl FnMut(u64, Action)) -> Result<(), Error> {
        let mut failed = None;
        let read = self.journal.scan(|r| {
            if failed.is_none() {
                match self.whole(r) {
                    Ok((p, a)) => each(p, a),
                    Err(e) => failed = Some(e),
                }
            }
        });
        read.map_err(|f| self.met(f))?;
        failed.map_or(Ok(()), Err)
    }

    /// **Door 9 — the register of properties**, written by the
    /// installation path for every property address a module version
    /// brings: one value or many (D-46), and whether it is searchable
    /// (D-198; F-6). All or nothing; an address never changes its number of
    /// values. The search index follows the marks at once.
    pub fn register(&mut self, properties: &[Property]) -> Result<(), Error> {
        self.writable()?;
        self.values.register(properties)?;
        self.follow_marks()
    }

    /// The search index follows the register's marks. A mark added to a
    /// property that has facts builds the indexes again from the journal —
    /// unless the chain is broken, or found broken then: that property
    /// waits, unsearched, until the kernel is opened again and holds.
    fn follow_marks(&mut self) -> Result<(), Error> {
        let mut wanted: BTreeSet<String> = self.values.searchable()?.into_iter().collect();
        // Indexes that hold nothing yet, lost with the chain broken, take the
        // marks before they take the actions.
        if self.closed().is_some() && self.indexed > 0 {
            wanted.retain(|a| self.index.searchable().contains(a));
        }
        if self.index.follow(&wanted).map_err(Error::Index)? {
            self.build_again(&wanted)?;
        }
        Ok(())
    }

    /// **Door 9 — the default time zone at its correction**, by the write
    /// gate, only while no fact has a date as its valid time (D-54, D-364).
    pub fn correct_zone(&mut self, zone: &str) -> Result<(), Error> {
        let seconds = offset(zone)?;
        self.writable()?;
        self.ready()?;
        if self.index.any_date().map_err(Error::Index)? {
            return Err(Error::ZoneFixed);
        }
        self.values.correct_zone(zone)?;
        self.zone = zone.to_owned();
        self.zone_seconds = seconds;
        Ok(())
    }

    /// Reading waits for the indexes to hold every confirmed action. With the
    /// chain broken they cannot: it goes on as far as they reach (D-238).
    fn ready(&self) -> Result<(), Error> {
        if self.indexed < self.journal.last() && !self.chain_broken() {
            return Err(Error::Behind);
        }
        Ok(())
    }

    /// Whether the chain is broken and there is a sign of actions past the
    /// indexes.
    fn falls_short(&self) -> bool {
        self.chain_broken() && self.reach.max(self.journal.last()) > self.indexed
    }

    /// As `ready`, for a question as known at `r`. With the chain broken and
    /// actions past the indexes, one that could not be answered without them
    /// is refused: what holds at the last position read may have been
    /// corrected since, and is never given as of later.
    fn ready_at(&self, r: AsOf) -> Result<(), Error> {
        self.ready()?;
        if !self.falls_short() {
            return Ok(());
        }
        let reached = match r {
            AsOf::Position(p) => p <= self.indexed,
            // The next may have been recorded in the same second.
            AsOf::Instant(i) => {
                let last = self.index.last().map_err(Error::Index)?;
                last.is_some_and(|(_, recorded)| i < recorded)
            }
        };
        if reached {
            Ok(())
        } else {
            Err(Error::PastTheBreak { last: self.indexed })
        }
    }

    /// A record with its values and words put back; a fact whose value was
    /// redacted has none (FACT-25).
    fn whole(&self, r: Record) -> Result<(u64, Action), Error> {
        let position = r.position;
        let mut a = r.content;
        self.put_words_back(position, &mut a)?;
        let proposed = a.proposed.iter_mut().flat_map(|p| &mut p.facts);
        for f in a.facts.iter_mut().chain(proposed) {
            if f.kind.has_value() && !self.withheld(&f.id) {
                f.value = match self.values.get(&kernel_journal::value_key(&f.id))? {
                    Some(Kept::Redacted) => None,
                    _ => Some(self.value(position, &f.id)?),
                };
            }
        }
        Ok((position, a))
    }

    /// The action's own words, from the value store.
    fn put_words_back(&self, position: u64, a: &mut Action) -> Result<(), Error> {
        words_back(&self.values, position, a)
    }

    fn value(&self, position: u64, fact: &Id) -> Result<kernel_form::Value, Error> {
        value_of(&self.values, fact)?.ok_or_else(|| damaged(position, fact))
    }

    /// Whether the value of a fact was destroyed by a redaction.
    fn redacted(&self, fact: &Id) -> Result<bool, Error> {
        let kept = self.values.get(&kernel_journal::value_key(fact))?;
        Ok(matches!(kept, Some(Kept::Redacted)))
    }
}

/// What the value store is given of an action: its own words, and the values
/// of its facts; and those of what it proposes (F-61).
fn values_of(position: u64, a: &Action) -> Vec<Entry> {
    let words = WORDS.iter().zip(a.words());
    let words = words.filter_map(|(word, held)| {
        let text = Json::Text(held.clone()?);
        Some(entry(position, word_key(&a.id, word), &text))
    });
    let proposed = a.proposed.iter();
    let proposed = proposed.flat_map(|p| PROPOSED_WORDS.iter().zip(p.words()));
    let proposed = proposed.filter_map(|(word, held)| {
        let text = Json::Text(held.clone()?);
        Some(entry(position, proposed_word_key(&a.id, word), &text))
    });
    let facts = a.facts.iter().chain(a.proposed_facts());
    let values = facts.filter_map(|f: &Fact| {
        let key = kernel_journal::value_key(&f.id);
        Some(entry(position, key, &value::write(f.value.as_ref()?)))
    });
    words.chain(proposed).chain(values).collect()
}

fn entry(position: u64, key: String, json: &Json) -> Entry {
    Entry {
        key,
        position,
        value: String::from_utf8(canonical(json)).unwrap_or_default(),
    }
}

/// What is kept under a key; `None` once destroyed. One missing or damaged is
/// refused, never passed over (F-21).
fn kept(values: &Values, position: u64, key: String) -> Result<Option<Json>, Error> {
    let read = match values.get(&key)? {
        Some(Kept::Redacted) => return Ok(None),
        Some(Kept::Value(text)) => shared::json::read(&text).ok(),
        None => None,
    };
    read.map(Some).ok_or(Error::ValueMissing { position, key })
}

/// Its own words, and those of what it proposes, for each it is marked to
/// have.
fn words_back(values: &Values, position: u64, a: &mut Action) -> Result<(), Error> {
    let id = a.id.clone();
    let mut proposed = a.proposed.take();
    let own = WORDS.iter().zip(a.words_mut());
    let own = own.map(|(word, place)| (word_key(&id, word), place));
    let of = proposed.iter_mut();
    let of = of.flat_map(|p| PROPOSED_WORDS.iter().zip(p.words_mut()));
    let of = of.map(|(word, place)| (proposed_word_key(&id, word), place));
    for (key, place) in own.chain(of) {
        if place.is_some() {
            let missing = Error::ValueMissing {
                position,
                key: key.clone(),
            };
            *place = match kept(values, position, key)? {
                None => None,
                Some(Json::Text(text)) => Some(text),
                Some(_) => return Err(missing),
            };
        }
    }
    a.proposed = proposed;
    Ok(())
}

/// The value of a fact is missing or damaged.
fn damaged(position: u64, fact: &Id) -> Error {
    Error::ValueMissing {
        position,
        key: kernel_journal::value_key(fact),
    }
}

/// The value of a fact; `None` if the store lacks it, or holds what is no
/// value. A store that cannot be read is an error, never a missing value.
fn value_of(values: &Values, fact: &Id) -> Result<Option<kernel_form::Value>, Error> {
    let Some(Kept::Value(text)) = values.get(&kernel_journal::value_key(fact))? else {
        return Ok(None);
    };
    Ok(shared::json::read(&text).ok().and_then(|j| value::read(&j)))
}

/// A record with the values of its facts that the value store holds — what
/// the indexes need: one redacted is gone, one missing the indexes note. Of
/// its own words they keep only which it has.
fn with_values_found(values: &Values, r: Record) -> Result<Action, Error> {
    let mut a = r.content;
    for f in &mut a.facts {
        if f.kind.has_value() {
            f.value = value_of(values, &f.id)?;
        }
    }
    Ok(a)
}

/// The keys of the values an action redacts.
fn redacted(a: &Action) -> impl Iterator<Item = String> + '_ {
    a.facts
        .iter()
        .filter(|f| f.kind == FactKind::Redaction)
        .filter_map(|f| f.target.as_ref().map(kernel_journal::value_key))
}

/// The keys of the values the action at `position` redacts, if it does.
fn redacted_by(position: u64, a: &Action) -> Option<(u64, Vec<String>)> {
    let keys: Vec<String> = redacted(a).collect();
    (!keys.is_empty()).then_some((position, keys))
}

/// Destroys the values redacted (D-55), and with each the fingerprint of what
/// its writer sent (F-38).
fn destroy(values: &Values, redactions: &[(u64, Vec<String>)]) -> Result<(), Error> {
    for (position, keys) in redactions {
        let mut all = keys.clone();
        for key in keys {
            all.extend(values.beside(key, "/sent")?);
        }
        let keys: Vec<&str> = all.iter().map(String::as_str).collect();
        values.destroy(&keys, *position)?;
    }
    Ok(())
}

/// The indexes take a batch, what it redacts destroyed before.
fn flush(
    values: &Values,
    index: &mut Index,
    batch: &mut Vec<(u64, Action)>,
    indexed: &mut u64,
) -> Result<(), Error> {
    let Some(&(last, _)) = batch.last() else {
        return Ok(());
    };
    let redactions: Vec<_> = batch
        .iter()
        .filter_map(|(p, a)| redacted_by(*p, a))
        .collect();
    destroy(values, &redactions)?;
    let group: Vec<(u64, &Action)> = batch.iter().map(|(p, a)| (*p, a)).collect();
    index.add_batch(&group).map_err(Error::Index)?;
    *indexed = last;
    batch.clear();
    Ok(())
}

#[cfg(test)]
mod attachment_tests;
#[cfg(test)]
mod discard_tests;
#[cfg(test)]
mod proposed_tests;
#[cfg(test)]
mod reading_tests;
#[cfg(test)]
mod rejections_tests;
#[cfg(test)]
mod safety_tests;
#[cfg(test)]
mod scan_tests;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod truth_tests;
