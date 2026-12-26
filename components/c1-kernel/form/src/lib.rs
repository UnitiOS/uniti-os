//! **C1 — Kernel: the form.** What the kernel holds, as the kernel sees it:
//! an action and its facts, the six fact kinds, the seven value types, the
//! identifiers and fingerprints — and the kernel's own guard, the rules that
//! keep the record whole and need no model.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c1-kernel/03-content.md`,
//! "Action and fact" (D-43) and "Fact kinds, values, and entities" (D-44,
//! D-369), with the approved finding F-1 (`docs/findings.md`); the
//! standard's `form/01-facts.md` and `form/03-values.md`.
//!
//! **The kernel names the model but never reads it** (D-46): a property, a
//! choice, a concept, a version used, a kind of action, a source are opaque
//! labels here — checked only for their form, stored and compared as they
//! are.

mod action;
mod guard;
mod id;
mod rejected;
mod value;

pub use action::{Action, Fact, FactKind, PROPOSED_WORDS, Proposed, Time, WORDS};
pub use guard::{Guard, Held, KernelError, Use};
pub use id::{Fingerprint, Id};
pub use rejected::{Ground, Rejected, Why};
pub use value::{Value, address};

/// The address of the basic property *type*, owned by the form (FACT-7).
pub const TYPE_PROPERTY: &str = "standard/type";
