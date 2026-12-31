//! **C4 — Write gate: one action, checked and recorded.** What a writer
//! sends becomes an action with facts, is checked stage by stage, and is
//! recorded or refused with every reason.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c4-write-gate.md`,
//! "Checking one action" (D-93), "Rejections, answers, and doors" (D-98);
//! `c2-model-store/12-module-text-format.md`, "From a call to facts" (D-159);
//! the approved findings F-13, F-18, F-22, F-26, F-27, F-28, F-32, F-38,
//! F-56, F-58, F-62, F-67, and F-69; and F-65, proposed
//! (`docs/findings.md`).
//!
//! | Stage | Here | If it fails |
//! |---|---|---|
//! | 0. Admission, 1. frame | `gate`, `call`, `state` | The first result, or an error |
//! | 2. The form of facts | `form` | Stop |
//! | 3. Fences | `fences`; of an agent, `agents` | Stop |
//! | 4. Structure | `structure` | Gathered |
//! | 5. Constraints | The evaluator's door 3 | Gathered |
//! | 6. Proof of approval | `proposal` | Gathered |
//!
//! **Every action rejected is kept** (`record`; CALC-42, F-58): the first
//! result of its request key as much as one recorded is. The same key with
//! other content is refused at the door (F-38).
//!
//! **An agent proposes, and its person approves** (`proposal`; F-11, F-61,
//! F-62).
//!
//! **The starting facts of an example** enter unchecked, in its own kernel
//! alone (`starting`; F-67); and there its action may name the kind it is of,
//! each of its facts held against it (`fitting`; F-69).
//!
//! **Not yet:** workflows, approval by another, later, or in advance;
//! redaction; the correction of the time zone; merging.

mod agents;
mod answer;
mod call;
mod fences;
mod fitting;
mod form;
mod gate;
mod ids;
mod proposal;
mod record;
mod sent;
mod starting;
mod state;
mod structure;
mod who;
mod words;

pub use answer::{
    Again, Answer, Cause, Code, Fault, Made, NotComputable, Place, Reason, Recorded, Rejection,
    Source, Warning,
};
pub use fences::{APPROVE, CONFIRMED, FOUND};
pub use gate::{After, Waiting, by_key, check_only, identifier, submit};
pub use sent::{By, Call, Content, Given, One, Part, Proposes, Sent};
pub use starting::{NotStarted, Starting, start};
pub use who::may_not;
