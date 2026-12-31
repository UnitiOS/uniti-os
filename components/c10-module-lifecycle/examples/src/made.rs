//! **The kernel of one example** (door 3): born for it, and discarded after
//! it.
//!
//! **Three things that belong together never part.** A kernel of the kind
//! *example*, the clock that stands where the example says, and the answer to
//! "which module set does it use" meet in [`Made`] alone, and none is handed
//! out to be used with another: so
//!
//! - a clock that was set reaches no other kernel — a main or a test kernel
//!   goes by the server's (D-188): it is made where this kernel is given to a
//!   gate, and is gone after it;
//! - the set of an example is no answer for another kernel (F-68).

use std::path::{Path, PathBuf};

use kernel::door_9::{self, Kind};
use kernel::{Id, Kernel, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{ModelStore, door_36};
use reactions_and_clock::door_1 as the_clock;
use read_gate::door_1::{Asked, Why, why};
use write_gate::Answer;
use write_gate::door_1::{After, By, NotStarted, Sent, Starting, start, submit};

/// Owned by the standard's form: an entity is of several concepts (FACT-7).
pub(crate) const TYPE: &str = "standard/type";

/// Why an example could not be prepared: never taken for one that failed.
#[derive(Debug)]
pub enum Error {
    Kernel(kernel::Error),
    Model(model_store::Error),
    Evaluator(evaluator::Error),
    Gate(write_gate::Fault),
    Read(read_gate::Error),
    /// While this example was run, by its address.
    Running(String, Box<Error>),
    /// The first; and then its kernel could not be discarded either, for the
    /// second: something of it is left.
    Left(Box<Error>, Box<Error>),
    /// The set of an example, asked for a kernel that is not its own.
    AnotherKernel,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Kernel(e) => write!(f, "{e}"),
            Error::Model(e) => write!(f, "{e}"),
            Error::Evaluator(e) => write!(f, "{e}"),
            Error::Gate(e) => write!(f, "the write gate: {e:?}"),
            Error::Read(e) => write!(f, "the read gate: {e}"),
            Error::Running(example, e) => write!(f, "{example}: {e}"),
            Error::Left(why, left) => {
                write!(f, "{why}; and its kernel was not discarded: {left}")
            }
            Error::AnotherKernel => {
                f.write_str("the module set of an example is asked for another kernel")
            }
        }
    }
}

impl std::error::Error for Error {}

impl From<door_9::NotDiscarded> for Error {
    fn from(e: door_9::NotDiscarded) -> Error {
        Error::Kernel(e.why)
    }
}

impl From<kernel::Error> for Error {
    fn from(e: kernel::Error) -> Error {
        Error::Kernel(e)
    }
}

impl From<evaluator::Error> for Error {
    fn from(e: evaluator::Error) -> Error {
        Error::Evaluator(e)
    }
}

impl From<write_gate::Fault> for Error {
    fn from(e: write_gate::Fault) -> Error {
        Error::Gate(e)
    }
}

impl From<read_gate::Error> for Error {
    fn from(e: read_gate::Error) -> Error {
        Error::Read(e)
    }
}

impl From<model_store::Error> for Error {
    fn from(e: model_store::Error) -> Error {
        Error::Model(e)
    }
}

/// The kernel of one example, and the set it uses.
pub struct Made {
    kernel: Kernel,
    uses: Uses,
}

impl Made {
    /// The bare birth (D-88; F-68): an empty kernel in `folder`, which holds
    /// none, told of every property of `set`.
    pub fn born(
        graph: &ModelStore,
        set: &SetFingerprint,
        (folder, zone): (&Path, &str),
    ) -> Result<Made, Error> {
        let properties = door_36::properties(graph, set)?;
        let properties = properties.into_iter().map(|p| door_9::Property {
            address: p.address,
            many: p.many,
            searchable: p.searchable,
        });
        let mut register = vec![door_9::Property {
            address: TYPE.to_owned(),
            many: true,
            searchable: false,
        }];
        register.extend(properties);
        let mut kernel = door_9::birth(folder, Kind::Example, zone)?;
        let uses = Uses {
            set: set.clone(),
            folder: door_13::state(&kernel).folder,
        };
        if let Err(e) = door_9::register(&mut kernel, &register) {
            return Err(match door_9::discard(kernel) {
                Ok(()) => e.into(),
                Err(left) => Error::Left(Box::new(e.into()), Box::new(left.into())),
            });
        }
        Ok(Made { kernel, uses })
    }

    pub fn kernel(&self) -> &Kernel {
        &self.kernel
    }

    /// The starting facts, unchecked (F-67); gives their identifiers in the
    /// order given.
    pub fn start(&mut self, graph: &ModelStore, facts: &[Starting]) -> Result<Vec<Id>, NotStarted> {
        start(&mut self.kernel, graph, &self.uses, facts)
    }

    /// The action of the example, through the write gate, its clock standing
    /// at `at`.
    pub fn submit(&mut self, graph: &ModelStore, at: i64, by: &By, sent: Sent) -> Option<Answer> {
        let (clock, sent) = (the_clock::set(at), [sent]);
        let kernel = &mut self.kernel;
        submit(kernel, graph, &self.uses, &clock, by, &sent, After::Stop).pop()
    }

    /// The kinds this actor may surely not do, at `at`.
    #[cfg(test)]
    pub(crate) fn may_not(&self, graph: &ModelStore, at: i64, actor: &Id) -> Vec<String> {
        let clock = the_clock::set(at);
        let of = (actor, None);
        let told = write_gate::door_4::may_not(&self.kernel, graph, &self.uses, &clock, of);
        told.expect("known").into_keys().collect()
    }

    /// Why something is closed to a reader, who reads at `at`; `None` where
    /// it is visible.
    pub fn why(
        &self,
        graph: &ModelStore,
        at: i64,
        asked: &Asked<'_>,
        (entity, property): (&Id, Option<&str>),
    ) -> Result<Option<Why>, Error> {
        let clock = the_clock::set(at);
        let from = (&self.uses, &clock);
        Ok(why((&self.kernel, graph), from, asked, entity, property)?)
    }

    /// Nothing of it is left.
    pub fn discard(self) -> Result<(), Error> {
        Ok(door_9::discard(self.kernel)?)
    }

    #[cfg(test)]
    pub(crate) fn uses(&self) -> &Uses {
        &self.uses
    }
}

/// The answer to the graph's door 1 for one example's kernel, and for no
/// other (F-68): it holds no installation that could be read.
#[derive(Debug)]
pub(crate) struct Uses {
    set: SetFingerprint,
    folder: PathBuf,
}

impl SetResolver<Kernel> for Uses {
    type Error = Error;

    /// The same at every time: an example has one set.
    fn set(&self, kernel: &Kernel, _: At) -> Result<Option<SetFingerprint>, Error> {
        // Two kernels are never open in one folder (F-21), so that the folder
        // tells one from another.
        let state = door_13::state(kernel);
        if state.kind != Kind::Example || state.folder != self.folder {
            return Err(Error::AnotherKernel);
        }
        Ok(Some(self.set.clone()))
    }
}
