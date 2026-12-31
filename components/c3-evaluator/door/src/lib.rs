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
//! (D-65), from the facts the kernel holds; nothing is kept but within one
//! request ([`door_4::Asking`]; kept values: stage 2).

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

/// **Door 1 — ask**, as far as slice 1 of stage 1: what an entity is, the
/// entities of some concepts, and the value of a property, recorded or computed, at
/// two times (D-101), and what was really read for it (D-102, D-107). Called
/// by the read gate (C12) alone, which judges what of it may leave. *Not
/// yet:* a free formula, the head and the marks of an answer, and whose
/// statement a value is.
pub mod door_1 {
    pub use evaluator_formula::Read;

    use std::collections::BTreeMap;

    use kernel::{AsOf, Id, Kernel, Time};
    use model_store::ModelStore;
    use model_store::door_1::SetFingerprint;
    use model_store::door_14::plans;

    use crate::door_4::{Answer, Ask, compute};
    use crate::{Error, Fault};

    pub fn concepts(kernel: &Kernel, entity: &Id, t: &Time, r: AsOf) -> Result<Vec<String>, Fault> {
        evaluator_formula::concepts(kernel, entity, t, r)
    }

    /// The entities of one of these concepts, each with every concept it is
    /// of. One below another is named beside it; what is recorded of others
    /// costs nothing (F-97).
    pub fn entities(
        kernel: &Kernel,
        t: &Time,
        r: AsOf,
        of: &[String],
    ) -> Result<BTreeMap<Id, Vec<String>>, Fault> {
        evaluator_formula::entities(kernel, t, r, of)
    }

    /// The value of each property of one entity, in the same order.
    pub fn values(
        kernel: &Kernel,
        graph: &ModelStore,
        set: &SetFingerprint,
        entity: &Id,
        properties: &[&str],
        (t, r): (&Time, AsOf),
    ) -> Result<Vec<Answer>, Error> {
        let ask = |rule| Ask {
            rule,
            entity,
            t,
            r,
            reader: None,
            question_time: None,
        };
        let asks: Vec<Ask<'_>> = properties.iter().copied().map(ask).collect();
        compute(kernel, graph, set, &asks)
    }

    /// The value of one property of one entity, or the fault that stopped
    /// it, and every property, recorded or computed, asked for on the way to
    /// it, of whomever: more may be read than the value shows, and never
    /// less.
    pub fn value_and_read(
        kernel: &Kernel,
        graph: &ModelStore,
        set: &SetFingerprint,
        entity: &Id,
        property: &str,
        (t, r): (&Time, AsOf),
    ) -> Result<(Result<Answer, Fault>, Read), Error> {
        let ask = Ask {
            rule: property,
            entity,
            t,
            r,
            reader: None,
            question_time: None,
        };
        let plans = plans(graph, set)?;
        Ok(evaluator_formula::compute_and_read(kernel, &plans, &ask)?)
    }
}

/// **Door 3 — check constraints, plus this action**: an action not yet
/// recorded, as if it followed the last one → every constraint it does not
/// meet (`form/06` §2.12; D-104, D-109). Called by the write gate (C4)
/// alone. *Not yet:* the read set (D-97) — in slice 1 of stage 1 nothing
/// enters between a check and its recording.
pub mod door_3 {
    pub use evaluator_formula::{Checked, NotMet, Touched};

    use std::collections::{BTreeMap, BTreeSet};

    use kernel::{Action, Id, Kernel};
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

    /// **Who may change what is recorded** (F-56): every change rule that
    /// says no to the one who acts, asked before the facts of the action are
    /// made. Of `action`, its facts are never read.
    pub fn may_change(
        kernel: &Kernel,
        graph: &ModelStore,
        set: &SetFingerprint,
        action: &Action,
        touched: &BTreeMap<Id, Touched>,
    ) -> Result<Vec<NotMet>, Error> {
        Ok(evaluator_formula::may_change(
            kernel,
            &*plans(graph, set)?,
            action,
            touched,
        )?)
    }

    /// **Which kinds of action the one who acts may surely not do** (F-96),
    /// each with the rules that say no, by their addresses and their words:
    /// asked before anything is sent, of the parts of the rules that say the
    /// same whatever it is. Of `action`, only who acts, for whom, under which
    /// task, approved by whom, and when.
    pub fn may_not(
        kernel: &Kernel,
        graph: &ModelStore,
        set: &SetFingerprint,
        action: &Action,
    ) -> Result<BTreeMap<String, Vec<Refusing>>, Error> {
        let plans = plans(graph, set)?;
        let found = evaluator_formula::may_not(kernel, &plans, action)?;
        let told = |address: String| {
            let rule = plans.rules.get(&address);
            Refusing {
                of_changing: plans.changes.contains_key(&address),
                module: rule.map(|r| r.module.clone()).unwrap_or_default(),
                message: rule.map(|r| r.message.clone()).unwrap_or_default(),
                address,
            }
        };
        let of =
            |(kind, by): (String, BTreeSet<String>)| (kind, by.into_iter().map(told).collect());
        Ok(found.into_iter().map(of).collect())
    }

    /// A rule that says no.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Refusing {
        pub address: String,
        /// A change rule (F-56); else a constraint.
        pub of_changing: bool,
        /// The module it comes from, with its exact version.
        pub module: String,
        /// By language.
        pub message: BTreeMap<String, String>,
    }
}

/// **Door 4 — compute a frozen rule**: rules of the module set only, always
/// from the latest facts asked for, never cut (D-102, D-107).
pub mod door_4 {
    pub use evaluator_formula::{Answer, Ask};

    use kernel::{Action, AsOf, Id, Kernel, Time};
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
            &plans(graph, set)?,
            asks,
        )?)
    }

    /// The questions of one asker at one *R*, one after another, as those of
    /// one request (D-185): what one read or worked out is there for the
    /// next. **Let go with the request**: nothing can be recorded while it
    /// lasts, and what was worked out for one reader is never another's
    /// (D-25).
    pub struct Asking<'a>(evaluator_formula::Asking<'a>);

    /// `asker`: for the condition of a read rule, who reads, and when they
    /// ask.
    pub fn begin<'a>(
        kernel: &'a Kernel,
        graph: &ModelStore,
        set: &SetFingerprint,
        r: AsOf,
        asker: (Option<&Id>, Option<&Time>),
    ) -> Result<Asking<'a>, Error> {
        let plans = plans(graph, set)?;
        let asking = evaluator_formula::Asking::new(kernel, plans, (r, None), asker)?;
        Ok(Asking(asking))
    }

    /// The same, **as if an action were recorded after the last one**: for
    /// the read gate, which judges what is proposed as what it would be
    /// (F-11, form A, point 4; F-65). `r`: the place the action would have.
    pub fn begin_after<'a>(
        kernel: &'a Kernel,
        graph: &ModelStore,
        set: &SetFingerprint,
        (r, action): (AsOf, &'a Action),
        asker: (Option<&Id>, Option<&Time>),
    ) -> Result<Asking<'a>, Error> {
        let plans = plans(graph, set)?;
        let asking = evaluator_formula::Asking::new(kernel, plans, (r, Some(action)), asker)?;
        Ok(Asking(asking))
    }

    /// One more of them.
    pub fn ask(asking: &Asking<'_>, rule: &str, entity: &Id, t: &Time) -> Result<Answer, Error> {
        Ok(asking.0.ask(rule, entity, t)?)
    }
}

/// **Door 6 — run examples**, as far as slice 1 of stage 1: the questions of
/// an example, on the kernel prepared for it, each held against the result
/// it expects by the standard's rules of equality (D-105, D-108, D-365).
pub mod door_6 {
    pub use evaluator_formula::{Answer, Asked, Differs, Meant, Refusal};

    use std::collections::BTreeMap;

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use model_store::door_1::SetFingerprint;
    use model_store::door_14::plans;
    use model_store::door_16::{Question, RecordedFact, RejectedBy};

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

    /// Where the facts of the action at `position` are not exactly those an
    /// example `call` expects (D-365). An entity the action created has its
    /// identifier in `names` too. **It does not see** a wrong valid time, nor a
    /// wrong target that holds the same value: an example writes neither.
    pub fn recorded(
        kernel: &Kernel,
        graph: &ModelStore,
        set: &SetFingerprint,
        (position, wanted): (u64, &[RecordedFact]),
        names: &BTreeMap<String, Id>,
    ) -> Result<Differs, Error> {
        let plans = plans(graph, set)?;
        let differs = evaluator_formula::recorded(kernel, &plans, position, wanted, names)?;
        Ok(differs)
    }

    /// Why the value of a starting fact is not of the card of its property,
    /// if it is not: nothing checked it when it was recorded (F-67).
    pub fn misfit(
        graph: &ModelStore,
        set: &SetFingerprint,
        property: &str,
        value: &kernel::Value,
    ) -> Result<Option<String>, Error> {
        let plans = plans(graph, set)?;
        Ok(evaluator_formula::misfit(&plans, property, value)?)
    }

    /// Whether what the write gate rejected an action for is what the example
    /// expects, and nothing else (PROOF-32).
    pub fn rejected(
        kernel: &Kernel,
        wanted: &RejectedBy,
        refusals: &[Refusal<'_>],
        names: &BTreeMap<String, Id>,
    ) -> Result<bool, Error> {
        let rejected = evaluator_formula::rejected(kernel, wanted, refusals, names)?;
        Ok(rejected)
    }
}
