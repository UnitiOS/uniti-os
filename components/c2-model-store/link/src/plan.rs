//! **The computing plans** of a module set — what the evaluator computes
//! (door 14): the formula of every rule as a tree whose names are resolved,
//! the contributions of every open property, and the constraints.
//!
//! A plan holds addresses, never names to be looked up; a local name is the
//! count of names written after it. It says what is computed, never how:
//! values are as the module writes them.

use std::collections::{BTreeMap, BTreeSet};

use model_store_ir::{BinaryOp, Direction, Powers, TypeKind, Value};

use crate::set::Address;

/// The plans of one module set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plans {
    /// Every concept, with its parent.
    pub concepts: BTreeMap<Address, Option<Address>>,
    /// Every recorded property.
    pub properties: BTreeMap<Address, Type>,
    /// Computed properties, helpers, constraints, contributions, and the
    /// conditions of read rules and of change rules.
    pub rules: BTreeMap<Address, Rule>,
    /// The contributions to each open computed property.
    pub contributions: BTreeMap<Address, Vec<Address>>,
    /// The recorded properties each change rule guards (F-56).
    pub changes: BTreeMap<Address, BTreeSet<Address>>,
    /// The order of the choices of each list whose order means something.
    pub ordered: BTreeMap<Address, Vec<Address>>,
}

impl Plans {
    /// Whether the concept `a` is `b`, or one below it.
    pub fn is_a(&self, a: &str, b: &str) -> bool {
        let mut at = Some(a);
        for _ in 0..=self.concepts.len() {
            match at {
                Some(a) if a == b => return true,
                Some(a) => at = self.concepts.get(a).and_then(|p| p.as_deref()),
                None => return false,
            }
        }
        false
    }

    /// Every recorded property a rule may read, through every rule it uses.
    /// The type of an entity, which any rule may read, is not among them.
    pub fn may_read<'a>(&'a self, rule: &'a Rule) -> BTreeSet<&'a str> {
        let mut seen = self.through(vec![rule]);
        seen.retain(|a| self.properties.contains_key(*a));
        seen
    }

    /// Everything the value of the rule at an address may be made of: the
    /// recorded properties, the computed ones, and the helpers used by it and
    /// by what is contributed to it.
    pub fn made_of(&self, address: &str) -> BTreeSet<&str> {
        let adds = self.contributions.get(address).into_iter().flatten();
        let own = self.rules.get(address);
        self.through(
            own.into_iter()
                .chain(adds.filter_map(|c| self.rules.get(c)))
                .collect(),
        )
    }

    /// What these rules name, and what is named on the way.
    fn through<'a>(&'a self, mut todo: Vec<&'a Rule>) -> BTreeSet<&'a str> {
        let mut seen = BTreeSet::new();
        while let Some(rule) = todo.pop() {
            for address in &rule.reads {
                if !seen.insert(address.as_str()) {
                    continue;
                }
                todo.extend(self.rules.get(address));
                let adds = self.contributions.get(address).into_iter().flatten();
                todo.extend(adds.filter_map(|c| self.rules.get(c)));
            }
        }
        seen
    }
}

/// What a card says of a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Type {
    pub kind: TypeKind,
    /// The concept or the list, of a reference or a choice.
    pub to: Option<Address>,
    /// None where the card names none; a helper may leave out what is said
    /// of its numbers with the direction.
    pub quantity: Option<Powers>,
    pub direction: Option<Direction>,
    pub many: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleKind {
    /// `open`: it gathers contributions.
    Computed {
        open: bool,
    },
    Helper,
    Constraint {
        /// It reads the action: `before_action` or `this_action` (CALC-57).
        reads_action: bool,
        /// It reads the recorded time of the action, so that its result may
        /// change by time alone (F-22).
        reads_recorded: bool,
    },
    Contribution,
    /// The condition of a read rule.
    Condition,
    /// The condition of a change rule.
    Change,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub kind: RuleKind,
    /// The module it is of, with its version: `owner/module@v1`.
    pub module: String,
    /// None for a helper without a concept.
    pub concept: Option<Address>,
    pub parameters: usize,
    /// None where the card says nothing of the result: a constraint.
    pub result: Option<Type>,
    pub formula: Node,
    /// The properties, computed properties, and helpers its formula names.
    pub reads: BTreeSet<Address>,
    /// The message of a constraint, or of a change rule, by language.
    pub message: BTreeMap<String, String>,
}

/// What a name after a dot means where it is read on an entity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read {
    /// A recorded property.
    Property(Address),
    /// A computed property or a helper of a concept.
    Rule(Address),
    /// No content: a part of a record, a range, or the action only.
    Part,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combine {
    Sum,
    Min,
    Max,
    AllMatch,
    AnyMatch,
}

/// The operations that take values only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Single,
    Count,
    Exists,
    UnitOf,
    Power,
    /// The second is `of`.
    FloorMultiple,
    Range,
    Overlap,
    Append,
    /// The second is `step`.
    Split,
    NotComputable,
}

/// A node of a computing plan. `*_body` nodes see one more local name, or as
/// many as their comment says.
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    /// As written; a choice by its address; an entity of an example by its
    /// local name.
    Value(Value),
    /// A local name: 0 is the last written.
    Local(usize),
    Choice(Address),
    /// A kind of action, named to be told from another.
    Kind(Address),
    This,
    T,
    ThisAction,
    Contributions,
    Reader,
    QuestionTime,
    Get {
        from: Box<Node>,
        name: String,
        read: Read,
        args: Option<Vec<Node>>,
    },
    /// A helper without a concept.
    Helper {
        rule: Address,
        args: Vec<Node>,
    },
    Negate(Box<Node>),
    Not(Box<Node>),
    Binary {
        op: BinaryOp,
        a: Box<Node>,
        b: Box<Node>,
    },
    If {
        condition: Box<Node>,
        then: Box<Node>,
        otherwise: Box<Node>,
    },
    With {
        record: Box<Node>,
        name: String,
        value: Box<Node>,
    },
    Let {
        value: Box<Node>,
        body: Box<Node>,
    },
    Record(Vec<(String, Node)>),
    List(Vec<Node>),
    /// Every entity of a concept, or those its condition chooses.
    All {
        concept: Address,
        condition: Option<Box<Node>>,
    },
    /// `merged`: the collections given, joined.
    Each {
        of: Box<Node>,
        body: Box<Node>,
        merged: bool,
    },
    Group {
        of: Box<Node>,
        by: Box<Node>,
    },
    Combine {
        how: Combine,
        of: Box<Node>,
        body: Option<Box<Node>>,
    },
    /// The smaller, or the larger, of two.
    OfTwo {
        larger: bool,
        a: Box<Node>,
        b: Box<Node>,
    },
    /// `step` sees two: the state, and the member.
    Fold {
        of: Box<Node>,
        order_by: Option<Box<Node>>,
        initial: Box<Node>,
        step: Box<Node>,
    },
    At {
        time: Box<Node>,
        body: Box<Node>,
    },
    BeforeAction(Box<Node>),
    History {
        from: Box<Node>,
        property: Address,
        range: Box<Node>,
    },
    Convert {
        value: Box<Node>,
        to: Powers,
    },
    Difference {
        a: Box<Node>,
        b: Box<Node>,
        unit: Powers,
    },
    Span {
        range: Box<Node>,
        unit: Powers,
    },
    Operation {
        op: Operation,
        args: Vec<Node>,
    },
    /// An operation of the system whose computing is built in a later stage,
    /// by its name; or what a checked set never holds.
    NotBuilt(String),
}

/// An example, its names resolved: entities stay local names.
#[derive(Clone, Debug, PartialEq)]
pub struct Example {
    pub kind: model_store_ir::ExampleKind,
    /// The default zone, an offset; UTC where the example names none.
    pub zone: String,
    /// What it starts from, those of another example before its own.
    pub facts: Vec<ExampleFact>,
    pub action: Option<ExampleAction>,
    pub questions: Vec<Question>,
    /// Of an example `sees`, whose questions are all here.
    pub sees: Option<Sees>,
}

/// What a reader sees, and why not the rest (D-181).
#[derive(Clone, Debug, PartialEq)]
pub struct Sees {
    pub reader: String,
    pub read_at: String,
    /// For an agent: the person it acts for, or a workflow is named.
    pub of_an_agent: bool,
    pub questions: Vec<Seen>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub entity: String,
    /// None: whether the entity is there.
    pub property: Option<Address>,
    pub t: String,
    pub r: String,
    /// None where it is visible.
    pub closed: Option<Closed>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Closed {
    Why(model_store_ir::ClosedWhy),
    /// The rule that closes it, by its address.
    By(Address),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExampleFact {
    pub label: String,
    pub entity: String,
    pub property: Address,
    /// A choice, or the concept of a type, by its address.
    pub value: Option<Value>,
    pub valid: String,
    pub recorded: String,
    /// None for a statement.
    pub kind: Option<model_store_ir::FactKind>,
    /// The label of the fact it touches.
    pub target: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExampleAction {
    pub recorded: String,
    pub actor: Option<String>,
    pub approver: Option<String>,
    pub kind: Option<Address>,
    pub facts: Vec<ExampleFact>,
    /// The constraint, or the rule of the standard, that rejects it; and
    /// for which entity and when, where the example says so.
    pub rejected_by: Option<(String, Option<String>, Option<String>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub entity: String,
    pub property: Address,
    pub args: Vec<Node>,
    pub t: String,
    pub r: String,
    pub result: Expected,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expected {
    Value(Node),
    Empty,
    NotComputable(String),
}
