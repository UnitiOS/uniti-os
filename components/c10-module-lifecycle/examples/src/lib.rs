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
//! | `names` | The identifier of each entity of an example, and a value as a fact holds it |
//!
//! **Not yet:** the starting facts, which enter through the write gate (F-67);
//! running.

mod made;
mod names;

pub use made::{Error, Made};
pub use names::Names;

#[cfg(test)]
mod tests;
