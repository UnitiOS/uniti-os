//! C2 — Model store: **the intermediate representation** — stage 2 of the
//! one compiler ([C2 — for building](../../../../docs/guide/components/c2-model-store.md#the-compiler-inside),
//! D-64, D-370).
//!
//! The meaning of one module version, in one canonical structure, as the
//! form readers give it. **It only grows**: a new form or form version adds
//! to it; nothing in it is changed or removed (the graph's shape,
//! "Compiler"). Names are kept as written, never looked up here — the
//! linker resolves them per set (the module text format, principle 6).
//!
//! What is written and what it means are kept apart only where the format
//! allows one writing: a part that may be left out is an `Option`, so that
//! the document can be written back exactly (guard 4, "there and back").
//!
//! Version 1 holds the standard's forms in full, the system's parts that
//! stand on their cards (settings, titles, clauses, the parts of an action),
//! the kind of action and the read rule with their examples `call` and
//! `sees` (stage 1), and keeps a card of a system form not yet read as
//! [`Body::NotYetRead`]:
//! its reader is built in the stage that builds the form
//! ([the conformance suites by stage](../../../../docs/guide/2-stages.md#the-conformance-suites-by-stage)).

pub mod write;

use std::collections::BTreeMap;

pub use model_store_text::Json;

/// Text by language: the key is the language's code.
pub type ByLanguage<T> = BTreeMap<String, T>;

/// A unit or a quantity: each code or name with its power (never zero).
pub type Powers = BTreeMap<String, i64>;

/// One module version.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Module {
    /// The fingerprint of the document it was read from, as it stood — what
    /// names the version (D-369). None for one never read from a document.
    pub fingerprint: Option<String>,
    /// The module's address, `owner/name`.
    pub address: Option<String>,
    pub version: Option<String>,
    /// Every form the document uses, with its version.
    pub forms: BTreeMap<String, String>,
    /// The modules it uses, each with its exact version.
    pub uses: Option<BTreeMap<String, String>>,
    /// The cards, by name.
    pub cards: Option<BTreeMap<String, Card>>,
    /// "Applies to": by concept, then by property.
    pub applies_to: Option<BTreeMap<String, BTreeMap<String, Applies>>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Applies {
    pub required: bool,
    /// The property names an entity of a concept of another module, whose
    /// own card names none (F-49).
    pub title: bool,
}

/// A card: the parts every card may have, and the parts of its form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub text: CardText,
    /// *D-262:* the clauses a rule points to.
    pub clauses: Option<Vec<String>>,
    pub body: Body,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardText {
    pub label: Option<ByLanguage<String>>,
    pub definition: Option<ByLanguage<String>>,
    pub includes: Option<ByLanguage<Vec<String>>>,
    pub excludes: Option<ByLanguage<Vec<String>>>,
    pub note: Option<ByLanguage<Vec<String>>>,
    /// Kept as written: an order that means nothing (principle 5, D-171).
    pub bridges: Option<Vec<Bridge>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bridge {
    pub relation: Relation,
    /// The address of a card (`module/Name`) or an IRI.
    pub target: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    SameAs,
    Broader,
    Narrower,
    Similar,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    Concept {
        parent: Option<String>,
        /// *D-289:* the property that names an entity of the concept.
        title: Option<String>,
    },
    Property(Property),
    ChoiceList {
        kind: Option<ListKind>,
        choices: Option<Vec<String>>,
        /// The system's: the order of a closed list means something.
        ordered: bool,
    },
    Choice {
        /// The open list of another owner it is added to.
        list: Option<String>,
    },
    Computed(Computed),
    Helper(Helper),
    Constraint(Constraint),
    Contribution(Contribution),
    Example(Box<Example>),
    /// The system's: what an action records together (D-71).
    ActionKind(ActionKind),
    /// The system's: who may know what (D-82, D-181).
    ReadRule(ReadRule),
    /// The system's: who may change what is recorded (F-56).
    ChangeRule(ChangeRule),
    /// A card of a system form whose reader is built in a later stage: its
    /// form and its parts, kept exactly as written.
    NotYetRead {
        form: String,
        parts: Vec<(String, Json)>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKind {
    Open,
    Closed,
    Code,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Property {
    pub value_type: Option<ValueType>,
    /// "No" is a statement of its own: kept when written (principle 9).
    pub personal: Option<bool>,
    /// The system's: opened only when named (D-181).
    pub named_only: bool,
    /// The system's: the mark for settings (D-79).
    pub setting: bool,
    pub default: Option<Value>,
    /// *D-198:* searchable, on a text only.
    pub searchable: bool,
    /// *D-259:* formatted text, on a text only.
    pub formatted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueType {
    pub kind: TypeKind,
    /// The concept or the list, with a reference or a choice.
    pub to: Option<String>,
    pub quantity: Option<Powers>,
    pub direction: Option<Direction>,
    pub many: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeKind {
    Text,
    Number,
    YesNo,
    Date,
    Instant,
    Choice,
    Reference,
    /// For a helper only.
    Collection,
    Record,
    Range,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Increase,
    Decrease,
    NoDirection,
    Position,
}

/// The parts shared by every rule card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rule {
    pub personal: Option<bool>,
    pub formula: Option<Node>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Computed {
    pub concept: Option<String>,
    pub parameters: Option<Vec<String>>,
    pub result: Option<ValueType>,
    pub open: Option<bool>,
    /// Opened only by a read rule that names it (D-181, D-186).
    pub named_only: bool,
    pub rule: Rule,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Helper {
    pub concept: Option<String>,
    pub parameters: Option<Vec<String>>,
    pub result: Option<ValueType>,
    pub rule: Rule,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Constraint {
    pub concept: Option<String>,
    pub message: Option<ByLanguage<String>>,
    pub rule: Rule,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contribution {
    /// The concept and the property it adds to.
    pub to: Option<(String, String)>,
    pub rule: Rule,
}

/// A kind of action: what is recorded together; it judges nothing (D-71).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActionKind {
    /// The entities of the action, each under a name.
    pub entities: Option<BTreeMap<String, ActionEntity>>,
    /// The parts the caller gives, each under the name the caller uses.
    pub given: Option<BTreeMap<String, Given>>,
    /// The facts always stated: by entity, then by property.
    pub fixed: Option<BTreeMap<String, BTreeMap<String, Fixed>>>,
    pub reason_required: bool,
    /// The facts are given by the caller as written (the merge, D-96).
    pub as_written: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActionEntity {
    pub concept: Option<String>,
    /// A generic kind: an existing entity of any concept (D-85).
    pub which_concept: Option<Which>,
    /// The caller may name a concept below `concept` for a new entity.
    pub narrower: bool,
    pub is: Option<EntityIs>,
    pub repeats: bool,
    /// For an entity that repeats: the entity each one belongs to.
    pub within: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityIs {
    New,
    Existing,
    ExistingOrNew,
}

/// What a generic kind lets the caller name (D-85).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Any,
    /// Only a property with the mark for settings.
    Setting,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Given {
    pub entity: Option<String>,
    pub property: Option<String>,
    pub which_property: Option<Which>,
    pub required: bool,
    pub many: bool,
    /// Left out: set.
    pub mode: Option<Mode>,
    /// *D-159:* given only where its entity is created.
    pub when_new: bool,
}

/// How a value enters; left out, it is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Add,
    End,
    Correct,
    Retract,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fixed {
    /// None for a fact that ends or retracts the value in force.
    pub value: Option<FixedValue>,
    pub mode: Option<Mode>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FixedValue {
    /// A fixed value or a choice: the same in every call.
    Value(Value),
    /// Another entity of the action.
    Entity(String),
    /// The actor of the call.
    Actor,
    /// The approver if the call names one, otherwise the actor.
    Responsible,
}

/// A read rule (D-181): it opens, or with `closes` it closes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadRule {
    /// The card writes `applies_to`, whole or not.
    pub applies_to: bool,
    pub concept: Option<String>,
    /// The properties it names; none for the whole concept.
    pub properties: Option<Vec<String>>,
    pub closes: bool,
    /// Yes or no; `reader` and `question_time` are its own values.
    pub condition: Option<Node>,
}

/// A change rule (F-56): who may state, end, or repair a value of an entity
/// there already. It reads who acts, and never what is sent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangeRule {
    /// The card writes `applies_to`, whole or not.
    pub applies_to: bool,
    pub concept: Option<String>,
    /// The properties it guards, by name; or `which_property`.
    pub properties: Option<Vec<String>>,
    /// Every setting of the concept, of whichever module.
    pub which_property: Option<Which>,
    /// Yes or no, read as it stood before the action.
    pub condition: Option<Node>,
    pub message: Option<ByLanguage<String>>,
}

/// A value written in a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// An exact decimal, written one way (principle 2), with its unit.
    Number {
        number: String,
        unit: Option<Powers>,
    },
    /// The number before the sign; it means that number divided by 100.
    Percent(String),
    Text {
        text: String,
        lang: Option<String>,
    },
    YesNo(bool),
    Date(String),
    /// To the second, with its offset.
    Instant(String),
    /// In an example, and the default of a setting.
    Choice(String),
    /// In an example only.
    Entity(String),
    /// In an example only.
    Concept(String),
}

/// A node of a formula tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    Value(Value),
    /// A local name, a choice, or a unit — decided by the linker.
    Name(String),
    This,
    T,
    ThisAction,
    Contributions,
    /// The system's, in the condition of a read rule.
    Reader,
    QuestionTime,
    /// The system's, in what a workflow may see.
    Subject,
    SubjectKey,
    Get {
        from: Box<Node>,
        name: String,
        args: Option<Vec<Node>>,
    },
    Call {
        name: String,
        args: Vec<Argument>,
        named: Option<BTreeMap<String, Argument>>,
    },
    Helper {
        name: String,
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
        name: String,
        value: Box<Node>,
        body: Box<Node>,
    },
    Record(Vec<(String, Node)>),
    List(Vec<Node>),
    /// A node that could not be read; its finding says why.
    Hole,
}

impl Node {
    /// The node and every node in it, each once, the outer first. No deeper
    /// than a document may be nested.
    pub fn each<'a>(&'a self, f: &mut impl FnMut(&'a Node)) {
        f(self);
        match self {
            Node::Get { from, args, .. } => {
                from.each(f);
                args.iter().flatten().for_each(|a| a.each(f));
            }
            Node::Call { args, named, .. } => {
                for a in args.iter().chain(named.iter().flat_map(BTreeMap::values)) {
                    if let Argument::Node(n) | Argument::Bind { body: n, .. } = a {
                        n.each(f);
                    }
                }
            }
            Node::Helper { args, .. } | Node::List(args) => args.iter().for_each(|a| a.each(f)),
            Node::Negate(x) | Node::Not(x) => x.each(f),
            Node::Binary { a, b, .. } => {
                a.each(f);
                b.each(f);
            }
            Node::If {
                condition: a,
                then: b,
                otherwise: c,
            } => [a, b, c].into_iter().for_each(|n| n.each(f)),
            Node::With {
                record: a,
                value: b,
                ..
            }
            | Node::Let {
                value: a, body: b, ..
            } => {
                a.each(f);
                b.each(f);
            }
            Node::Record(parts) => parts.iter().for_each(|(_, v)| v.each(f)),
            Node::Value(_)
            | Node::Name(_)
            | Node::This
            | Node::T
            | Node::ThisAction
            | Node::Contributions
            | Node::Reader
            | Node::QuestionTime
            | Node::Subject
            | Node::SubjectKey
            | Node::Hole => {}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Equal,
    NotEqual,
    Less,
    AtMost,
    Greater,
    AtLeast,
    In,
    And,
    Or,
}

impl BinaryOp {
    pub const ALL: [BinaryOp; 13] = [
        BinaryOp::Add,
        BinaryOp::Subtract,
        BinaryOp::Multiply,
        BinaryOp::Divide,
        BinaryOp::Equal,
        BinaryOp::NotEqual,
        BinaryOp::Less,
        BinaryOp::AtMost,
        BinaryOp::Greater,
        BinaryOp::AtLeast,
        BinaryOp::In,
        BinaryOp::And,
        BinaryOp::Or,
    ];

    pub fn word(self) -> &'static str {
        match self {
            BinaryOp::Add => "add",
            BinaryOp::Subtract => "subtract",
            BinaryOp::Multiply => "multiply",
            BinaryOp::Divide => "divide",
            BinaryOp::Equal => "equal",
            BinaryOp::NotEqual => "not_equal",
            BinaryOp::Less => "less",
            BinaryOp::AtMost => "at_most",
            BinaryOp::Greater => "greater",
            BinaryOp::AtLeast => "at_least",
            BinaryOp::In => "in",
            BinaryOp::And => "and",
            BinaryOp::Or => "or",
        }
    }
}

/// An argument of a core operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Argument {
    Node(Node),
    /// `x: …` — names bound for the body.
    Bind {
        names: Vec<String>,
        body: Node,
    },
    Unit(Powers),
}

/// An example: of the standard's kinds — compute, accept, reject — and of
/// the system's kinds read so far — `call`, `sees`. The others are read with
/// their forms.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Example {
    pub kind: Option<ExampleKind>,
    pub title: Option<String>,
    pub explanation: Option<String>,
    pub domain: Option<String>,
    /// The default zone, as an offset.
    pub zone: Option<String>,
    pub status: Option<Status>,
    pub reason: Option<String>,
    pub replaced_by: Option<String>,
    pub facts: Option<Facts>,
    pub action: Option<Action>,
    pub questions: Option<Vec<Question>>,
    /// `call`: the call, and the facts it records.
    pub call: Option<Call>,
    /// `sees`: the entity that reads, the time of reading, and for an agent
    /// the person it acts for and its workflow (D-186).
    pub reader: Option<String>,
    pub read_at: Option<String>,
    pub on_behalf_of: Option<String>,
    pub workflow: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExampleKind {
    Compute,
    Accept,
    Reject,
    Call,
    Sees,
}

/// The call of an example `call`: a kind of action called, and exactly the
/// facts it records, or the constraint that rejects it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Call {
    pub action_kind: Option<String>,
    pub recorded: Option<String>,
    pub actor: Option<String>,
    pub approver: Option<String>,
    pub reason: Option<String>,
    pub task: Option<String>,
    pub on_behalf_of: Option<String>,
    pub valid: Option<String>,
    /// By the name of the entity, those given.
    pub entities: Option<BTreeMap<String, Vec<CallEntity>>>,
    /// `Recorded` or `RejectedBy`.
    pub result: Option<Outcome>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CallEntity {
    /// The local name the example uses, also for one created.
    pub id: Option<String>,
    pub given: Option<BTreeMap<String, GivenValue>>,
    pub within: Option<String>,
    /// Created, where it may be found or created.
    pub new: bool,
    /// The narrower concept the caller names.
    pub concept: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GivenValue {
    One(Value),
    /// For a part with `many`.
    Many(Vec<Value>),
    /// *D-397:* for a part with `which_property`: the property the caller
    /// names, and its value.
    Named {
        property: String,
        value: Value,
    },
}

/// A fact a call records, at the level of meaning.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recorded {
    pub entity: String,
    pub property: String,
    pub value: Option<Value>,
    /// Left out: a plain statement.
    pub mark: Option<Mark>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Added,
    Ended,
    Corrected,
    Retracted,
}

/// Why a reader is not shown something (D-181, D-186).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosedWhy {
    /// No rule opens it, or none could tell.
    NoOpening,
    /// The property of an entity not there for the reader.
    NotThere,
    /// The floor, or a personal value for an agent with no workflow.
    Floor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Active,
    Replaced,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// Another example whose facts these are.
    pub as_in: Option<String>,
    pub recorded: Option<String>,
    /// In the order they are loaded.
    pub rows: Option<Vec<Fact>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fact {
    pub label: String,
    pub entity: String,
    pub property: String,
    pub value: Option<Value>,
    /// A date or an instant.
    pub valid: Option<String>,
    pub recorded: Option<String>,
    pub kind: Option<FactKind>,
    pub target: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactKind {
    Replacement,
    Ending,
    Correction,
    Retraction,
    Redaction,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Action {
    pub recorded: Option<String>,
    pub actor: Option<String>,
    pub approver: Option<String>,
    /// The system's: the kind of action it names.
    pub action_kind: Option<String>,
    /// D-159: a reason, on any action.
    pub reason: Option<String>,
    /// The system's (form `action_parts`).
    pub task: Option<String>,
    pub on_behalf_of: Option<String>,
    pub facts: Option<Vec<Fact>>,
    pub result: Option<Outcome>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    pub entity: Option<String>,
    pub property: Option<String>,
    pub args: Option<Vec<Node>>,
    pub t: Option<String>,
    pub r: Option<String>,
    pub result: Option<Outcome>,
    /// *D-264:* the clauses expected on the path of its trace.
    pub cites: Option<Vec<String>>,
}

/// The expected result of a question or an action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Value(Node),
    Empty,
    NotComputable(String),
    Accepted,
    RejectedBy {
        constraint: String,
        entity: Option<String>,
        at: Option<String>,
    },
    /// An example `call`: exactly the facts recorded.
    Recorded(Vec<Recorded>),
    /// An example `sees`.
    Visible,
    Closed(ClosedWhy),
    /// The closing rule, by its name.
    ClosedBy(String),
}

impl Module {
    /// The fingerprint of the document written back from it: SHA-256 over
    /// its canonical form. Equal to the fingerprint of the document it was
    /// read from, when that was well formed.
    pub fn document_fingerprint(&self) -> String {
        model_store_text::fingerprint(&write::document(self))
    }
}
