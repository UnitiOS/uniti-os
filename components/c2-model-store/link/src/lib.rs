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
//! (`setting.1`).
//!
//! Names inside formulas are resolved with the typed plans of the
//! evaluator's rules, from stage 2.

mod set;
mod system;

pub use set::*;
pub use system::{LinkedActionKind, LinkedEntity, LinkedFixed, LinkedGiven, LinkedReadRule};
