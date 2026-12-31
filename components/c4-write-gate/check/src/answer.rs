//! What a writer is told (D-98, D-224, D-346): one of six answers, every
//! reason with a stable identifier and whether trying again may help.

use std::collections::BTreeMap;

use kernel::{Id, Time};

/// Whether it may be tried again (D-224), the heaviest last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Again {
    AsIs,
    AfterWait,
    AfterChange,
    PersonNeeded,
}

impl Again {
    pub fn word(self) -> &'static str {
        match self {
            Again::AsIs => "as_is",
            Again::AfterWait => "after_wait",
            Again::AfterChange => "after_change",
            Again::PersonNeeded => "person_needed",
        }
    }
}

/// A check of the system's own, by its code in the one catalogue (§4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Code {
    // Stage 3, fences.
    UnknownActionKind,
    ActionNotFittingKind,
    FileNotUploaded,
    NoRightAddFacts,
    NoRightRepair,
    NotConfirmed,
    BeforeItsConcept,
    ProposalOnly,
    ApprovalThroughAgentDoor,
    TaskLife,
    NotThere,
    Closed,
    // Stage 4.
    ReferenceBroken,
    TypeStillUsed,
    // Stage 6.
    ApprovalMissing,
    // Special actions.
    RedactionNotPresent,
}

impl Code {
    const ALL: [Code; 16] = [
        Code::UnknownActionKind,
        Code::ActionNotFittingKind,
        Code::FileNotUploaded,
        Code::NoRightAddFacts,
        Code::NoRightRepair,
        Code::NotConfirmed,
        Code::BeforeItsConcept,
        Code::ProposalOnly,
        Code::ApprovalThroughAgentDoor,
        Code::TaskLife,
        Code::NotThere,
        Code::Closed,
        Code::ReferenceBroken,
        Code::TypeStillUsed,
        Code::ApprovalMissing,
        Code::RedactionNotPresent,
    ];

    pub(crate) fn of(word: &str) -> Option<Code> {
        Code::ALL.into_iter().find(|c| c.word() == word)
    }

    pub fn word(self) -> &'static str {
        match self {
            Code::UnknownActionKind => "unknown_action_kind",
            Code::ActionNotFittingKind => "action_not_fitting_kind",
            Code::FileNotUploaded => "file_not_uploaded",
            Code::NoRightAddFacts => "no_right_add_facts",
            Code::NoRightRepair => "no_right_repair",
            Code::NotConfirmed => "not_confirmed",
            Code::BeforeItsConcept => "before_its_concept",
            Code::ProposalOnly => "proposal_only",
            Code::ApprovalThroughAgentDoor => "approval_through_agent_door",
            Code::TaskLife => "task_life",
            Code::NotThere => "not_there",
            Code::Closed => "closed",
            Code::ReferenceBroken => "reference_broken",
            Code::TypeStillUsed => "type_still_used",
            Code::ApprovalMissing => "approval_missing",
            Code::RedactionNotPresent => "redaction_not_present",
        }
    }

    pub fn again(self) -> Again {
        match self {
            Code::NoRightAddFacts
            | Code::NoRightRepair
            | Code::NotConfirmed
            | Code::ApprovalThroughAgentDoor
            | Code::TaskLife
            | Code::Closed
            | Code::ApprovalMissing
            | Code::RedactionNotPresent => Again::PersonNeeded,
            _ => Again::AfterChange,
        }
    }
}

/// What refuses: one of three sources (D-98, point 2).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// Its address, and its module with the exact version (CALC-41).
    Constraint {
        address: String,
        module: String,
    },
    /// A rule of the standard, by its identifier.
    Rule(String),
    Code(Code),
}

/// One reason of a rejection.
#[derive(Clone, Debug, PartialEq)]
pub struct Reason {
    pub by: Source,
    /// The stage of checking that gave it: 2 – 6 (D-93).
    pub stage: u8,
    pub entity: Option<Id>,
    /// The valid time at which it fails.
    pub at: Option<Time>,
    /// The part of the action at fault: a property, or a part of the call.
    pub part: Option<String>,
    /// In human words, by language; never a value.
    pub message: BTreeMap<String, String>,
    /// Of a constraint that could not be computed.
    pub not_computable: Option<NotComputable>,
}

/// A time the evaluator tells.
pub(crate) fn time(t: &evaluator::Time) -> Checked<Time> {
    Time::parse(&t.to_string()).ok_or_else(|| fault(format!("{t}: not a valid time")))
}

/// Why a constraint gave no answer, and where that arose (CALC-28).
#[derive(Clone, Debug, PartialEq)]
pub struct NotComputable {
    pub reason: String,
    /// May hold values: what a reader sees of it, the read gate says.
    pub detail: String,
    pub at: Option<Place>,
}

/// Where that arose: the rule being worked out, for whom, and at which time.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub rule: String,
    pub entity: Option<Id>,
    /// In words: it may lie between two seconds, which no fact does (F-37).
    pub t: String,
}

impl Reason {
    /// A rule of a module that is not met, as the evaluator tells it.
    pub(crate) fn unmet(n: evaluator::door_3::NotMet, stage: u8) -> Checked<Reason> {
        let place = |p: evaluator::Place| Place {
            t: p.t.to_string(),
            rule: p.rule,
            entity: p.entity,
        };
        let not_computable = n.reason.map(|(r, detail, at)| NotComputable {
            reason: r.written().to_owned(),
            detail,
            at: at.map(place),
        });
        Ok(Reason {
            at: Some(time(&n.at)?),
            by: Source::Constraint {
                address: n.constraint,
                module: n.module,
            },
            stage,
            entity: Some(n.entity),
            part: None,
            message: n.message,
            not_computable,
        })
    }

    pub(crate) fn new(by: Source, stage: u8, why: impl Into<String>) -> Reason {
        Reason {
            by,
            stage,
            entity: None,
            at: None,
            part: None,
            message: BTreeMap::from([("en".to_owned(), why.into())]),
            not_computable: None,
        }
    }

    pub(crate) fn at(mut self, entity: &Id, at: &Time) -> Reason {
        self.entity = Some(entity.clone());
        self.at = Some(at.clone());
        self
    }

    pub(crate) fn part(mut self, part: &str) -> Reason {
        self.part = Some(part.to_owned());
        self
    }

    pub fn again(&self) -> Again {
        match &self.by {
            Source::Code(c) => c.again(),
            _ => Again::AfterChange,
        }
    }
}

/// An action rejected, with every reason of the stage it reached; kept
/// (CALC-42), but for its warnings.
#[derive(Clone, Debug, PartialEq)]
pub struct Rejection {
    /// Told again, as it was the first time, for a request key sent again:
    /// nothing was tried anew (D-97, rule b).
    pub first: bool,
    /// The order number of the state it was checked against (D-97).
    pub checked_at: u64,
    /// The entities it would have made, by their names in the call, in the
    /// order given: a reason that names one is about what the writer sent.
    pub new: Vec<(String, Id)>,
    pub reasons: Vec<Reason>,
    pub warnings: Vec<Warning>,
}

impl Rejection {
    /// The heaviest of its reasons.
    pub fn again(&self) -> Again {
        let of = self.reasons.iter().map(Reason::again);
        of.max().unwrap_or(Again::AfterChange)
    }
}

/// What is told beside an outcome, and never recorded (D-76, D-99).
#[derive(Clone, Debug, PartialEq)]
pub enum Warning {
    /// A correction was retracted: no value is left there, neither its own
    /// nor the one it corrected (D-76).
    CorrectionRetracted { entity: Id, property: String },
    /// A required property without a value before the action too.
    OldGap {
        entity: Id,
        property: String,
        at: Time,
    },
    /// A constraint not met before the action either.
    OldViolation {
        constraint: String,
        entity: Id,
        at: Time,
    },
}

impl Warning {
    pub fn word(&self) -> &'static str {
        match self {
            Warning::CorrectionRetracted { .. } => "correction_retracted",
            Warning::OldGap { .. } => "old_gap",
            Warning::OldViolation { .. } => "old_violation",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Recorded {
    pub action: Id,
    pub position: u64,
    pub recorded: String,
    /// The entities created, by their name in the call, in its order.
    pub new: Vec<(String, Id)>,
    pub warnings: Vec<Warning>,
    /// Of an approval: what became of the action it approves (D-94), which
    /// is an action of its own.
    pub carried_out: Option<Box<Answer>>,
}

/// What failed: for the operator, and the runner of examples; **never told to
/// the writer**, for whom it is one and the same fault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cause {
    pub why: String,
    /// Met in computing over values that are not as the form of their card
    /// says: of a starting fact of an example, which nothing checked (F-67).
    /// A limit of computing is not of this sort, nor a fault of the kernel.
    pub in_the_values: bool,
}

impl From<String> for Cause {
    fn from(why: String) -> Cause {
        Cause {
            why,
            in_the_values: false,
        }
    }
}

impl From<&str> for Cause {
    fn from(why: &str) -> Cause {
        why.to_owned().into()
    }
}

/// A fault of the system; nothing the writer did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// `system_error`: not recorded; the same key may be sent again (D-102).
    System(Cause),
    /// `writing_closed`: not recorded (D-240).
    WritingClosed,
    /// `recording_unknown`: **it is not known whether this was recorded**;
    /// sent again with the same key once writing is open, it is recorded
    /// once (F-32).
    RecordingUnknown,
}

impl Fault {
    pub fn word(&self) -> &'static str {
        match self {
            Fault::System(_) => "system_error",
            Fault::WritingClosed => "writing_closed",
            Fault::RecordingUnknown => "recording_unknown",
        }
    }

    pub fn again(&self) -> Again {
        match self {
            Fault::System(_) => Again::AsIs,
            Fault::WritingClosed => Again::PersonNeeded,
            Fault::RecordingUnknown => Again::AfterWait,
        }
    }
}

/// A proposal made before, and whether it waits still: nobody approved it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    pub proposal: Id,
    pub waits: bool,
}

/// The outcome of one action sent.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Recorded(Recorded),
    Rejected(Rejection),
    /// The first result for this request key (D-97), where it was recorded;
    /// a rejection says so itself.
    First {
        action: Id,
        position: u64,
        recorded: String,
        /// What an agent proposed with it, for the one it sent it for alone,
        /// so that a lost answer costs them nothing; `None` where it proposed
        /// nothing, or that cannot be read now.
        made: Option<Made>,
    },
    /// An action before it was rejected, and the writer chose to stop.
    NotTried,
    /// Not an attempt at all (D-92): what is wrong with the request.
    Door(String),
    /// Not one either: an example names a kind whose facts are given as
    /// written (D-96), whose fence is not built yet; such an example is not
    /// run (F-69, point 3).
    AsWritten,
    /// Not one either: an example's facts could be of its kind in more ways
    /// than are tried, so whether they fit it is not known; such an example
    /// is not run.
    TooManyWays,
    /// Not one either: this actor sent other content under this request key
    /// before (D-97, rule c), or used it for another person (F-72). What
    /// became of that is not touched, nor told.
    KeyReused,
    Fault(Fault),
}

impl Answer {
    /// The code of what is neither an outcome of checking nor a reason of
    /// its own, in the one catalogue (§4).
    pub fn word(&self) -> Option<&'static str> {
        match self {
            Answer::Recorded(_) | Answer::Rejected(_) | Answer::First { .. } => None,
            Answer::NotTried => Some("not_tried"),
            Answer::Door(_) | Answer::AsWritten | Answer::TooManyWays => Some("not_readable"),
            Answer::KeyReused => Some("key_reused"),
            Answer::Fault(f) => Some(f.word()),
        }
    }

    /// Whether it may be tried again; `None` for what is recorded.
    pub fn again(&self) -> Option<Again> {
        Some(match self {
            Answer::Recorded(_) | Answer::First { .. } => return None,
            Answer::Rejected(r) => r.again(),
            Answer::NotTried => Again::AsIs,
            Answer::Door(_) | Answer::AsWritten | Answer::TooManyWays | Answer::KeyReused => {
                Again::AfterChange
            }
            Answer::Fault(f) => f.again(),
        })
    }
}

/// Why checking ended without passing.
#[derive(Debug)]
pub(crate) enum Stop {
    Rejected(Vec<Reason>),
    Door(String),
    AsWritten,
    TooManyWays,
    Fault(Fault),
}

pub(crate) type Checked<T> = Result<T, Stop>;

pub(crate) fn fault(e: impl std::fmt::Display) -> Stop {
    Stop::Fault(Fault::System(e.to_string().into()))
}

impl From<kernel::Error> for Stop {
    fn from(e: kernel::Error) -> Stop {
        fault(e)
    }
}

impl From<model_store::Error> for Stop {
    fn from(e: model_store::Error) -> Stop {
        fault(e)
    }
}

impl From<evaluator::Error> for Stop {
    fn from(e: evaluator::Error) -> Stop {
        use evaluator::{Error, Fault as Computing};
        let in_the_values = matches!(e, Error::Computing(Computing::Wrong(_)));
        let why = e.to_string();
        Stop::Fault(Fault::System(Cause { why, in_the_values }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Told apart inside alone: to a writer, a fault in the values and a
    /// limit of the system are the same, in word and in whether to try again.
    #[test]
    fn a_fault_in_the_values_is_told_to_a_writer_as_any_other() {
        use evaluator::{Error, Fault as Computing};
        let told = |e: Computing| match Stop::from(Error::Computing(e)) {
            Stop::Fault(Fault::System(cause)) => cause,
            other => panic!("{other:?}"),
        };
        let values = told(Computing::Wrong("add takes a number".into()));
        assert!(values.in_the_values && values.why == "add takes a number");
        let system = [
            told(Computing::TooLarge),
            told(Computing::TooDeep),
            told(Computing::NotBuilt("history".into())),
        ];
        assert!(system.iter().all(|c| !c.in_the_values));
        for cause in system.into_iter().chain([values]) {
            let answer = Answer::Fault(Fault::System(cause));
            assert_eq!(answer.word(), Some("system_error"));
            assert_eq!(answer.again(), Some(Again::AsIs));
        }
    }
}
