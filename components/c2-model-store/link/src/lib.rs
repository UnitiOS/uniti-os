//! C2 — Model store: **the linker** — stage 4 of the one compiler
//! ([C2 — for building](../../../../specification/implementation/components/c2-model-store.md#the-compiler-inside),
//! D-63, D-64, D-370).
//!
//! A **module set** — the versions installed and everything they use — is
//! linked from the intermediate representation of its versions: names
//! resolved across modules (appendix A §2.5; NOTATION-9; CALC-17), the
//! parents of concepts (CONCEPT-9 – CONCEPT-12), what applies to what
//! (CONCEPT-7, CONCEPT-8), choice lists made effective (VALUE-13),
//! contributions gathered per open property (`form/06` §2.11), bridges
//! checked (RELATION-12), one version per module (CHANGE-16), and **the set
//! fingerprint** (D-369). Every hole is reported as a finding; linking never
//! stops at the first.
//!
//! Names inside formulas are resolved with the typed plans of the
//! evaluator's rules, from stage 2.

mod set;

pub use set::*;
