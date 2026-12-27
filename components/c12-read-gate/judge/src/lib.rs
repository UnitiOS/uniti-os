//! **C12 — Read gate: every release of meaning, for one reader at one time**
//! — as far as slice 3 of stage 1: reading one entity, a list of a concept,
//! a search in it, and what refers to an entity, with the read rules over what is recorded (layer 1), the floor,
//! and the record of releases.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c12-read-gate.md`;
//! the meaning of a read rule, `c2-model-store/12-module-text-format.md`,
//! "The read rule"; the approved findings F-9, F-24, and F-60.
//!
//! **Closed unless opened** (discipline 3), and closed where it is not built:
//! an agent is refused altogether until it may read (slice 4 of stage 1).
//! *Not yet:* free questions and layer 2, traces, files, rejections,
//! messages, whose statement a value is. The model itself, as far as the
//! words of its cards (slice 2).

mod confirmation;
mod judge;
mod proposal;
mod reading;
mod releases;

pub use confirmation::{Confirmation, Named, confirmation};
pub use evaluator::{Number, Reason, Time, Value};
pub use judge::Why;
pub use proposal::{Change, How, Leaves, Proposal, Put, Touches, proposal};
pub use reading::{
    Asked, Cell, Entity, List, Model, One, Page, Scope, Shown, list, model, one, referring, search,
    told, why,
};
pub use releases::Releases;

/// Why nothing is shown at all. Never told as "not there", nor as empty.
#[derive(Debug)]
pub enum Error {
    Kernel(kernel::Error),
    Model(model_store::Error),
    Evaluator(evaluator::Error),
    /// The module set could not be told (read rules that cannot be loaded
    /// close everything: the floor).
    Resolver(String),
    /// The reader is an agent: what it may see is built in slice 4.
    Agent,
    /// What was to be released could not be recorded, so it was not.
    Releases(std::io::Error),
    /// The reasons of a closed answer are told on an example kernel only.
    NotAnExample,
    Wrong(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Kernel(e) => write!(f, "{e}"),
            Error::Model(e) => write!(f, "{e}"),
            Error::Evaluator(e) => write!(f, "{e}"),
            Error::Resolver(why) | Error::Wrong(why) => f.write_str(why),
            Error::Agent => f.write_str("an agent may not read yet"),
            Error::Releases(e) => write!(f, "the record of releases: {e}"),
            Error::NotAnExample => f.write_str("why something is closed is told of examples only"),
        }
    }
}

impl std::error::Error for Error {}

impl From<kernel::Error> for Error {
    fn from(e: kernel::Error) -> Error {
        Error::Kernel(e)
    }
}

impl From<model_store::Error> for Error {
    fn from(e: model_store::Error) -> Error {
        Error::Model(e)
    }
}

impl From<evaluator::Error> for Error {
    fn from(e: evaluator::Error) -> Error {
        Error::Evaluator(e)
    }
}

impl From<evaluator::Fault> for Error {
    fn from(e: evaluator::Fault) -> Error {
        Error::Evaluator(e.into())
    }
}
