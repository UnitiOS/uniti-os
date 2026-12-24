//! **C4 — Write gate: one action, checked and recorded.** What a writer
//! sends becomes an action with facts, is checked stage by stage, and is
//! recorded or refused with every reason.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c4-write-gate.md`,
//! "Checking one action" (D-93), "Rejections, answers, and doors" (D-98);
//! `c2-model-store/12-module-text-format.md`, "From a call to facts" (D-159);
//! the approved findings F-13, F-18, F-22, F-26, F-27, F-28, F-32, F-38,
//! F-56, and F-58
//! (`docs/findings.md`).
//!
//! | Stage | Here | If it fails |
//! |---|---|---|
//! | 0. Admission, 1. frame | `gate`, `call`, `state` | The first result, or an error |
//! | 2. The form of facts | `form` | Stop |
//! | 3. Fences | `fences` | Stop |
//! | 4. Structure | `structure` | Gathered |
//! | 5. Constraints | The evaluator's door 3 | Gathered |
//! | 6. Proof of approval | `gate` | Gathered |
//!
//! **Every action rejected is kept** (`record`; CALC-42, F-58): the first
//! result of its request key as much as one recorded is. The same key with
//! other content is refused at the door (F-38).
//!
//! **Not yet:** agents, approvals, proposals; redaction; the correction of the
//! time zone; merging.

mod answer;
mod call;
mod fences;
mod form;
mod gate;
mod ids;
mod record;
mod sent;
mod state;
mod structure;

pub use answer::{
    Again, Answer, Code, Fault, NotComputable, Place, Reason, Recorded, Rejection, Source, Warning,
};
pub use fences::{CONFIRMED, FOUND};
pub use gate::{After, by_key, identifier, submit};
pub use sent::{By, Call, Content, Given, One, Part, Sent};
