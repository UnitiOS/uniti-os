//! What a formula computes with: the values of the standard, records,
//! ranges, and collections (`form/06` §2.5 – §2.9), and why it stops.

use std::rc::Rc;

use evaluator_value::{Failure, Number, Range, Reason, Time};
use kernel::Id;

/// A value inside a formula. Cheap to copy.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Empty,
    Number(Number),
    Text {
        text: Rc<str>,
        lang: Option<Rc<str>>,
    },
    YesNo(bool),
    Time(Time),
    /// A choice, by its address.
    Choice(Rc<str>),
    /// A kind of action, by its address.
    Kind(Rc<str>),
    Entity(Id),
    Range(Range),
    Record(Parts),
    Collection(Members),
    /// `this_action`: its parts are read, it is no value itself.
    Action,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Members {
    pub of: Rc<Vec<Value>>,
    pub ordered: bool,
    nested: usize,
}

/// The parts of a record, by name.
#[derive(Clone, Debug, PartialEq)]
pub struct Parts {
    of: Rc<Vec<(Rc<str>, Value)>>,
    nested: usize,
}

impl std::ops::Deref for Parts {
    type Target = [(Rc<str>, Value)];

    fn deref(&self) -> &Self::Target {
        &self.of
    }
}

/// **How deep a value may be nested**: collections and records within one
/// another. To compare a value, or to let it go, takes the machine's stack
/// for each, beyond the count of formulas (F-39).
pub const NESTED: usize = 100;

/// Where a reason arose (CALC-28): the rule written so, the entity it was
/// worked out for, and the time facts were read at.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub rule: String,
    pub entity: Option<Id>,
    pub t: Time,
}

/// Why no value came out.
#[derive(Clone, Debug)]
pub enum Stop {
    /// A result: not computable, with its reason, and where, as soon as a
    /// rule is known (CALC-28).
    Reason {
        reason: Reason,
        detail: String,
        at: Option<Rc<Place>>,
    },
    /// Not a result.
    Fault(Fault),
}

/// The computing itself failed: never an answer, and never a rejection by
/// the rule (D-102).
#[derive(Clone, Debug)]
pub enum Fault {
    /// A number past the machine's limit (F-19).
    TooLarge,
    /// Rules using rules, or values within values, deeper than one answer
    /// may go.
    TooDeep,
    /// The formula, or a fact, is not of the form its card says.
    Wrong(String),
    /// An operation whose computing is built in a later stage.
    NotBuilt(String),
    Kernel(Rc<kernel::Error>),
}

impl Fault {
    /// Whether it lies in what an example writes, or in what its kernel holds
    /// of it: every rule was checked with its module. The limits of depth and
    /// of size are of the system (F-39; F-19, point 5): past them there is no
    /// result to hold against anything.
    pub(crate) fn of_the_example(&self) -> bool {
        matches!(self, Fault::Wrong(_))
    }
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fault::TooLarge => f.write_str("a number too large to compute with"),
            Fault::TooDeep => {
                f.write_str("rules, or values, within one another too deep to compute")
            }
            Fault::Wrong(why) => f.write_str(why),
            Fault::NotBuilt(what) => write!(f, "{what} is not computed yet"),
            Fault::Kernel(e) => write!(f, "{e}"),
        }
    }
}

impl Stop {
    /// Where it arose, said once: by the innermost that knows.
    pub fn at(self, place: impl FnOnce() -> Option<Place>) -> Stop {
        match self {
            Stop::Reason {
                reason,
                detail,
                at: None,
            } => Stop::Reason {
                reason,
                detail,
                at: place().map(Rc::new),
            },
            told => told,
        }
    }
}

impl From<Failure> for Stop {
    fn from(f: Failure) -> Stop {
        match f {
            Failure::NotComputable { reason, detail } => Stop::Reason {
                reason,
                detail,
                at: None,
            },
            Failure::TooLarge => Stop::Fault(Fault::TooLarge),
        }
    }
}

impl From<kernel::Error> for Stop {
    fn from(e: kernel::Error) -> Stop {
        Stop::Fault(Fault::Kernel(Rc::new(e)))
    }
}

pub type Computed<T> = Result<T, Stop>;

pub fn not<T>(reason: Reason, detail: impl Into<String>) -> Computed<T> {
    Err(Stop::Reason {
        reason,
        detail: detail.into(),
        at: None,
    })
}

pub fn wrong<T>(why: impl Into<String>) -> Computed<T> {
    Err(Stop::Fault(Fault::Wrong(why.into())))
}

impl Value {
    pub fn word(&self) -> &'static str {
        match self {
            Value::Empty => "an empty value",
            Value::Number(_) => "a number",
            Value::Text { .. } => "a text",
            Value::YesNo(_) => "yes or no",
            Value::Time(Time::Date(_)) => "a date",
            Value::Time(Time::Instant(_)) => "an instant",
            Value::Choice(_) => "a choice",
            Value::Kind(_) => "a kind of action",
            Value::Entity(_) => "an entity",
            Value::Range(_) => "a range",
            Value::Record(_) => "a record",
            Value::Collection(_) => "a collection",
            Value::Action => "the action",
        }
    }

    pub fn collection(of: Vec<Value>, ordered: bool) -> Value {
        let nested = 1 + of.iter().map(Value::nested).max().unwrap_or(0);
        Value::Collection(Members {
            of: Rc::new(of),
            ordered,
            nested,
        })
    }

    pub fn record(parts: Vec<(Rc<str>, Value)>) -> Value {
        let nested = parts.iter().map(|(_, v)| v.nested()).max().unwrap_or(0);
        Value::Record(Parts {
            of: Rc::new(parts),
            nested: 1 + nested,
        })
    }

    /// How deep it is nested: 0 for one that holds no other.
    pub fn nested(&self) -> usize {
        match self {
            Value::Collection(m) => m.nested,
            Value::Record(p) => p.nested,
            _ => 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Value::Empty)
    }

    /// An empty value used in a computation is not computable (§2.9).
    pub fn used(self, what: &str) -> Computed<Value> {
        match self {
            Value::Empty => not(
                Reason::EmptyValue,
                format!("an empty value used for {what}"),
            ),
            v => Ok(v),
        }
    }

    fn other<T>(&self, what: &str, wants: &str) -> Computed<T> {
        wrong(format!("{what} takes {wants}, not {}", self.word()))
    }

    pub fn number(self, what: &str) -> Computed<Number> {
        match self.used(what)? {
            Value::Number(n) => Ok(n),
            v => v.other(what, "a number"),
        }
    }

    pub fn yes_no(self, what: &str) -> Computed<bool> {
        match self.used(what)? {
            Value::YesNo(x) => Ok(x),
            v => v.other(what, "yes or no"),
        }
    }

    pub fn time(self, what: &str) -> Computed<Time> {
        match self.used(what)? {
            Value::Time(t) => Ok(t),
            v => v.other(what, "a date or an instant"),
        }
    }

    pub fn range(self, what: &str) -> Computed<Range> {
        match self.used(what)? {
            Value::Range(r) => Ok(r),
            v => v.other(what, "a range"),
        }
    }

    pub fn members(self, what: &str) -> Computed<Members> {
        match self.used(what)? {
            Value::Collection(m) => Ok(m),
            v => v.other(what, "a collection"),
        }
    }
}
