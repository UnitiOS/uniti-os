//! One record of the journal: one action, its place, and the link of the
//! chain (F-2). A record is one line — the canonical writing of one JSON
//! object (RFC 8785, as a module's), then a line feed.
//!
//! ```text
//! {"action":{…},"format":"1","group":{"first":"11","last":"12"},"position":"12","previous":"sha256:…"}
//! ```
//!
//! | Key | Holds |
//! |---|---|
//! | `format` | The version of the record's format — `"1"`. Every record carries its own, so old records stay readable for ever |
//! | `position` | The action's order number, as text: 1 for the first action of a kernel |
//! | `previous` | The fingerprint of the record before — SHA-256 over its line, without the line feed. Left out only in the first record of a kernel |
//! | `group` | The positions of the first and the last action of the group it was stored in — `{"first": "12", "last": "12"}` for an action alone. A group is stored all or nothing (D-364): the record whose position is `last` closes it |
//! | `action` | The action, its values left out (below) |
//!
//! **The journal holds no value** (D-117; physical form, row 3). The value of
//! a fact is kept in the value store under the fact's identifier; the kind of
//! the fact tells whether it has one (FACT-2). **An action's own words** —
//! its name, its reason, its confidence level, and its basis of authority
//! (F-31) — are kept there too, under `<action>/name`, `<action>/reason`,
//! and so on, the record saying only that it has them: `"name": true`. So a fingerprint is never computed over a plain personal value
//! (D-42), and a value can be destroyed with the chain left whole (D-55). So
//! is **the fingerprint of what the writer sent**, `"sent": true` (F-38).
//!
//! **What an action proposes** stands in it apart, under `proposed` (F-61): the
//! address of its `kind`, its `facts` written as facts are, its `attachments`,
//! and that it has a name or a reason — those under `<action>/proposed/name`
//! and `<action>/proposed/reason`, each value under its fact's identifier.
//!
//! The journal of rejections has records of the same form, with `rejection`
//! in the place of `action` (`rejected.rs`; F-58).
//!
//! The parts of an action and of a fact are written by their names in the
//! form (D-43); a part that is not there is left out; nothing else is
//! allowed, so a record is read back exactly or refused.

use kernel_form::{
    Action, Fact, FactKind, Fingerprint, Id, PROPOSED_WORDS, Proposed, Time, Value, WORDS,
};
use shared::canonical::canonical;
use shared::json::Json;

/// The version of the format this code writes.
pub const FORMAT: &str = "1";

/// The key of the value of a fact in the value store.
pub fn value_key(fact: &Id) -> String {
    fact.as_str().to_owned()
}

/// The key of one of an action's own words in the value store, by its name
/// in [`WORDS`].
pub fn word_key(action: &Id, word: &str) -> String {
    format!("{action}/{word}")
}

/// The key of one of the words of what an action proposes, by its name in
/// [`PROPOSED_WORDS`].
pub fn proposed_word_key(action: &Id, word: &str) -> String {
    format!("{action}/proposed/{word}")
}

/// Which of its own words an action has in the value store, each in its
/// place in [`WORDS`].
pub(crate) type Has = [bool; WORDS.len()];

/// What the records of a journal hold: actions, in the kernel's journal; in
/// that of the rejections, actions rejected (F-58).
pub trait Content: Sized {
    /// Its key in the record.
    const KEY: &'static str;
    /// Without its values and words: which it has is said, never what.
    fn write(&self) -> Json;
    /// Each word it has is read back as an empty text.
    fn read(json: &Json) -> Result<Self, Refusal>;
}

impl Content for Action {
    const KEY: &'static str = "action";

    fn write(&self) -> Json {
        write_action(self, Facts::Recorded)
    }

    fn read(json: &Json) -> Result<Action, Refusal> {
        let (action, has) = read_action(json, Facts::Recorded)?;
        Ok(marked(action, has))
    }
}

/// How the facts of an action are written.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Facts {
    /// Their kind tells whether each has a value (FACT-2).
    Recorded,
    /// Tried, they may break that rule too: each says whether it has one.
    Tried,
    /// Left out, with what is proposed: a frame.
    None,
}

/// A record, as read back from the journal: its content without the values
/// and words, which the value store holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record<C = Action> {
    pub position: u64,
    pub previous: Option<String>,
    /// The positions of the first and the last record of its group.
    pub group: (u64, u64),
    /// An action's own words are each `Some` empty text where it has them;
    /// every fact's `value` is `None`.
    pub content: C,
}

/// The line of a record, without its line feed.
pub fn write<C: Content>(
    position: u64,
    previous: Option<&str>,
    group: (u64, u64),
    content: &C,
) -> Vec<u8> {
    let span = vec![
        ("first".to_owned(), text(&group.0.to_string())),
        ("last".to_owned(), text(&group.1.to_string())),
    ];
    let mut o = vec![
        (C::KEY.to_owned(), content.write()),
        ("format".to_owned(), text(FORMAT)),
        ("group".to_owned(), Json::Object(span)),
        ("position".to_owned(), text(&position.to_string())),
    ];
    if let Some(p) = previous {
        o.push(("previous".to_owned(), text(p)));
    }
    canonical(&Json::Object(o))
}

pub(crate) fn text(s: &str) -> Json {
    Json::Text(s.to_owned())
}

pub(crate) fn put(o: &mut Vec<(String, Json)>, key: &str, value: Option<&str>) {
    if let Some(v) = value {
        o.push((key.to_owned(), text(v)));
    }
}

/// An action alone, its facts left out — what the kernel's indexes keep of
/// it, its provenance: the canonical writing of `action` in a record, with
/// an empty list of facts.
pub fn write_frame(a: &Action) -> Vec<u8> {
    canonical(&write_action(a, Facts::None))
}

/// An action alone read back: the action, with no fact, and which of its
/// own words are in the value store.
pub fn read_frame(bytes: &[u8]) -> Result<Action, Refusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| "a frame is UTF-8")?;
    let json = shared::json::read(text).map_err(|_| "a frame is strict JSON")?;
    let (action, has) = read_action(&json, Facts::None)?;
    Ok(marked(action, has))
}

pub(crate) fn write_action(a: &Action, how: Facts) -> Json {
    let facts = match how {
        Facts::None => Vec::new(),
        how => a.facts.iter().map(|f| write_fact(f, how)).collect(),
    };
    let mut o = vec![
        ("id".to_owned(), text(a.id.as_str())),
        ("recorded".to_owned(), text(&a.recorded)),
        ("actor".to_owned(), text(a.actor.as_str())),
        ("source".to_owned(), text(&a.source)),
        ("facts".to_owned(), Json::List(facts)),
    ];
    put(
        &mut o,
        "on_behalf_of",
        a.on_behalf_of.as_ref().map(Id::as_str),
    );
    put(&mut o, "approver", a.approver.as_ref().map(Id::as_str));
    put(&mut o, "approval", a.approval.as_deref());
    put(&mut o, "task", a.task.as_ref().map(Id::as_str));
    put(&mut o, "request_key", a.request_key.as_deref());
    put(&mut o, "kind", a.kind.as_deref());
    for (word, held) in WORDS.iter().zip(a.words()) {
        if held.is_some() {
            o.push(((*word).to_owned(), Json::YesNo(true)));
        }
    }
    put_files(&mut o, &a.attachments);
    if let Some(p) = a.proposed.as_ref().filter(|_| how != Facts::None) {
        o.push(("proposed".to_owned(), write_proposed(p, how)));
    }
    Json::Object(o)
}

fn put_files(o: &mut Vec<(String, Json)>, files: &[Fingerprint]) {
    if !files.is_empty() {
        let files = files.iter().map(|f| text(f.as_str())).collect();
        o.push(("attachments".to_owned(), Json::List(files)));
    }
}

fn write_proposed(p: &Proposed, how: Facts) -> Json {
    let facts = p.facts.iter().map(|f| write_fact(f, how)).collect();
    let mut o = vec![
        ("kind".to_owned(), text(&p.kind)),
        ("facts".to_owned(), Json::List(facts)),
    ];
    for (word, held) in PROPOSED_WORDS.iter().zip(p.words()) {
        if held.is_some() {
            o.push(((*word).to_owned(), Json::YesNo(true)));
        }
    }
    put_files(&mut o, &p.attachments);
    Json::Object(o)
}

fn write_fact(f: &Fact, how: Facts) -> Json {
    let kind = f.kind.name();
    let mut o = vec![
        ("id".to_owned(), text(f.id.as_str())),
        ("entity".to_owned(), text(f.entity.as_str())),
        ("property".to_owned(), text(&f.property)),
        ("valid".to_owned(), text(f.valid.as_str())),
        ("kind".to_owned(), text(kind)),
        ("version".to_owned(), text(&f.version)),
    ];
    put(&mut o, "target", f.target.as_ref().map(Id::as_str));
    if how == Facts::Tried && f.value.is_some() {
        o.push(("value".to_owned(), Json::YesNo(true)));
    }
    Json::Object(o)
}

/// Why a line is not a record of this format.
pub type Refusal = &'static str;

/// The keys of one object, each taken once; any key left over refuses it.
pub(crate) struct Obj<'a> {
    parts: &'a [(String, Json)],
    taken: usize,
}

impl<'a> Obj<'a> {
    pub fn new(json: &'a Json) -> Result<Obj<'a>, Refusal> {
        let parts = json.as_object().ok_or("an object is expected")?;
        Ok(Obj { parts, taken: 0 })
    }

    pub fn get(&mut self, key: &str) -> Option<&'a Json> {
        let v = self.parts.iter().find(|(k, _)| k == key).map(|(_, v)| v);
        self.taken += usize::from(v.is_some());
        v
    }

    pub fn text(&mut self, key: &str) -> Result<Option<String>, Refusal> {
        match self.get(key) {
            None => Ok(None),
            Some(Json::Text(t)) => Ok(Some(t.clone())),
            Some(_) => Err("a part is text"),
        }
    }

    pub fn need(&mut self, key: &str) -> Result<String, Refusal> {
        self.text(key)?.ok_or("a required part is missing")
    }

    pub fn id(&mut self, key: &str) -> Result<Option<Id>, Refusal> {
        self.text(key)?
            .map(|t| Id::parse(&t).ok_or("an identifier is a UUID"))
            .transpose()
    }

    fn need_id(&mut self, key: &str) -> Result<Id, Refusal> {
        self.id(key)?.ok_or("a required identifier is missing")
    }

    pub fn flag(&mut self, key: &str) -> Result<bool, Refusal> {
        match self.get(key) {
            None => Ok(false),
            Some(Json::YesNo(true)) => Ok(true),
            Some(_) => Err("a mark is written `true`, or left out"),
        }
    }

    pub fn done(self) -> Result<(), Refusal> {
        if self.taken == self.parts.len() {
            Ok(())
        } else {
            Err("a part this format does not have")
        }
    }
}

/// A number written as text: digits, no sign, no leading zero.
pub(crate) fn count(t: &str) -> Result<u64, Refusal> {
    let ok = !t.is_empty()
        && t.bytes().all(|b| b.is_ascii_digit())
        && !(t.len() > 1 && t.starts_with('0'));
    ok.then(|| t.parse().ok())
        .flatten()
        .ok_or("a count is written in digits")
}

/// Reads a line, without its line feed, back into a record.
pub fn read<C: Content>(line: &[u8]) -> Result<Record<C>, Refusal> {
    let text = std::str::from_utf8(line).map_err(|_| "a record is UTF-8")?;
    let json = shared::json::read(text).map_err(|_| "a record is strict JSON")?;
    let mut o = Obj::new(&json)?;
    if o.need("format")? != FORMAT {
        return Err("a format this code does not read");
    }
    let position = count(&o.need("position")?)?;
    let group = match o.get("group") {
        Some(g) => {
            let mut g = Obj::new(g)?;
            let span = (count(&g.need("first")?)?, count(&g.need("last")?)?);
            g.done()?;
            span
        }
        None => return Err("the group is missing"),
    };
    let previous = o.text("previous")?;
    let content = C::read(o.get(C::KEY).ok_or("what it records is missing")?)?;
    o.done()?;
    if position == 0 || !(group.0 <= position && position <= group.1) {
        return Err("positions start at 1, inside their group");
    }
    let record = Record {
        position,
        previous,
        group,
        content,
    };
    // Only the canonical writing is a record: read back, it is written the same.
    let link = record.previous.as_deref();
    let again = write(position, link, group, &record.content);
    if again != line {
        return Err("a record is written in its one writing");
    }
    Ok(record)
}

/// An action whose own words are in the value store, each it has held as an
/// empty text: written as a record or a frame, it says which it has.
pub(crate) fn marked(mut action: Action, has: Has) -> Action {
    for (word, has) in action.words_mut().into_iter().zip(has) {
        *word = has.then(String::new);
    }
    action
}

fn read_facts(o: &mut Obj<'_>, how: Facts) -> Result<Vec<Fact>, Refusal> {
    match o.get("facts") {
        Some(Json::List(all)) => all.iter().map(|f| read_fact(f, how)).collect(),
        _ => Err("the facts are a list"),
    }
}

fn read_files(o: &mut Obj<'_>) -> Result<Vec<Fingerprint>, Refusal> {
    let file = |f: &Json| {
        let file = f.as_text().and_then(Fingerprint::parse);
        file.ok_or("an attachment is a fingerprint")
    };
    match o.get("attachments") {
        None => Ok(Vec::new()),
        Some(Json::List(fs)) => fs.iter().map(file).collect(),
        Some(_) => Err("the attachments are a list"),
    }
}

/// Each word it has is read back as an empty text.
fn read_proposed(json: &Json, how: Facts) -> Result<Proposed, Refusal> {
    let mut o = Obj::new(json)?;
    let mut p = Proposed {
        kind: o.need("kind")?,
        name: None,
        reason: None,
        attachments: read_files(&mut o)?,
        facts: read_facts(&mut o, how)?,
    };
    for (word, place) in PROPOSED_WORDS.iter().zip(p.words_mut()) {
        *place = o.flag(word)?.then(String::new);
    }
    o.done()?;
    Ok(p)
}

pub(crate) fn read_action(json: &Json, how: Facts) -> Result<(Action, Has), Refusal> {
    let mut o = Obj::new(json)?;
    let facts = read_facts(&mut o, how)?;
    let attachments = read_files(&mut o)?;
    let proposed = match o.get("proposed") {
        Some(p) if how != Facts::None => Some(Box::new(read_proposed(p, how)?)),
        Some(_) => return Err("a frame holds nothing proposed"),
        None => None,
    };
    let action = Action {
        id: o.need_id("id")?,
        recorded: o.need("recorded")?,
        actor: o.need_id("actor")?,
        on_behalf_of: o.id("on_behalf_of")?,
        approver: o.id("approver")?,
        approval: o.text("approval")?,
        source: o.need("source")?,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        task: o.id("task")?,
        request_key: o.text("request_key")?,
        sent: None,
        kind: o.text("kind")?,
        attachments,
        facts,
        proposed,
    };
    let mut has = Has::default();
    for (word, has) in WORDS.iter().zip(&mut has) {
        *has = o.flag(word)?;
    }
    o.done()?;
    Ok((action, has))
}

/// The value a fact tried has, where it is written that it has one: which, the
/// value store says.
pub(crate) const A_VALUE: Value = Value::YesNo(true);

fn read_fact(json: &Json, how: Facts) -> Result<Fact, Refusal> {
    let mut o = Obj::new(json)?;
    let kind = FactKind::named(&o.need("kind")?).ok_or("a fact kind is one of six")?;
    let fact = Fact {
        id: o.need_id("id")?,
        entity: o.need_id("entity")?,
        property: o.need("property")?,
        value: match how {
            Facts::Tried if o.flag("value")? => Some(A_VALUE),
            _ => None,
        },
        valid: Time::parse(&o.need("valid")?).ok_or("a valid time is a date or an instant")?,
        kind,
        target: o.id("target")?,
        version: o.need("version")?,
    };
    o.done()?;
    Ok(fact)
}
