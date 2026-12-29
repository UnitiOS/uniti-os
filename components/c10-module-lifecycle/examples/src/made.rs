//! **The kernel of one example** (door 3): born for it, and discarded after
//! it.
//!
//! **Three things that belong together never part.** A kernel of the kind
//! *example*, the clock that stands where the example says, and the answer to
//! "which module set does it use" are made in one place, [`Made::born`], and
//! none is handed out: so
//!
//! - a clock that was set reaches no other kernel — a main or a test kernel
//!   goes by the server's (D-188);
//! - the set of an example is no answer for another kernel (F-68).

use std::path::{Path, PathBuf};

use kernel::door_9::{self, Kind};
use kernel::{Kernel, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{ModelStore, door_36};
use reactions_and_clock::{Clock, door_1};

/// Owned by the standard's form: an entity is of several concepts (FACT-7).
const TYPE: &str = "standard/type";

/// Why an example could not be prepared: never taken for one that failed.
#[derive(Debug)]
pub enum Error {
    Kernel(kernel::Error),
    Model(model_store::Error),
    /// The set of an example, asked for a kernel that is not its own.
    AnotherKernel,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Kernel(e) => write!(f, "{e}"),
            Error::Model(e) => write!(f, "{e}"),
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

impl From<model_store::Error> for Error {
    fn from(e: model_store::Error) -> Error {
        Error::Model(e)
    }
}

/// The kernel of one example, its clock, and the set it uses.
pub struct Made {
    kernel: Kernel,
    clock: Clock,
    // The mark fails as soon as they are used.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "asked by the write gate at the starting facts (F-67)"
        )
    )]
    uses: Uses,
}

impl Made {
    /// The bare birth (D-88; F-68): an empty kernel in `folder`, which holds
    /// none, told of every property of `set`. Its clock stands at `at`.
    pub fn born(
        graph: &ModelStore,
        set: &SetFingerprint,
        (folder, zone): (&Path, &str),
        at: i64,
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
            door_9::discard(kernel)?;
            return Err(e.into());
        }
        Ok(Made {
            kernel,
            clock: door_1::set(at),
            uses,
        })
    }

    /// Its clock stands at `at` from now on.
    pub fn stand(&mut self, at: i64) {
        self.clock = door_1::set(at);
    }

    /// Nothing of it is left.
    pub fn discard(self) -> Result<(), Error> {
        Ok(door_9::discard(self.kernel)?)
    }

    /// The three together, for the doors that take them.
    #[cfg(test)]
    pub(crate) fn parts(&self) -> (&Kernel, &Clock, &Uses) {
        (&self.kernel, &self.clock, &self.uses)
    }
}

/// The answer to the graph's door 1 for one example's kernel, and for no
/// other (F-68): it holds no installation that could be read.
#[derive(Clone, Debug)]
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
