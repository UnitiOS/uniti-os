//! C2 — Model store: **the linker** — stage 4 of the one compiler
//! ([C2 — for building](../../../../docs/guide/components/c2-model-store.md#the-compiler-inside),
//! D-63, D-64, D-370).
//!
//! A **module set** — the versions installed and everything they use — is
//! linked from the intermediate representation of its versions: names
//! resolved across modules (appendix A §2.5; NOTATION-9; CALC-17), the
//! parents of concepts (CONCEPT-9 – CONCEPT-12), what applies to what
//! (CONCEPT-7, CONCEPT-8), choice lists made effective (VALUE-13),
//! contributions gathered per open property, and refused to any other
//! (`form/06` §2.11, CALC-32), bridges checked (RELATION-12), one version per module (CHANGE-16), and **the set
//! fingerprint** (D-369). Every hole is reported as a finding; linking never
//! stops at the first.
//!
//! The system's forms of stage 1 are linked too: kinds of action and read
//! rules, their names resolved (`action_kind.1` – `action_kind.3`,
//! `action_kind.6`, `read_rule.4`), and the default of a setting
//! (`setting.1`); and the examples an example starts from (`example.1`).
//! *Slice 2:* the views of the pattern list (`views.rs`, B-6).
//!
//! **The formulas are checked before any is computed** — box (b) of
//! [modules](../../../../specification/spec/3-components/c2-model-store/05-rules-and-examples.md):
//! names, kinds of value, units, how rules use one another (`rules.rs`,
//! `operations.rs`). What the standard refuses is a finding; what it lets an
//! author do with a reason is a warning.
//!
//! **The computing plans** ([`plans`]) are the emitter for the evaluator:
//! the formulas of a linked set with their names resolved.

mod emit;
mod emit_examples;
mod examples;
mod loops;
mod operations;
pub mod plan;
mod reads;
mod rules;
mod set;
mod system;
mod units;
mod uses;
mod value;
mod views;
mod who;
mod written;

pub use emit::{Recorded, plans, recorded};
pub use emit_examples::examples;
pub use reads::{ReadRule, Readable, readable};
pub use set::*;
pub use system::{LinkedActionKind, LinkedEntity, LinkedFixed, LinkedGiven, LinkedReadRule};
pub use views::{Column, LinkedView, ViewBody, Words};
