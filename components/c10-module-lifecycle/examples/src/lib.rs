//! **C10 — Module lifecycle: the runner of examples** — doors 3 and 4
//! (D-88, D-108, D-364, D-365).
//!
//! Specification (v1.0.6): `specification/spec/3-components/c10-module-lifecycle.md`,
//! "Its doors", doors 3 and 4; the approved findings F-67 to F-70
//! (`docs/findings.md`).
//!
//! | Part | Holds |
//! |---|---|
//! | `made` | The kernel of one example, with its clock and the set it uses, which never leave it |
//! | `run` | Every example of a module, by the route of its kind, and what came of it |
//! | `names` | The identifier of each entity of an example, and a value as a fact holds it |
//!
//! **Not yet:** an example of the version before, run against the new one
//! (F-70); the kinds of later stages.

mod made;
mod names;
mod run;

pub use made::{Error, Made};
pub use names::Names;
pub use run::{Differs, Outcome, run};

#[cfg(test)]
mod fits;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod who;
