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
    /// The rules that cannot be computed, or count for nothing: each with the
    /// first thing it lacks, or, lacking nothing, that is built in a later
    /// stage.
    pub unbuilt: BTreeMap<Address, Unbuilt>,
    /// What is asked of who acts alone, for each kind of action.
    pub who: WhoActs,
}

/// Whom the rules held against a kind of action refuse, whatever is sent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WhoActs {
    /// Parts of rules, each once: yes or no, the same for every call of the
    /// one who acts. They hold no `this`, and no part of the action but who
    /// acts, for whom, and when.
    pub parts: Vec<Node>,
    /// A kind is refused where one of these holds: each of its members has a
    /// part that says no. More than one member where the caller names the
    /// property: one for each it may be. A kind that is not here refuses
    /// nobody by who they are alone, as far as is known.
    pub kinds: BTreeMap<Address, Vec<Vec<Vec<Sure>>>>,
}

/// A rule never says yes where this part of it says no.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sure {
    pub rule: Address,
    /// Its place among [`WhoActs::parts`].
    pub part: usize,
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

    /// A concept, and every one below it.
    pub fn below(&self, concept: &str) -> Vec<String> {
        let below = self.concepts.keys();
        let below = below.filter(|c| *c != concept && self.is_a(c, concept));
        std::iter::once(concept.to_owned())
            .chain(below.cloned())
            .collect()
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

    /// The first rule that cannot be computed among these and those they
    /// use, and why (F-70).
    pub fn not_built<'a>(
        &'a self,
        roots: impl Iterator<Item = &'a str>,
    ) -> Option<(&'a str, &'a NotRun)> {
        self.first(roots, |_| true)
    }

    /// The first that lacks something, or names what is not found, so that
    /// what it reads is not known whole; one that only needs what is built in
    /// a later stage reads what its plan says.
    pub fn lacking<'a>(
        &'a self,
        roots: impl Iterator<Item = &'a str>,
    ) -> Option<(&'a str, &'a NotRun)> {
        self.first(roots, |why| !matches!(why, NotRun::Later(_)))
    }

    fn first<'a>(
        &'a self,
        roots: impl Iterator<Item = &'a str>,
        is: impl Fn(&NotRun) -> bool,
    ) -> Option<(&'a str, &'a NotRun)> {
        let mut todo: Vec<&str> = roots.collect();
        let mut seen = BTreeSet::new();
        while let Some(address) = todo.pop() {
            if !seen.insert(address) {
                continue;
            }
            if let Some(unbuilt) = self.unbuilt.get(address).filter(|u| is(&u.why)) {
                return Some((address, &unbuilt.why));
            }
            let rule = self.rules.get(address);
            todo.extend(rule.iter().flat_map(|r| &r.reads).map(String::as_str));
            let adds = self.contributions.get(address).into_iter().flatten();
            todo.extend(adds.map(String::as_str));
        }
        None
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

/// A rule that cannot be computed, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct Unbuilt {
    pub kind: RuleKind,
    pub why: NotRun,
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
    /// Of an example that accepts or rejects.
    pub action: Option<ExampleAction>,
    /// Of an example `call`.
    pub call: Option<ExampleCall>,
    pub questions: Vec<Question>,
    /// Of an example `sees`, whose questions are all here.
    pub sees: Option<Sees>,
}

/// What a reader sees, and why not the rest (D-181).
#[derive(Clone, Debug, PartialEq)]
pub struct Sees {
    pub reader: String,
    pub read_at: String,
    /// An agent reads, for the person below (D-186).
    pub of_an_agent: bool,
    pub on_behalf_of: Option<String>,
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
    pub reason: Option<String>,
    pub task: Option<String>,
    pub on_behalf_of: Option<String>,
    pub kind: Option<Address>,
    pub facts: Vec<ExampleFact>,
    pub rejected_by: Option<RejectedBy>,
}

/// The constraint or change rule, by its address, or the rule of the
/// standard, that rejects an action; and for which entity and when, where the example says so.
pub type RejectedBy = (String, Option<String>, Option<String>);

/// A call of a kind of action, and what comes of it (D-77).
#[derive(Clone, Debug, PartialEq)]
pub struct ExampleCall {
    pub kind: Address,
    pub recorded: String,
    pub actor: Option<String>,
    pub approver: Option<String>,
    pub reason: Option<String>,
    pub task: Option<String>,
    pub on_behalf_of: Option<String>,
    pub valid: Option<String>,
    /// By the name the kind gives them, those given.
    pub entities: BTreeMap<String, Vec<Called>>,
    pub result: Outcome,
}

/// One entity given in a call.
#[derive(Clone, Debug, PartialEq)]
pub struct Called {
    /// The local name the example uses, also for one created.
    pub id: Option<String>,
    /// By the name of the part.
    pub given: BTreeMap<String, Given>,
    /// The entity above it, where that one repeats.
    pub within: Option<String>,
    /// Created, where it may be found or created.
    pub new: bool,
    /// The narrower concept the caller names.
    pub concept: Option<Address>,
}

/// What is given of a part: a value as it is written, its choice by its
/// address where there is one.
#[derive(Clone, Debug, PartialEq)]
pub enum Given {
    One(Value),
    Many(Vec<Value>),
    /// For a part whose property the caller names (D-397).
    Named {
        property: Address,
        value: Value,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Exactly the facts recorded, in no order.
    Recorded(Vec<RecordedFact>),
    RejectedBy(RejectedBy),
}

/// A fact a call records, at the level of meaning.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordedFact {
    pub entity: String,
    pub property: Address,
    /// None where the value of a property with one value ends, or is
    /// retracted (D-137).
    pub value: Option<Value>,
    /// None for a plain statement.
    pub mark: Option<model_store_ir::Mark>,
}

/// Why an example is not run: never taken for one that passes, but the one
/// replaced (F-70).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotRun {
    /// It is marked as replaced (PROOF-20).
    Replaced,
    /// It needs this, which is built in a later stage.
    Later(String),
    /// It lacks this part: of a draft.
    Lacks(String),
    /// It names this, which is nothing it may name there: neither content
    /// its module sees, of that kind and once, nor an entity or a fact of its
    /// own.
    NotFound(String),
    /// Its facts could be of this kind of action in more ways than are tried:
    /// whether they are what one call of it records is not known (F-69).
    TooManyWays(Address),
}

impl std::fmt::Display for NotRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotRun::Replaced => write!(f, "it is replaced"),
            NotRun::Later(what) => write!(f, "built in a later stage: {what}"),
            NotRun::Lacks(what) => write!(f, "it lacks {what}"),
            NotRun::NotFound(name) => write!(f, "it names `{name}`, which is not found"),
            NotRun::TooManyWays(kind) => {
                write!(f, "its facts could be of `{kind}` in too many ways to try")
            }
        }
    }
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
