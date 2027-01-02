//! **The set resolver** (D-65): which module set a kernel uses, read from
//! its installation facts with no model.

use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use kernel::{AsOf, Kernel, Value, door_2};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{ModelStore, door_44};

pub(crate) const INSTALLED_APPLICATION: &str = "uniti-base/system/installed_application";
pub(crate) const INSTALLED_SET: &str = "uniti-base/system/installed_set";

/// Why a set could not be told: never taken for "none yet".
#[derive(Debug)]
pub enum Error {
    Kernel(kernel::Error),
    Model(model_store::Error),
    /// What is installed is not what the kernel says it is.
    Installed(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Kernel(e) => write!(f, "{e}"),
            Error::Model(e) => write!(f, "{e}"),
            Error::Installed(why) => f.write_str(why),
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

/// One for the program. A set is compiled when it is first asked for, from
/// the versions stored, and held against the fingerprint recorded when it
/// was installed.
///
/// *Not yet:* the pointer to the current set (D-63): it is read from the
/// kernel at every question, one row of an index.
pub struct Sets<'a> {
    graph: &'a ModelStore,
    compiled: Mutex<HashSet<SetFingerprint>>,
}

impl<'a> Sets<'a> {
    pub fn new(graph: &'a ModelStore) -> Sets<'a> {
        Sets {
            graph,
            compiled: Mutex::default(),
        }
    }

    /// The set of an application, `owner/module@v1`, with all it uses; one
    /// with findings is no set to use.
    pub(crate) fn compile(&self, application: &str) -> Result<SetFingerprint, Error> {
        let Some((module, version)) = application.split_once('@') else {
            let why = format!("{application:?} is no version of a module");
            return Err(Error::Installed(why));
        };
        let found = door_44::compile(self.graph, &[(module, version)], &[])?;
        if !found.findings.is_empty() {
            return Err(model_store::Error::Findings(found.findings).into());
        }
        let mut known = self.compiled.lock().unwrap_or_else(PoisonError::into_inner);
        known.insert(found.set.clone());
        Ok(found.set)
    }

    fn is_compiled(&self, set: &SetFingerprint) -> bool {
        let known = self.compiled.lock().unwrap_or_else(PoisonError::into_inner);
        known.contains(set)
    }
}

/// The text a property was last given, as known at `r`, with its place.
pub(crate) fn installed(
    kernel: &Kernel,
    property: &str,
    r: AsOf,
) -> Result<Option<(String, u64)>, Error> {
    let Some(last) = door_2::last_of(kernel, property, r)? else {
        return Ok(None);
    };
    match last.fact.value {
        Some(Value::Text { text, .. }) => Ok(Some((text, last.position))),
        _ => Err(Error::Installed(format!("{property} is no text"))),
    }
}

impl SetResolver<Kernel> for Sets<'_> {
    type Error = Error;

    fn set(&self, kernel: &Kernel, at: At) -> Result<Option<SetFingerprint>, Error> {
        let r = match at {
            At::Current => AsOf::Position(kernel::door_13::state(kernel).last),
            At::Known(seconds) => AsOf::Instant(seconds),
            At::Position(n) => AsOf::Position(n),
        };
        let Some((set, position)) = installed(kernel, INSTALLED_SET, r)? else {
            return Ok(None);
        };
        let Some(set) = SetFingerprint::parse(&set) else {
            return Err(Error::Installed(format!("{set:?} is no fingerprint")));
        };
        if self.is_compiled(&set) {
            return Ok(Some(set));
        }
        // Installed with its application, in one action.
        let application = installed(kernel, INSTALLED_APPLICATION, AsOf::Position(position))?;
        let Some((application, _)) = application else {
            let why = "a module set is installed with no application".to_owned();
            return Err(Error::Installed(why));
        };
        let found = self.compile(&application)?;
        if found != set {
            let why = format!(
                "{application} compiles to {}, and {} was installed",
                found.as_str(),
                set.as_str()
            );
            return Err(Error::Installed(why));
        }
        Ok(Some(set))
    }
}
