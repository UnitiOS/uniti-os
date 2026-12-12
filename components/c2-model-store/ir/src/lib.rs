//! C2 — Model store: **the intermediate representation** — stage 2 of the
//! one compiler ([C2 — for building](../../../../specification/implementation/components/c2-model-store.md#the-compiler-inside),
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
//! and keeps a card of a system form not yet read as [`Body::NotYetRead`]:
//! its reader is built in the stage that builds the form
//! ([the conformance suites by stage](../../../../specification/implementation/2-stages.md#the-conformance-suites-by-stage)).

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

/// An example of the standard's kinds — compute, accept, reject. Examples of
/// the system's kinds are read with their forms.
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExampleKind {
    Compute,
    Accept,
    Reject,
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
}

impl Module {
    /// The fingerprint of the version's meaning: SHA-256 over the canonical
    /// form of the document written back from it. Equal to the fingerprint
    /// of the document it was read from, when that was well formed.
    pub fn document_fingerprint(&self) -> String {
        model_store_text::fingerprint(&write::document(self))
    }
}
