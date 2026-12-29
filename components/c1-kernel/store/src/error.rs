//! Why the kernel refuses, or cannot answer.

use std::fmt;

use kernel_form::KernelError;
use kernel_journal::{Broken, Fault};

/// Why writing is closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Closed {
    /// The chain does not hold (D-238).
    Chain(Broken),
    /// Storing a group failed, and what is left of it on the disk is not
    /// known: open the kernel again, which tells (F-30).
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
    /// The disk refused; nothing was stored.
    Disk(String),
    /// The disk did not tell whether the group is stored, and writing is
    /// closed. Once the kernel is opened again, the group is recorded
    /// exactly if the last position reaches it: never answered as "not
    /// recorded" before (F-30).
    Unknown(String),
}

impl fmt::Display for AddError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddError::Refused(e) => write!(f, "{e}"),
            AddError::WritingClosed(c) => write!(f, "writing is closed: {c}"),
            AddError::Disk(why) => write!(f, "the disk refused: {why}"),
            AddError::Unknown(why) => {
                write!(f, "whether the group is stored is not known: {why}")
            }
        }
    }
}

impl std::error::Error for AddError {}

/// Why a kernel could not be opened, born, managed, or read.
#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Values(kernel_values::Error),
    Index(kernel_index::Error),
    /// The attachment store.
    Files(kernel_files::Error),
    /// The chain does not hold.
    Broken(Broken),
    /// The content of a file was changed on the disk: never handed out
    /// (D-34; F-30).
    FileDamaged(kernel_form::Fingerprint),
    /// A record names a value the value store does not hold, or holds
    /// damaged: no value, or another than the indexes took (F-21).
    ValueMissing {
        position: u64,
        key: String,
    },
    /// No kernel was born in this folder.
    NotBorn,
    /// The value store is of another format than this code reads.
    OtherFormat(String),
    /// The kernel in this folder is open already, here or in another
    /// program: one writer per kernel (F-21).
    InUse,
    /// The register refuses: born already, or a number of values changed.
    Register(kernel_values::Refused),
    /// Only an example's kernel is ever discarded: this is of another kind.
    NotAnExample(kernel_values::Kind),
    /// The folder is no longer the one this kernel was opened in: another may
    /// stand there.
    AnotherFolder,
    /// The kernel was opened through a link: what the link leads to would be
    /// emptied, and the folder itself left.
    ThroughALink,
    /// A time zone is written as an offset, such as `+07:00`.
    NotAnOffset(String),
    /// The zone is fixed once a fact has a date as its valid time (D-54).
    ZoneFixed,
    /// Writing is closed (D-240).
    WritingClosed(Closed),
    /// Reading needs to know whether the property holds one value or many,
    /// and the register does not know it (D-46).
    Unregistered(String),
    /// The indexes are behind the journal: they could not take a group, and
    /// catch up before the next, or on opening; reading waits until then.
    Behind,
    /// The chain is broken, and reading reaches only this position: a
    /// question as known later is refused, since what came after is not known.
    PastTheBreak {
        last: u64,
    },
    /// A search asked a property the register does not mark `searchable`
    /// (D-198).
    NotSearchable(String),
    /// A range has at least one bound, and both are numbers of one unit,
    /// dates, or instants (D-364).
    NotARange,
    /// "Plus this action" (D-104) with a recorded time that is no instant.
    NotATime(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::Values(e) => write!(f, "the value store: {e}"),
            Error::Index(e) => write!(f, "the indexes: {e}"),
            Error::Files(e) => write!(f, "the attachment store: {e}"),
            Error::Broken(b) => write!(f, "the chain does not hold: {b}"),
            Error::FileDamaged(file) => {
                write!(f, "the file {} was changed on the disk", file.as_str())
            }
            Error::ValueMissing { position, key } => {
                write!(
                    f,
                    "position {position}: the value under {key} is missing or damaged"
                )
            }
            Error::NotBorn => write!(f, "no kernel was born here"),
            Error::OtherFormat(found) => {
                write!(f, "the value store is of format {found:?}, not read here")
            }
            Error::InUse => write!(f, "the kernel is open already: one program at a time"),
            Error::Register(r) => write!(f, "the register: {r}"),
            Error::NotAnExample(kind) => {
                write!(f, "a {} kernel is never discarded", kind.as_str())
            }
            Error::AnotherFolder => {
                write!(f, "the folder is not the one the kernel was opened in")
            }
            Error::ThroughALink => {
                write!(f, "a kernel opened through a link is not discarded")
            }
            Error::NotAnOffset(z) => write!(f, "{z:?} is not an offset such as +07:00"),
            Error::ZoneFixed => write!(f, "a fact has a date as its valid time: the zone is fixed"),
            Error::WritingClosed(c) => write!(f, "writing is closed: {c}"),
            Error::Unregistered(p) => write!(f, "{p} is not in the register"),
            Error::Behind => write!(f, "the indexes are behind the journal"),
            Error::PastTheBreak { last } => write!(
                f,
                "the chain is broken: what is known is read up to position {last} only"
            ),
            Error::NotARange => write!(
                f,
                "a range is between numbers of one unit, dates, or instants"
            ),
            Error::NotATime(t) => write!(f, "{t:?} is not an instant"),
            Error::NotSearchable(p) => write!(f, "{p} is not marked searchable"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}

// The value store and the indexes share the error of SQLite: `?` names
// the value store, an index is named with `map_err(Error::Index)`.
impl From<kernel_values::Error> for Error {
    fn from(e: kernel_values::Error) -> Error {
        Error::Values(e)
    }
}

impl From<kernel_files::Error> for Error {
    fn from(e: kernel_files::Error) -> Error {
        match e {
            kernel_files::Error::Damaged(file) => Error::FileDamaged(file),
            e => Error::Files(e),
        }
    }
}

impl From<kernel_values::Refused> for Error {
    fn from(e: kernel_values::Refused) -> Error {
        Error::Register(e)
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
