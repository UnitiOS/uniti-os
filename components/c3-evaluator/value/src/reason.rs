//! Why a result cannot be computed.

use std::fmt;

/// The kinds of reason, a closed list (CALC-28): those of the standard, in
/// the order of its table (`form/06` §2.9) — the topmost is reported when
/// members with no order fail for several reasons (CALC-52) —, then the two
/// of the system's extensions (D-102), in this order (F-19).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Reason {
    EmptyValue,
    DivisionByZero,
    NotSingle,
    EmptyCollection,
    UnitMismatch,
    NeedsRounding,
    DirectionViolated,
    Cycle,
    ReversedTime,
    UndefinedOrder,
    Redacted,
    DeclaredByRule,
    LimitOfSteps,
    /// A value the operation does not take. For the core operations a
    /// departure from the standard, whose list does not hold it (F-19).
    OutsideDomain,
}

impl Reason {
    /// As the standard writes it, in an example and in an answer.
    pub fn written(self) -> &'static str {
        match self {
            Reason::EmptyValue => "empty value",
            Reason::DivisionByZero => "division by zero",
            Reason::NotSingle => "not single",
            Reason::EmptyCollection => "empty collection",
            Reason::UnitMismatch => "unit mismatch",
            Reason::NeedsRounding => "needs rounding",
            Reason::DirectionViolated => "direction violated",
            Reason::Cycle => "cycle",
            Reason::ReversedTime => "reversed time",
            Reason::UndefinedOrder => "undefined order",
            Reason::Redacted => "redacted",
            Reason::DeclaredByRule => "declared by rule",
            Reason::LimitOfSteps => "limit of steps reached",
            Reason::OutsideDomain => "outside the domain of the function",
        }
    }
}

/// No value came out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// A result of the formula: not computable, the same on every machine.
    NotComputable { reason: Reason, detail: String },
    /// Not a result: a number too large for the machine. A free question is
    /// not answered; for a frozen rule it is a fault of the system, never a
    /// rejection by the rule (D-102).
    TooLarge,
}

impl Failure {
    pub(crate) fn new(reason: Reason, detail: impl Into<String>) -> Failure {
        Failure::NotComputable {
            reason,
            detail: detail.into(),
        }
    }

    /// The kind of reason, if this is a result.
    pub fn reason(&self) -> Option<Reason> {
        match self {
            Failure::NotComputable { reason, .. } => Some(*reason),
            Failure::TooLarge => None,
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::NotComputable { reason, detail } => {
                write!(f, "{}: {detail}", reason.written())
            }
            Failure::TooLarge => f.write_str("a number too large to compute with"),
        }
    }
}
