//! **Founding an organisation** (door 13; D-41, D-345, D-364): its kernel
//! made, the organisation born, its founder given a login and the first
//! invitation, which the operator hands over.
//!
//! *Not yet:* the keys made at founding. A trial, in a test kernel (B-13), is
//! in no release: the feature `trial`.

use std::path::Path;

#[cfg(any(test, feature = "trial"))]
use kernel::door_13;
use kernel::{Id, Kernel, door_9};
use model_store::ModelStore;
use module_lifecycle::Sets;
use module_lifecycle::door_2::{self, Born, NotBorn};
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

/// Whatever is a trial's alone is refused of any other kernel: the feature
/// keeps it out of a release, and this out of a true organisation that a
/// program built for trials would open.
#[cfg(any(test, feature = "trial"))]
pub(crate) fn of_a_trial(kernel: &Kernel) -> Result<(), String> {
    match door_13::state(kernel).kind {
        door_13::Kind::Test => Ok(()),
        _ => Err("this is done in a trial alone, and its kernel is no test kernel".into()),
    }
}

#[cfg(any(test, feature = "trial"))]
impl People {
    /// The founder's link once more, in a trial stopped before it was used.
    pub fn invite_again(&mut self, kernel: &Kernel) -> Result<Option<String>, String> {
        of_a_trial(kernel)?;
        let again = self.logins.invite_again();
        again.map_err(|e| format!("the logins: {e}"))
    }
}

/// What those the kernel is born with need: the graph, the sets, the clock.
type Of<'a> = (&'a ModelStore, &'a Sets<'a>, &'a Clock);

/// The organisation itself, in a main kernel made in `at`, with the birth
/// package alone.
pub fn found(
    people: &mut People,
    at: &Path,
    (graph, sets, clock): Of<'_>,
    founding: &Founding,
) -> Result<Founded, NotFounded> {
    let born =
        |kernel: &mut Kernel, of: &door_2::Founding| door_2::found(kernel, graph, sets, clock, of);
    founded(people, (at, door_9::Kind::Main), founding, born)
}

/// A trial organisation, in a test kernel made in `at`.
#[cfg(any(test, feature = "trial"))]
pub fn trial(
    people: &mut People,
    at: &Path,
    (graph, sets, clock): Of<'_>,
    founding: &Founding,
    application: &str,
) -> Result<Founded, NotFounded> {
    let born = |kernel: &mut Kernel, of: &door_2::Founding| {
        door_2::trial(kernel, graph, sets, clock, of, application)
    };
    founded(people, (at, door_9::Kind::Test), founding, born)
}

fn founded(
    people: &mut People,
    (at, kind): (&Path, door_9::Kind),
    founding: &Founding,
    born: impl FnOnce(&mut Kernel, &door_2::Founding) -> Result<Born, NotBorn>,
) -> Result<Founded, NotFounded> {
    let made = door_9::birth(at, kind, &founding.time_zone);
    let mut kernel = made.map_err(NotFounded::Kernel)?;
    let of = door_2::Founding {
        name: founding.name.clone(),
        time_zone: founding.time_zone.clone(),
        founder_name: founding.founder_name.clone(),
        founder_email: founding.founder_email.clone(),
        shell: founding.shell.clone(),
    };
    let born = born(&mut kernel, &of).map_err(NotFounded::NotBorn)?;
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
