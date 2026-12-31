//! C3 — Evaluator: **formulas over facts**, and the constraints checked over
//! them ([C3](../../../../specification/spec/3-components/c3-evaluator.md);
//! `form/06`).

mod ask;
mod card;
mod change;
mod check;
mod compute;
mod facts;
mod operations;
mod outcome;
mod value;
mod who;
mod written;

pub use ask::{
    Answer, Ask, Asked, Asking, compute, compute_and_read, concepts, entities, questions,
};
pub use change::{Touched, may_change};
pub use check::{Checked, NotMet, check};
pub use compute::with_room;
pub use facts::Read;
pub use outcome::{Differs, Meant, Refusal, misfit, recorded, rejected};
pub use value::{Fault, Members, Place, Value};
pub use who::may_not;

#[cfg(test)]
mod tests;
