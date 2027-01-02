//! **C10 — Module lifecycle: the draft workspace** (D-164), thin (B-38, the
//! second round; F-101).
//!
//! Specification (v1.0.6):
//! `specification/spec/3-components/c10-module-lifecycle.md`, "The draft
//! workspace".
//!
//! A draft says what a module of the organisation's own records: its things,
//! and the values of each. Who makes one, a person or an agent, changes it
//! by **steps** alone, never by sending its text; the cards of the module —
//! its concepts, its kinds of action, and its rules — are written from it
//! (`written`). It is no fact, and nothing else refers to it.
//!
//! **Thin:** one draft for each module; two patterns of step, "a thing" and
//! "a value", where the specification has one for every form of card; no base
//! chosen, always the last installed.

mod draft;
mod kept;
mod steps;
mod written;

pub use draft::{Draft, Is, Thing, Value};
pub use kept::{Drafts, Error, fingerprint};
pub use steps::{MOST_THINGS, MOST_VALUES, Step, Wrong, began, step};
pub use written::{OWNER, document};
