//! **C12 — Read gate: every release of meaning, for one reader at one time**
//! — as far as slice 3 of stage 1: reading one entity, a list of a concept,
//! a search in it, and what refers to an entity, with the read rules over what is recorded (layer 1), the floor,
//! and the record of releases.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c12-read-gate.md`;
//! the meaning of a read rule, `c2-model-store/12-module-text-format.md`,
//! "The read rule"; the approved findings F-9, F-24, and F-60.
//!
//! **Closed unless opened** (discipline 3), and closed where it is not built.
//! **An agent in a chat, with no workflow**, reads under its task what the
//! person it works for may, but nothing personal (D-180, point 1; F-66); one
//! with a workflow, or woken by a reaction, not at all yet.
//! *Not yet:* free questions and layer 2, traces, files, rejections,
//! messages, whose statement a value is. The model itself, as far as the
//! words of its cards (slice 2).

mod client;
mod confirmation;
mod judge;
mod proposal;
mod reading;
mod releases;
mod schema;
mod task;

pub use client::client;
pub use confirmation::{Confirmation, Named, confirmation};
pub use evaluator::{Number, Reason, Time, Value};
pub use judge::Why;
pub use proposal::{Change, How, Leaves, Proposal, Put, Touches, proposal};
pub use reading::{
    Asked, Cell, Claims, Entity, List, Model, OnBehalf, One, Page, Scope, Shown, list, model, one,
    open_for_agent, referring, search, there_for_agent, told, why,
};
pub use releases::Releases;
pub use schema::schema;

/// Why nothing is shown at all. Never told as "not there", nor as empty.
#[derive(Debug)]
pub enum Error {
    Kernel(kernel::Error),
    Model(model_store::Error),
    Evaluator(evaluator::Error),
    /// The module set could not be told (read rules that cannot be loaded
    /// close everything: the floor).
    Resolver(String),
    /// Not for an agent: a person's own page, or not built yet (a workflow).
    Agent,
    /// An agent with no task of its own that has not ended: it reads nothing
    /// (the floor). Never said which of these it is.
    TaskLife,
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
            Error::Agent => f.write_str("not for an agent"),
            Error::TaskLife => f.write_str("it has no task that has not ended"),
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
