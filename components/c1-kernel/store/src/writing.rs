//! **Whether writing is open** (D-238, D-240; F-30): closed once, until the
//! kernel is opened again. A chain found broken is noted in a file of its
//! own, `chain-broken`, which the next opening takes as: check the whole
//! chain. A file of its own, so that neither a value store that cannot be
//! written then, nor one put back from a backup later, loses the note.

use std::cell::{Cell, RefCell};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel_journal::Broken;

use crate::Closed;

const NOTE: &str = "chain-broken";

#[derive(Debug)]
pub(crate) struct Writing {
    folder: PathBuf,
    closed: OnceLock<Closed>,
    /// A break met, and not yet noted on the disk.
    unnoted: RefCell<Option<Broken>>,
    noted: Cell<bool>,
}

impl Writing {
    pub fn open(folder: &Path) -> Writing {
        Writing {
            folder: folder.to_owned(),
            closed: OnceLock::new(),
            unnoted: RefCell::new(None),
            noted: Cell::new(false),
        }
    }

    /// Why writing is closed, if it is.
    pub fn closed(&self) -> Option<&Closed> {
        self.note();
        self.closed.get()
    }

    /// Closes writing at a break of the chain.
    pub fn broken(&self, b: &Broken) {
        let _ = self.closed.set(Closed::Chain(b.clone()));
        if !self.noted.get() {
            self.unnoted.replace(Some(b.clone()));
            self.note();
        }
    }

    /// Closes writing: what is stored is not known.
    pub fn not_known(&self, why: String) {
        let _ = self.closed.set(Closed::Storing(why));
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
