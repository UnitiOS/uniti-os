//! **C1 — Kernel: one organisation's kernel on disk** — the journal and the
//! value store in the organisation's folder, written together under the
//! kernel's guard (door 1), read back together.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c1-kernel/04-doors.md`,
//! door 1 and the order guard (D-48, D-155, D-364);
//! `05-physical-form.md`, path 1 and rows 1 – 3 (D-117, D-153, D-238); the
//! approved finding F-2 (`docs/findings.md`).
//!
//! | In the folder | Holds |
//! |---|---|
//! | `journal/` | The journal's segments (`kernel-journal`) |
//! | `values.sqlite` | The value store (`kernel-values`) |
//!
//! **Adding a group** holds three steps in order (D-97): the guard — still
//! valid? —, numbering, durable storing — the values first, then the
//! journal's records. A group is confirmed once its records are on the disk;
//! a crash before leaves values of positions past the journal's last, which
//! opening forgets.
//!
//! **Writing closes** when the chain does not hold (D-238): the kernel stays
//! readable, every write is refused, and it opens again only when the chain
//! passes its check again (D-240) — here, when it is opened again and holds.

mod held;

use std::fmt;
use std::path::Path;

use kernel_form::{Action, Guard, KernelError};
use kernel_journal::{Broken, Fault, Journal, Record, value};
use kernel_values::{Entry, Values};
use shared::canonical::canonical;
use shared::json::Json;

use held::Index;

/// Why writing is closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Closed {
    /// The chain does not hold (D-238).
    Chain(Broken),
    /// Storing a group failed half way: open the kernel again, which cuts
    /// what was not confirmed.
    Storing(String),
}

impl fmt::Display for Closed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Closed::Chain(b) => write!(f, "the chain does not hold: {b}"),
            Closed::Storing(why) => write!(f, "storing failed: {why}"),
        }
    }
}

/// Why a group was not added.
#[derive(Debug, PartialEq, Eq)]
pub enum AddError {
    /// The kernel's guard refuses it: an error to the write gate (D-44).
    Refused(KernelError),
    /// Writing is closed; the write gate refuses with `writing_closed`
    /// (D-240).
    WritingClosed(Closed),
    /// The disk refused the values; nothing was stored.
    Disk(String),
}

impl fmt::Display for AddError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddError::Refused(e) => write!(f, "{e}"),
            AddError::WritingClosed(c) => write!(f, "writing is closed: {c}"),
            AddError::Disk(why) => write!(f, "the disk refused the values: {why}"),
        }
    }
}

impl std::error::Error for AddError {}

/// Why a kernel could not be opened or read.
#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Values(kernel_values::Error),
    /// The chain does not hold.
    Broken(Broken),
    /// A record names a value the value store does not hold.
    ValueMissing {
        position: u64,
        key: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::Values(e) => write!(f, "the value store: {e}"),
            Error::Broken(b) => write!(f, "the chain does not hold: {b}"),
            Error::ValueMissing { position, key } => {
                write!(f, "position {position}: no value under {key}")
            }
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}

impl From<kernel_values::Error> for Error {
    fn from(e: kernel_values::Error) -> Error {
        Error::Values(e)
    }
}

impl From<Fault> for Error {
    fn from(f: Fault) -> Error {
        match f {
            Fault::Io(e) => Error::Io(e),
            Fault::Broken(b) => Error::Broken(b),
        }
    }
}

/// One organisation's kernel.
#[derive(Debug)]
pub struct Kernel {
    journal: Journal,
    values: Values,
    held: Index,
    closed: Option<Closed>,
}

impl Kernel {
    /// Opens the kernel in an organisation's folder, made empty if it is
    /// not there. A chain that does not hold opens it closed for writing.
    pub fn open(folder: &Path) -> Result<Kernel, Error> {
        std::fs::create_dir_all(folder)?;
        let journal = Journal::open(&folder.join("journal"))?;
        let mut values = Values::open(&folder.join("values.sqlite"))?;
        let mut closed = journal.broken().cloned().map(Closed::Chain);
        if closed.is_none() {
            values.forget_after(journal.last())?;
        }
        let mut held = Index::default();
        match journal.scan(|r| held.add(r.position, &r.action)) {
            Ok(()) => {}
            Err(Fault::Broken(b)) => closed = closed.or(Some(Closed::Chain(b))),
            Err(Fault::Io(e)) => return Err(Error::Io(e)),
        }
        Ok(Kernel {
            journal,
            values,
            held,
            closed,
        })
    }

    /// The position of the last action; 0 for an empty kernel.
    pub fn last(&self) -> u64 {
        self.journal.last()
    }

    /// Why writing is closed, if it is.
    pub fn closed(&self) -> Option<&Closed> {
        self.closed.as_ref()
    }

    /// **Door 1.** Adds a group of actions that follows position `follows`
    /// — 0 in an empty kernel —, all or nothing (D-48, D-364). Gives the
    /// position of its first action; the rest follow one by one.
    pub fn add(&mut self, follows: u64, actions: &[Action]) -> Result<u64, AddError> {
        if let Some(c) = &self.closed {
            return Err(AddError::WritingClosed(c.clone()));
        }
        let first = Guard::check(&self.held, follows, actions).map_err(AddError::Refused)?;
        if actions.is_empty() {
            return Ok(first);
        }
        let mut entries = Vec::new();
        for (i, a) in actions.iter().enumerate() {
            let position = first + i as u64;
            let mut keep = |key: String, json: Json| {
                let value = String::from_utf8(canonical(&json)).unwrap_or_default();
                entries.push(Entry {
                    key,
                    position,
                    value,
                });
            };
            if let Some(name) = &a.name {
                keep(kernel_journal::name_key(&a.id), Json::Text(name.clone()));
            }
            if let Some(reason) = &a.reason {
                keep(
                    kernel_journal::reason_key(&a.id),
                    Json::Text(reason.clone()),
                );
            }
            for f in &a.facts {
                if let Some(v) = &f.value {
                    keep(kernel_journal::value_key(&f.id), value::write(v));
                }
            }
        }
        self.values
            .put(&entries)
            .map_err(|e| AddError::Disk(e.to_string()))?;
        if let Err(e) = self.journal.append(actions) {
            let c = Closed::Storing(e.to_string());
            self.closed = Some(c.clone());
            return Err(AddError::WritingClosed(c));
        }
        for (i, a) in actions.iter().enumerate() {
            self.held.add(first + i as u64, a);
        }
        Ok(first)
    }

    /// Reads every action from the first, with its values and words, the
    /// whole chain checked, in order of position.
    pub fn scan(&self, mut each: impl FnMut(u64, Action)) -> Result<(), Error> {
        let mut failed = None;
        self.journal.scan(|r| {
            if failed.is_none() {
                match self.whole(r) {
                    Ok((p, a)) => each(p, a),
                    Err(e) => failed = Some(e),
                }
            }
        })?;
        failed.map_or(Ok(()), Err)
    }

    /// A record with its values and words put back.
    fn whole(&self, r: Record) -> Result<(u64, Action), Error> {
        let position = r.position;
        let text = |key: String| -> Result<String, Error> {
            let json = self.json(position, key.clone())?;
            json.as_text()
                .map(str::to_owned)
                .ok_or(Error::ValueMissing { position, key })
        };
        let mut a = r.action;
        if r.has_name {
            a.name = Some(text(kernel_journal::name_key(&a.id))?);
        }
        if r.has_reason {
            a.reason = Some(text(kernel_journal::reason_key(&a.id))?);
        }
        for f in &mut a.facts {
            if f.kind.has_value() {
                let key = kernel_journal::value_key(&f.id);
                let json = self.json(position, key.clone())?;
                f.value = Some(value::read(&json).ok_or(Error::ValueMissing { position, key })?);
            }
        }
        Ok((position, a))
    }

    fn json(&self, position: u64, key: String) -> Result<Json, Error> {
        let missing = || Error::ValueMissing {
            position,
            key: key.clone(),
        };
        let text = self.values.get(&key)?.ok_or_else(missing)?;
        shared::json::read(&text).map_err(|_| missing())
    }
}

#[cfg(test)]
mod tests;
