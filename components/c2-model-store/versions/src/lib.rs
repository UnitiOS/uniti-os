//! C2 — Model store: **the local store** of an organisation (D-62, D-171) and
//! the module sets compiled from it (D-63).
//!
//! The store is **truth, and only ever added to**: one file per version, its
//! document in the one writing, named by its fingerprint. What is compiled is
//! **derived**: kept in memory by the fingerprint of its set, built again
//! after a restart.
//!
//! *Not yet:* the freeze record and the signature of the home, stored beside
//! the document (slice 5 of stage 1); what is compiled is never dropped.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use model_store_ir::Module;
use model_store_link::plan::{Example, NotRun, Plans};
use model_store_link::{Address, Set};
use model_store_read::Finding;

/// Why the store could not do it: an error, never a rejection (D-60).
#[derive(Debug)]
pub enum Error {
    Disk(io::Error),
    /// A file of the store is not the version its name says.
    Damaged(PathBuf),
    /// Not a whole document of the format: why, or its findings.
    NotADocument(String),
    Findings(Vec<Finding>),
    /// Another document is stored as this version: `owner/module@v1`.
    Exists(String),
    /// Not `v1`, `v2`, …, or not the number after the last one stored: what
    /// it should be, and what it is.
    Number(String, String),
    /// A module it uses is not stored.
    Missing(String),
    /// The module asked for is not of the set.
    NotOfTheSet(String),
    /// No set of this fingerprint was compiled here.
    UnknownSet(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Disk(e) => write!(f, "the model store: {e}"),
            Error::Damaged(path) => {
                write!(f, "{}: not the version its name says", path.display())
            }
            Error::NotADocument(why) => write!(f, "not a module document: {why}"),
            Error::Findings(found) => {
                let first = found.first().map(|f| format!("{} at {}", f.check, f.path));
                let first = first.unwrap_or_default();
                write!(f, "{} findings, the first {first}", found.len())
            }
            Error::Exists(which) => write!(f, "{which} is stored, with another content"),
            Error::Number(next, is) => write!(f, "the next version is {next}, not {is}"),
            Error::Missing(which) => write!(f, "{which} is not stored"),
            Error::NotOfTheSet(module) => write!(f, "{module} is not of the module set"),
            Error::UnknownSet(set) => write!(f, "no module set {set} is compiled"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Error {
        Error::Disk(e)
    }
}

/// A module set, compiled.
#[derive(Debug)]
pub struct Compiled {
    pub set: Set,
    pub plans: Arc<Plans>,
    members: Vec<Arc<Module>>,
    /// What could not be read of a draft among them: left out of the set.
    unread: Vec<Finding>,
}

type Version = (String, String);

#[derive(Default)]
struct Inside {
    versions: BTreeMap<Version, Arc<Module>>,
    sets: HashMap<String, Arc<Compiled>>,
}

pub struct Versions {
    folder: PathBuf,
    inside: Mutex<Inside>,
}

impl Versions {
    /// The store in `folder`, made if it is not there. Every version is read
    /// and held against its fingerprint, and none may be missing: neither
    /// one that is used, nor one before another of its module. *The last of
    /// a module, lost and used by none, is not seen here:* the kernel's facts
    /// name it, and then no set is found for them.
    pub fn open(folder: &Path) -> Result<Versions, Error> {
        fs::create_dir_all(folder)?;
        let mut versions = BTreeMap::new();
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            match path.extension().and_then(|e| e.to_str()) {
                Some("json") => {}
                // A writing that was cut off: never confirmed.
                Some("tmp") => {
                    fs::remove_file(&path)?;
                    continue;
                }
                _ => return Err(Error::Damaged(path)),
            }
            let damaged = || Error::Damaged(path.clone());
            let text = fs::read_to_string(&path)?;
            let module = read(&text).map_err(|_| damaged())?;
            let (version, fingerprint) = head(&module).ok_or_else(damaged)?;
            if path.file_name() != Some(file(fingerprint).as_ref())
                || versions.insert(version, Arc::new(module)).is_some()
            {
                return Err(damaged());
            }
        }
        let before = |(address, version): &Version| {
            let last = number(version)?.checked_sub(1)?;
            (last > 0).then(|| (address.clone(), format!("v{last}")))
        };
        let used = versions.values().flat_map(|m| uses(m));
        for used in used.chain(versions.keys().filter_map(before)) {
            if !versions.contains_key(&used) {
                return Err(Error::Missing(name(&used)));
            }
        }
        Ok(Versions {
            folder: folder.to_owned(),
            inside: Mutex::new(Inside {
                versions,
                sets: HashMap::new(),
            }),
        })
    }

    /// What it holds is only added to, so that a thread that stopped left it
    /// whole.
    fn inside(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Stores a version: whole, complete, and with everything it uses
    /// already here. Storing the same document again changes nothing.
    pub fn store(&self, text: &str) -> Result<(), Error> {
        let module = read(text)?;
        let Some((version, fingerprint)) = head(&module) else {
            return Err(Error::NotADocument("it names no version".into()));
        };
        let mut inside = self.inside();
        if let Some(there) = inside.versions.get(&version) {
            if there.fingerprint.as_deref() == Some(fingerprint) {
                return Ok(());
            }
            return Err(Error::Exists(name(&version)));
        }
        let stored = inside.versions.keys().filter(|v| v.0 == version.0);
        let last = stored.filter_map(|v| number(&v.1)).max().unwrap_or(0);
        if number(&version.1) != last.checked_add(1) {
            let next = format!("{}@v{}", version.0, last.saturating_add(1));
            return Err(Error::Number(next, version.1));
        }
        let lacks = model_store_check::complete(&module);
        if !lacks.is_empty() {
            return Err(Error::Findings(lacks));
        }
        for used in uses(&module) {
            if !inside.versions.contains_key(&used) {
                return Err(Error::Missing(name(&used)));
            }
        }
        let written = shared::canonical::canonical(&model_store_ir::write::document(&module));
        self.write(&file(fingerprint), &written)?;
        inside.versions.insert(version, Arc::new(module));
        Ok(())
    }

    /// Confirmed only when the disk holds it, its name included; not
    /// confirmed, it is not left there.
    fn write(&self, name: &str, text: &[u8]) -> io::Result<()> {
        let there = self.folder.join(name);
        let waiting = there.with_extension("tmp");
        let mut file = File::create(&waiting)?;
        file.write_all(text)?;
        file.sync_all()?;
        fs::rename(&waiting, &there)?;
        let held = File::open(&self.folder).and_then(|folder| folder.sync_all());
        if held.is_err() {
            fs::remove_file(&there)?;
        }
        held
    }

    /// The last version stored of every module, with the labels of its kinds
    /// of action by language: what one can do with it.
    pub fn last(&self) -> BTreeMap<String, (String, Vec<BTreeMap<String, String>>)> {
        let inside = self.inside();
        let mut last: BTreeMap<String, (u32, String, Arc<Module>)> = BTreeMap::new();
        for ((address, version), module) in &inside.versions {
            let n = number(version).unwrap_or(0);
            if last.get(address).is_none_or(|(there, ..)| *there < n) {
                last.insert(address.clone(), (n, version.clone(), module.clone()));
            }
        }
        let acts = |m: &Module| {
            let cards = m.cards.iter().flat_map(|c| c.values());
            let acts = cards.filter(|c| matches!(c.body, model_store_ir::Body::ActionKind(_)));
            acts.filter_map(|c| c.text.label.clone()).collect()
        };
        let all = last.into_iter();
        all.map(|(a, (_, version, m))| (a, (version, acts(&m))))
            .collect()
    }

    /// The set of these versions and everything they use, the drafts among
    /// them taken before what is stored. A draft compiles as far as it can,
    /// what it lacks told (D-64).
    pub fn compile(
        &self,
        roots: &[(&str, &str)],
        drafts: &[&str],
    ) -> Result<(Arc<Compiled>, Vec<Finding>), Error> {
        let mut versions = self.inside().versions.clone();
        let mut holes = Vec::new();
        let mut half: BTreeMap<Version, Vec<Finding>> = BTreeMap::new();
        for text in drafts {
            let (module, findings) = model_store_read::read_text(text)
                .map_err(|e| Error::NotADocument(e.to_string()))?;
            holes.extend(findings.iter().cloned());
            holes.extend(model_store_check::complete(&module));
            let Some((version, _)) = head(&module) else {
                return Err(Error::NotADocument("it names no version".into()));
            };
            // Of a version given twice, the last is the one taken.
            half.insert(version.clone(), findings);
            versions.insert(version, Arc::new(module));
        }
        for (module, version) in roots {
            if !versions.contains_key(&((*module).to_owned(), (*version).to_owned())) {
                return Err(Error::Missing(format!("{module}@{version}")));
            }
        }
        let store: Vec<&Module> = versions.values().map(Arc::as_ref).collect();
        let set = model_store_link::link(roots, &store);
        if let Some(known) = self.inside().sets.get(&set.fingerprint) {
            return Ok((known.clone(), holes));
        }
        let plans = Arc::new(model_store_link::plans(&set, &store));
        let members = set.modules.iter();
        let members: Vec<Version> = members
            .map(|(address, member)| (address.clone(), member.version.clone()))
            .collect();
        let unread = members.iter().filter_map(|v| half.remove(v)).flatten();
        let compiled = Arc::new(Compiled {
            plans,
            unread: unread.collect(),
            members: members
                .iter()
                .filter_map(|v| versions.get(v).cloned())
                .collect(),
            set,
        });
        let name = compiled.set.fingerprint.clone();
        self.inside().sets.insert(name, compiled.clone());
        Ok((compiled, holes))
    }

    /// A set compiled before, to be used: one with findings never is, since
    /// a rule that does not compile would be left out without a word. Nor
    /// one with a draft not wholly read. One that only lacks what a version
    /// to be frozen needs — a definition, a label — may be used.
    pub fn compiled(&self, set: &str) -> Result<Arc<Compiled>, Error> {
        let known = self.inside().sets.get(set).cloned();
        let known = known.ok_or_else(|| Error::UnknownSet(set.to_owned()))?;
        if !known.set.findings.is_empty() {
            return Err(Error::Findings(known.set.findings.clone()));
        }
        if !known.unread.is_empty() {
            return Err(Error::Findings(known.unread.clone()));
        }
        Ok(known)
    }
}

/// What a card says to people, by language.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardWords {
    pub module: String,
    pub label: BTreeMap<String, String>,
    pub definition: BTreeMap<String, String>,
}

impl Compiled {
    /// Who may read what of the set.
    pub fn readable(&self) -> model_store_link::Readable {
        let store: Vec<&Module> = self.members.iter().map(Arc::as_ref).collect();
        model_store_link::readable(&self.set, &store)
    }

    /// Every recorded property of the set, as a kernel is told of it.
    pub fn recorded(&self) -> BTreeMap<Address, model_store_link::Recorded> {
        let store: Vec<&Module> = self.members.iter().map(Arc::as_ref).collect();
        model_store_link::recorded(&self.set, &store)
    }

    /// The words of a card of the set — its label and definition by
    /// language — and the module it is of; `None` for no card of the set,
    /// such as a choice written only in its list.
    pub fn words(&self, address: &str) -> Option<CardWords> {
        let (module, name) = address.rsplit_once('/')?;
        let m = self
            .members
            .iter()
            .find(|m| m.address.as_deref() == Some(module))?;
        let card = m.cards.as_ref()?.get(name)?;
        let (mut label, mut definition) = (card.text.label.clone(), card.text.definition.clone());
        if let model_store_ir::Body::NotYetRead { parts, .. } = &card.body {
            let by_language = |key: &str| {
                let (_, x) = parts.iter().find(|(k, _)| k == key)?;
                let words = x.as_object()?.iter();
                let words = words.filter_map(|(l, t)| Some((l.clone(), t.as_text()?.to_owned())));
                Some(words.collect::<BTreeMap<_, _>>())
            };
            label = label.or_else(|| by_language("label"));
            definition = definition.or_else(|| by_language("definition"));
        }
        Some(CardWords {
            module: module.to_owned(),
            label: label.unwrap_or_default(),
            definition: definition.unwrap_or_default(),
        })
    }

    /// Every example of a module of the set: to be run, or why not.
    pub fn examples(
        &self,
        module: &str,
    ) -> Result<BTreeMap<Address, Result<Example, NotRun>>, Error> {
        if !self.set.modules.contains_key(module) {
            return Err(Error::NotOfTheSet(module.to_owned()));
        }
        let store: Vec<&Module> = self.members.iter().map(Arc::as_ref).collect();
        let found = model_store_link::examples(&self.set, &self.plans, &store, module);
        Ok(found)
    }
}

fn read(text: &str) -> Result<Module, Error> {
    match model_store_read::read_text(text) {
        Ok((module, findings)) if findings.is_empty() => Ok(module),
        Ok((_, findings)) => Err(Error::Findings(findings)),
        Err(e) => Err(Error::NotADocument(e.to_string())),
    }
}

fn name(v: &Version) -> String {
    format!("{}@{}", v.0, v.1)
}

/// The number of a version, `v1`, `v2`, …; a draft has none.
fn number(version: &str) -> Option<u32> {
    let n: u32 = version.strip_prefix('v')?.parse().ok()?;
    (format!("v{n}") == version).then_some(n)
}

fn head(m: &Module) -> Option<(Version, &str)> {
    let version = (m.address.clone()?, m.version.clone()?);
    Some((version, m.fingerprint.as_deref()?))
}

fn uses(m: &Module) -> impl Iterator<Item = Version> + '_ {
    let uses = m.uses.iter().flatten();
    uses.map(|(a, v)| (a.clone(), v.clone()))
}

/// `sha256-….json`: a colon is no part of a file's name everywhere.
fn file(fingerprint: &str) -> String {
    format!("{}.json", fingerprint.replace(':', "-"))
}

#[cfg(test)]
mod tests;
