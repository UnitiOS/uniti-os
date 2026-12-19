//! The door crate of **C3 — Evaluator** — the only part of the component that
//! other components may use (D-323).
//!
//! The one place where meaning is computed from facts.
//!
//! Specification: `specification/spec/3-components/c3-evaluator.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).
//!
//! Every answer is computed with the module set its question names
//! (D-65), from the facts the kernel holds; nothing is kept between two
//! questions yet (kept values: stage 2).

pub use evaluator_formula::{Fault, Members, Place, Value};
pub use evaluator_value::{Number, Range, Reason, Time};

/// Why a question had no answer at all: never a result, and never taken for
/// one (D-102).
#[derive(Debug)]
pub enum Error {
    /// The set is not compiled here.
    Set(model_store::Error),
    Computing(Fault),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Set(e) => write!(f, "{e}"),
            Error::Computing(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<model_store::Error> for Error {
    fn from(e: model_store::Error) -> Error {
        Error::Set(e)
    }
}

impl From<Fault> for Error {
    fn from(e: Fault) -> Error {
        Error::Computing(e)
    }
}

/// **The program's alone**, when it starts (B-4).
pub mod start {
    /// Runs `f` — all the program serves — on a thread with the stack that
    /// the deepest answer takes (F-39). Asked from another thread, the
    /// evaluator answers as far as a small stack goes, and past it with an
    /// error.
    pub fn with_room<T: Send>(f: impl FnOnce() -> T + Send) -> std::io::Result<T> {
        evaluator_formula::with_room(f)
    }
}

/// **Door 3 — check constraints, plus this action**: an action not yet
/// recorded, as if it followed the last one → every constraint it does not
/// meet (`form/06` §2.12; D-104, D-109). Called by the write gate (C4)
/// alone. *Not yet:* the read set (D-97) — in slice 1 of stage 1 nothing
/// enters between a check and its recording.
pub mod door_3 {
    pub use evaluator_formula::{Checked, NotMet};

    use kernel::{Action, Kernel};
    use model_store::ModelStore;
    use model_store::door_1::SetFingerprint;
    use model_store::door_14::plans;

    use crate::Error;

    /// The facts the action touches are recorded already (FACT-9).
    pub fn check(
        kernel: &Kernel,
        graph: &ModelStore,
        set: &SetFingerprint,
        action: &Action,
    ) -> Result<Checked, Error> {
        Ok(evaluator_formula::check(
            kernel,
            &*plans(graph, set)?,
            action,
        )?)
    }
}

/// **Door 4 — compute a frozen rule**: rules of the module set only, always
/// from the latest facts asked for, never cut (D-102, D-107).
pub mod door_4 {
    pub use evaluator_formula::{Answer, Ask};

    use kernel::Kernel;
    use model_store::ModelStore;
    use model_store::door_1::SetFingerprint;
    use model_store::door_14::plans;

    use crate::Error;

    /// One answer per question, in the same order.
    pub fn compute(
        kernel: &Kernel,
        graph: &ModelStore,
        set: &SetFingerprint,
        asks: &[Ask<'_>],
    ) -> Result<Vec<Answer>, Error> {
        Ok(evaluator_formula::compute(
            kernel,
            &*plans(graph, set)?,
            asks,
        )?)
    }
}

/// **Door 6 — run examples**, as far as slice 1 of stage 1: the questions of
/// an example, on the kernel prepared for it, each held against the result
/// it expects by the standard's rules of equality (D-105, D-108, D-365).
pub mod door_6 {
    pub use evaluator_formula::{Answer, Asked};

    use std::collections::BTreeMap;

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use model_store::door_1::SetFingerprint;
    use model_store::door_14::plans;
    use model_store::door_16::Question;

    use crate::Error;

    /// `names`: the identifier of each entity by its local name.
    pub fn questions(
        kernel: &Kernel,
        graph: &ModelStore,
        set: &SetFingerprint,
        questions: &[Question],
        names: &BTreeMap<String, Id>,
    ) -> Result<Vec<Asked>, Error> {
        Ok(evaluator_formula::questions(
            kernel,
            &*plans(graph, set)?,
            questions,
            names,
        )?)
    }
}
