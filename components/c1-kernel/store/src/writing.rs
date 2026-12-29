//! **Whether writing is open** (D-238, D-240; F-30): closed once, until the
//! kernel is opened again. A chain found broken is noted in a file of its
//! own, `chain-broken`, which the next opening takes as: check the whole
//! chain. A file of its own, so that neither a value store that cannot be
//! written then, nor one put back from a backup later, loses the note.
//!
//! **Only the opening at a start mends a break** (D-240, F-59): of a record
//! changed at the very end, nothing but the memory of who wrote it knows, so
//! that an opening finds the chain whole. What the program opens again by
//! itself after a fault stays closed for every break it met since it began.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use kernel_journal::Broken;

use crate::Closed;
use crate::rejections::of_the_rejections;

pub(crate) const NOTE: &str = "chain-broken";

/// The breaks met since the program began, by the kernel's folder and in
/// which of its two journals: kept here too, for the disk may refuse the note.
static MET: Mutex<BTreeMap<(PathBuf, bool), Broken>> = Mutex::new(BTreeMap::new());

fn met() -> MutexGuard<'static, BTreeMap<(PathBuf, bool), Broken>> {
    MET.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One name for a folder, however it is reached.
fn one_name(folder: &Path) -> PathBuf {
    folder.canonicalize().unwrap_or_else(|_| folder.to_owned())
}

#[derive(Debug)]
pub(crate) struct Writing {
    folder: PathBuf,
    /// As the breaks met know it.
    named: PathBuf,
    /// Two reasons: a break counts before what is not known, for it is not
    /// mended by opening again.
    broken: OnceLock<Closed>,
    storing: OnceLock<Closed>,
    /// A break met, and not yet noted on the disk.
    unnoted: RefCell<Option<Broken>>,
    noted: Cell<bool>,
}

impl Writing {
    pub fn open(folder: &Path) -> Writing {
        Writing {
            folder: folder.to_owned(),
            named: one_name(folder),
            broken: OnceLock::new(),
            storing: OnceLock::new(),
            unnoted: RefCell::new(None),
            noted: Cell::new(false),
        }
    }

    /// Why writing is closed, if it is.
    pub fn closed(&self) -> Option<&Closed> {
        self.note();
        self.broken.get().or(self.storing.get())
    }

    /// Closes writing at a break of the chain.
    pub fn broken(&self, b: &Broken) {
        let _ = self.broken.set(Closed::Chain(b.clone()));
        let at = (self.named.clone(), of_the_rejections(b));
        met().entry(at).or_insert_with(|| b.clone());
        if !self.noted.get() {
            self.unnoted.replace(Some(b.clone()));
            self.note();
        }
    }

    /// Closes writing: what is stored is not known.
    pub fn not_known(&self, why: String) {
        let _ = self.storing.set(Closed::Storing(why));
    }

    /// The first break met here since the program began, or since it was
    /// opened at a start: of the facts, and of the rejections.
    pub fn met(&self) -> [Option<Broken>; 2] {
        let met = met();
        [false, true].map(|which| met.get(&(self.named.clone(), which)).cloned())
    }

    /// Opened at a start: what the check finds now counts.
    pub fn at_a_start(&self) {
        met().retain(|(folder, _), _| *folder != self.named);
    }

    /// Whether a break was met before and the chain has not held since. A
    /// note that cannot be looked for counts as one.
    pub fn was_broken(&self) -> bool {
        self.folder.join(NOTE).try_exists().unwrap_or(true)
    }

    /// The whole chain holds again. A note that cannot be taken away asks
    /// only for the same check at the next opening.
    pub fn whole(&self) {
        let _ = fs::remove_file(self.folder.join(NOTE));
    }

    /// Notes a break met. If the disk refuses, it is tried again whenever
    /// writing is asked for, and when the kernel is let go.
    fn note(&self) {
        let mut unnoted = self.unnoted.borrow_mut();
        if unnoted.as_ref().is_some_and(|b| self.write(b).is_ok()) {
            *unnoted = None;
            self.noted.set(true);
        }
    }

    fn write(&self, b: &Broken) -> io::Result<()> {
        let mut file = File::create(self.folder.join(NOTE))?;
        writeln!(file, "{b}")?;
        file.sync_all()?;
        kernel_files::sync_dir(&self.folder)
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        self.note();
    }
}
