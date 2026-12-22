//! **Founding an organisation** (door 13; D-41, D-345, D-364): its kernel
//! made, the organisation born, its founder given a login and the first
//! invitation, which the operator hands over.
//!
//! *Not yet:* an organisation of its own, in a main kernel, with the keys
//! made at founding; only a trial (B-13).

use std::path::Path;

use kernel::{Id, Kernel, door_9};
use model_store::ModelStore;
use module_lifecycle::Sets;
use module_lifecycle::door_2::{self, NotBorn};
use reactions_and_clock::Clock;

use crate::{KERNEL, People};

/// What the operator gives.
#[derive(Clone, Debug)]
pub struct Founding {
    pub name: String,
    /// An offset, `+07:00` (D-54).
    pub time_zone: String,
    pub founder_name: String,
    pub founder_email: Option<String>,
    /// The address of the installation's own shell.
    pub shell: String,
}

pub struct Founded {
    pub kernel: Kernel,
    pub founder: Id,
    /// When it was born.
    pub at: i64,
    /// Of the founder's link, shown once to the operator, and kept nowhere.
    pub invitation: String,
}

#[derive(Debug)]
pub enum NotFounded {
    Kernel(kernel::Error),
    NotBorn(NotBorn),
    Logins(String),
}

impl std::fmt::Display for NotFounded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotFounded::Kernel(e) => write!(f, "the kernel: {e}"),
            NotFounded::NotBorn(e) => write!(f, "{e}"),
            NotFounded::Logins(e) => write!(f, "the logins: {e}"),
        }
    }
}

impl std::error::Error for NotFounded {}

/// A trial organisation, in a test kernel made in `at`.
pub fn trial(
    people: &mut People,
    at: &Path,
    (graph, sets, clock): (&ModelStore, &Sets<'_>, &Clock),
    founding: &Founding,
    application: &str,
) -> Result<Founded, NotFounded> {
    let made = door_9::birth(at, door_9::Kind::Test, &founding.time_zone);
    let mut kernel = made.map_err(NotFounded::Kernel)?;
    let of = door_2::Founding {
        name: founding.name.clone(),
        time_zone: founding.time_zone.clone(),
        founder_name: founding.founder_name.clone(),
        founder_email: founding.founder_email.clone(),
        shell: founding.shell.clone(),
    };
    let born = door_2::trial(&mut kernel, graph, sets, clock, &of, application);
    let born = born.map_err(NotFounded::NotBorn)?;
    let logins = &mut people.logins;
    let wrong = |e: identity_logins::Error| NotFounded::Logins(e.to_string());
    let login = logins.login(KERNEL, born.founder.as_str()).map_err(wrong)?;
    // Its 72 hours begin when it is recorded.
    let since = shared::written::instant_seconds(&born.recorded.recorded);
    let since = since.ok_or_else(|| NotFounded::Logins("no time of birth".into()))?;
    let made = logins.invite(&login, born.invitation.as_str(), since);
    Ok(Founded {
        invitation: made.map_err(wrong)?,
        kernel,
        founder: born.founder,
        at: since,
    })
}
