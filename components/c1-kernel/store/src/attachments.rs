//! **Door 7 — attachments** (D-34, D-196, D-306, D-364): storing a file
//! uploaded before its action, with its uploader; whether it is held for an
//! actor; fetching it; its holders; removing orphans. The time of each is
//! given by the caller, from the clock (D-188): the kernel keeps none.
//!
//! *Not yet:* storing the file of a document issued (C13, stage 7);
//! redacting a file's content, with redaction.

use std::fs::File;
use std::io::Read;

use kernel_form::{Action, Fingerprint, Id};

use crate::{Error, Kernel};

impl Kernel {
    /// **Store a file**, uploaded by `uploader` at `at` (seconds): its
    /// fingerprint, the same answer whether the store held it or not; the
    /// uploader waits with it for 24 hours.
    pub fn store_file(
        &mut self,
        content: impl Read,
        uploader: &Id,
        at: i64,
    ) -> Result<Fingerprint, Error> {
        self.writable()?;
        Ok(self.files.store(content, uploader, at)?)
    }

    /// **Held for this actor?** — whether `actor` uploaded the file within
    /// the waiting time before `at`; for the write gate (D-196).
    pub fn held_for(&self, file: &Fingerprint, actor: &Id, at: i64) -> Result<bool, Error> {
        Ok(self.files.held_for(file, actor, at)?)
    }

    /// **Fetch** a file whole, to be read; `None` if the store does not
    /// hold it, refused if it was changed on the disk (D-34; F-30). For the
    /// read gate, which releases it (D-110).
    pub fn fetch_file(&self, file: &Fingerprint) -> Result<Option<File>, Error> {
        Ok(self.files.fetch(file)?)
    }

    /// **Its holders** — every action that names the file, whole, with its
    /// facts: the facts that refer to the file (D-306, D-355). With the chain
    /// broken, those that can still be proved — perhaps not all —; refused if
    /// there is none of them, though there is, or may be, one past the break.
    pub fn file_holders(&self, file: &Fingerprint) -> Result<Vec<(u64, Action)>, Error> {
        self.ready()?;
        let positions = self.index.holders(file).map_err(Error::Index)?;
        let mut out = Vec::with_capacity(positions.len());
        let mut unproved = None;
        for p in positions {
            match self.changes(p, 1) {
                Ok(held) => out.extend(held),
                Err(e @ Error::Broken(_)) => unproved = Some(e),
                Err(e) => return Err(e),
            }
        }
        match unproved {
            Some(e) if out.is_empty() => Err(e),
            None if out.is_empty() && self.falls_short() => {
                Err(Error::PastTheBreak { last: self.last() })
            }
            _ => Ok(out),
        }
    }

    /// Removes the files no action names whose waiting time ended before
    /// `now`; gives them. Run by the program from time to time. Never while
    /// writing is closed: past a broken chain, the indexes may not know
    /// every action that names a file.
    pub fn remove_orphans(&mut self, now: i64) -> Result<Vec<Fingerprint>, Error> {
        self.writable()?;
        self.ready()?;
        let index = &self.index;
        Ok(self.files.remove_orphans(now, |f| {
            index
                .holders(f)
                .map(|h| !h.is_empty())
                .map_err(kernel_files::Error::Db)
        })?)
    }
}
