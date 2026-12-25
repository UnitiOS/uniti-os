//! C13 — Presentation: **the page description** — the one contract between
//! presentation and what renders a page: the web shell, and its renderer
//! inside MCP Apps
//! ([C13 concept](../../../../specification/spec/3-components/c13-presentation/01-concept.md#concept-and-boundaries),
//! point 3; D-252). Its exact form was left to implementation (D-347) and is
//! [F-35](../../../../docs/findings.md).
//!
//! - **The shell knows this vocabulary and no business.** What a page is
//!   about comes as addresses, labels, and values; a page of the generated
//!   base and one of a view module are described alike, and the shell draws
//!   them by the same code.
//! - **A cell is never empty in silence** (D-25, D-102): values, "empty", or
//!   a locked signal with its words ([`Cell`]).
//! - **Nothing closed is in it**: every content was released by the read gate
//!   to the page's reader before it came here.
//! - **It only grows.** A page names the version of its form; a stage adds
//!   what it builds. In stage 1: the patterns list, detail, and form, and
//!   the signals of the generated base.
//!
//! The samples in `samples/` are the contract as both sides test it: this
//! crate writes them, and the shell renders them.

mod write;

/// The version of the form, named by every page.
pub const FORM: &str = "1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub frame: Frame,
    pub body: Body,
}

/// What the shell locks on every page, whatever the view says (D-254).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The page itself: asked for again, it is this one.
    pub page: Link,
    /// Whom it was composed for: who is logged in (F-51).
    pub reader: Reference,
    pub title: Label,
    /// The language the reader reads in (D-225).
    pub language: String,
    pub times: Times,
    /// What the page ranges over, always said: as far as its reader may see
    /// (D-186).
    pub scope: Label,
    /// The reader's navigation, in order; it comes with every page (D-354).
    pub navigation: Vec<Group<Entry>>,
}

/// The control of time: the two times the whole page is read at (D-368).
/// When not now, the shell shows "as we knew it on …" across the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Times {
    /// *T*, an instant in the organisation's time zone.
    pub valid: String,
    /// *R*, the same.
    pub known: String,
    /// Both are the instant the page was asked for.
    pub now: bool,
}

/// Where a page is: written as an entry of a navigation is (D-372), with the
/// entity it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub to: Address,
    /// The entity of a detail, or the one a form acts on.
    pub on: Option<String>,
    /// Of a form: the property it changes, where its kind of action leaves it
    /// to the caller — a setting. Of a concept `on` an entity: the property by
    /// which the entities of a list refer to it.
    pub property: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Address {
    /// A part of the generated base, by its address in the model: a concept —
    /// its list, or with an entity its detail —, a kind of action, a named
    /// reading (D-267).
    Model(String),
    /// A view of a view module.
    View(String),
}

/// Words for a person, in one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    pub text: String,
    /// Set when the words are not in the reader's language: the shell marks
    /// them (D-281).
    pub language: Option<String>,
}

/// A part of a page: its name, by which a layer above extends it (D-256), and
/// its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    pub label: Label,
    /// The card it points to, always openable, whatever the view calls it
    /// here (D-255). None for a part of the view's own.
    pub card: Option<Card>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub address: String,
    pub label: Label,
    pub definition: Label,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub label: Label,
    pub link: Link,
}

/// A labelled container: a group of the navigation, a section of a detail, a
/// group of a form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group<Item> {
    pub part: Part,
    pub items: Vec<Item>,
}

/// The page's pattern with its regions filled. Of the nine (D-254), those
/// stage 1 builds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    List(List),
    Detail(Detail),
    Form(Form),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    pub columns: Vec<Part>,
    pub rows: Vec<Row>,
    /// Where the next rows begin; none at the end.
    pub more: Option<String>,
    /// Where the list can be searched by words (D-198); none where nothing
    /// of its concept is.
    pub search: Option<Search>,
    /// What may be begun from the list, as recording a person.
    pub actions: Vec<Action>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Search {
    /// The words the rows were found by, the best match first; none: the
    /// whole list.
    pub text: Option<String>,
    /// More are found than these: longer words find fewer.
    pub more: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub entity: String,
    /// Its own concept's label, which stands for it where it has no name to
    /// show (D-289): a view's title does not.
    pub concept: Label,
    /// Its title, in a list of the generated base (D-289).
    pub title: Title,
    /// The page that shows it whole.
    pub link: Option<Link>,
    /// One for each column, in their order.
    pub cells: Vec<Cell>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    pub entity: String,
    pub head: Vec<Field>,
    pub sections: Vec<Group<Field>>,
    pub related: Vec<Related>,
    pub actions: Vec<Action>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub part: Part,
    pub cell: Cell,
    /// What changes this one alone: a setting.
    pub actions: Vec<Action>,
}

/// A small list of what refers to the entity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Related {
    /// The property that refers to it; the page of all that do is this
    /// page's own link, with the property.
    pub part: Part,
    /// The concept of those that do; none where they may be of several.
    pub of: Option<Label>,
    /// Or the signal in its place, when the whole of it may not be shown.
    pub list: Result<List, Signal>,
}

/// A kind of action, offered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub part: Part,
    pub at: At,
}

/// Where an action is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum At {
    /// In its form, which opens by the link.
    Form(Link),
    /// On a page of identity's own, apart from every page described here
    /// (B-11), whose address the shell knows.
    Own(Own),
}

/// The pages of identity's own that make an act from its beginning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own {
    /// Where a person adds a passkey of their own (F-55).
    AddPasskey,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    /// The address of the kind of action: what is sent through the doors.
    pub action: String,
    /// Every entity of the action, whether something is asked of it or not.
    pub entities: Vec<Entity>,
    /// Whether the action is refused without a reason.
    pub reason_required: bool,
    /// Whether the person confirms it on the system's own page, with a
    /// passkey (D-173): the doors are asked for the link to it.
    pub confirm: bool,
    pub groups: Vec<Group<Input>>,
}

/// An entity of a kind of action, by its name there: what the shell sends
/// each input under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: String,
    pub is: Stands,
}

/// What stands for an entity of an action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stands {
    /// One the action records.
    New,
    /// The one acted on, as it is named to the reader, so that no one changes
    /// another than they mean.
    On(Reference),
    /// One there already, which the person chooses; the first proposed, which
    /// they may change (D-255).
    Chosen(Card, Among, Option<Reference>),
}

/// The entities one may be chosen from, as far as the reader may see: the
/// first of them. Where there are more, the list of the concept is searched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Among {
    pub of: Vec<Reference>,
    pub more: bool,
    /// Whether that list can be searched by words.
    pub search: bool,
}

/// What a person fills: one part `given` of the kind of action. A refusal
/// names it, so that the shell marks the field (D-279).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub part: Part,
    /// The entity of the action it is about, by its name there.
    pub entity: String,
    pub given: String,
    /// The call names the property too, by the part's name (D-397).
    pub names: bool,
    pub kind: Kind,
    pub required: bool,
    /// More than one value may be given.
    pub many: bool,
    /// First values: a proposal the person may change (D-255).
    pub first: Vec<Value>,
}

/// The standard's seven types of value (`form/03` §2.1), as an input asks
/// for them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    /// The units to choose from; none for a bare number.
    Number(Vec<Choice>),
    YesNo,
    Date,
    Instant,
    Choice(Vec<Choice>),
    /// One of the entities of the concept.
    Reference(Card, Among),
}

/// A choice of a list, or a unit: its address or code, and its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub address: String,
    pub label: Label,
}

/// What stands in one place of a page: never null or 0 in silence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cell {
    /// One value, or several of a property that holds several.
    Values(Value, Vec<Value>),
    /// Read, and there is none: said in so many words.
    Empty,
    Signal(Signal),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    /// A number is written as text, exactly, with its unit.
    Number(String, Option<Choice>),
    YesNo(bool),
    Date(String),
    Instant(String),
    Choice(Choice),
    Reference(Reference),
}

/// Another entity, shown by its title (D-289): where that is closed to the
/// reader, by its concept's label and the signal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub entity: String,
    pub concept: Label,
    pub title: Title,
    pub link: Option<Link>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Title {
    Text(String),
    /// The concept has no title, or the entity none yet: its identifier shows.
    None,
    Signal(Signal),
}

/// A locked signal in place of what cannot be shown: always drawn, always
/// openable to its explanation (D-282, point 6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signal {
    pub code: Code,
    /// Why, in words. It never holds the value, nor says which value closed it.
    pub text: Label,
}

/// The signals of stage 1, by their codes in the catalogue
/// ([§4](../../../../specification/spec/4-cross-cutting.md#the-catalogue-of-codes)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    Closed,
    NotComputable,
}

impl Page {
    /// The page as it is sent: JSON with no number and no `null`, a part that
    /// is not there left out, as everything the system writes.
    pub fn to_json(&self) -> shared::json::Json {
        write::page(self)
    }
}
