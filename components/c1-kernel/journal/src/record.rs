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
//! (D-42), and a value can be destroyed with the chain left whole (D-55).
//!
//! The parts of an action and of a fact are written by their names in the
//! form (D-43); a part that is not there is left out; nothing else is
//! allowed, so a record is read back exactly or refused.

use kernel_form::{Action, Fact, FactKind, Fingerprint, Id, Time, WORDS};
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

/// Which of its own words an action has in the value store, each in its
/// place in [`WORDS`].
pub type Has = [bool; WORDS.len()];

/// A record, as read back from the journal: the action without its values
/// and words, which the value store holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub position: u64,
    pub previous: Option<String>,
    /// The positions of the first and the last action of its group.
    pub group: (u64, u64),
    /// The action; its own words and every fact's `value` are `None`.
    pub action: Action,
    pub has: Has,
}

/// The line of a record, without its line feed.
pub fn write(position: u64, previous: Option<&str>, group: (u64, u64), action: &Action) -> Vec<u8> {
    let span = vec![
        ("first".to_owned(), text(&group.0.to_string())),
        ("last".to_owned(), text(&group.1.to_string())),
    ];
    let mut o = vec![
        ("action".to_owned(), write_action(action, true)),
        ("format".to_owned(), text(FORMAT)),
        ("group".to_owned(), Json::Object(span)),
        ("position".to_owned(), text(&position.to_string())),
    ];
    if let Some(p) = previous {
        o.push(("previous".to_owned(), text(p)));
    }
    canonical(&Json::Object(o))
}

fn text(s: &str) -> Json {
    Json::Text(s.to_owned())
}

fn put(o: &mut Vec<(String, Json)>, key: &str, value: Option<&str>) {
    if let Some(v) = value {
        o.push((key.to_owned(), text(v)));
    }
}

/// An action alone, its facts left out — what the kernel's indexes keep of
/// it, its provenance: the canonical writing of `action` in a record, with
/// an empty list of facts.
pub fn write_frame(a: &Action) -> Vec<u8> {
    canonical(&write_action(a, false))
}

/// An action alone read back: the action, with no fact, and which of its
/// own words are in the value store.
pub fn read_frame(bytes: &[u8]) -> Result<(Action, Has), Refusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| "a frame is UTF-8")?;
    let json = shared::json::read(text).map_err(|_| "a frame is strict JSON")?;
    read_action(&json)
}

fn write_action(a: &Action, facts: bool) -> Json {
    let facts = if facts {
        a.facts.iter().map(write_fact).collect()
    } else {
        Vec::new()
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
    if !a.attachments.is_empty() {
        let files = a.attachments.iter().map(|f| text(f.as_str())).collect();
        o.push(("attachments".to_owned(), Json::List(files)));
    }
    Json::Object(o)
}

fn write_fact(f: &Fact) -> Json {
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
    Json::Object(o)
}

/// Why a line is not a record of this format.
pub type Refusal = &'static str;

/// The keys of one object, each taken once; any key left over refuses it.
struct Obj<'a> {
    parts: &'a [(String, Json)],
    taken: usize,
}

impl<'a> Obj<'a> {
    fn new(json: &'a Json) -> Result<Obj<'a>, Refusal> {
        let parts = json.as_object().ok_or("an object is expected")?;
        Ok(Obj { parts, taken: 0 })
    }

    fn get(&mut self, key: &str) -> Option<&'a Json> {
        let v = self.parts.iter().find(|(k, _)| k == key).map(|(_, v)| v);
        self.taken += usize::from(v.is_some());
        v
    }

    fn text(&mut self, key: &str) -> Result<Option<String>, Refusal> {
        match self.get(key) {
            None => Ok(None),
            Some(Json::Text(t)) => Ok(Some(t.clone())),
            Some(_) => Err("a part is text"),
        }
    }

    fn need(&mut self, key: &str) -> Result<String, Refusal> {
        self.text(key)?.ok_or("a required part is missing")
    }

    fn id(&mut self, key: &str) -> Result<Option<Id>, Refusal> {
        self.text(key)?
            .map(|t| Id::parse(&t).ok_or("an identifier is a UUID"))
            .transpose()
    }

    fn need_id(&mut self, key: &str) -> Result<Id, Refusal> {
        self.id(key)?.ok_or("a required identifier is missing")
    }

    fn flag(&mut self, key: &str) -> Result<bool, Refusal> {
        match self.get(key) {
            None => Ok(false),
            Some(Json::YesNo(true)) => Ok(true),
            Some(_) => Err("a mark is written `true`, or left out"),
        }
    }

    fn done(self) -> Result<(), Refusal> {
        if self.taken == self.parts.len() {
            Ok(())
        } else {
            Err("a part this format does not have")
        }
    }
}

/// A number written as text: digits, no sign, no leading zero.
fn count(t: &str) -> Result<u64, Refusal> {
    let ok = !t.is_empty()
        && t.bytes().all(|b| b.is_ascii_digit())
        && !(t.len() > 1 && t.starts_with('0'));
    ok.then(|| t.parse().ok())
        .flatten()
        .ok_or("a count is written in digits")
}

/// Reads a line, without its line feed, back into a record.
pub fn read(line: &[u8]) -> Result<Record, Refusal> {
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
    let (action, has) = read_action(o.get("action").ok_or("the action is missing")?)?;
    o.done()?;
    if position == 0 || !(group.0 <= position && position <= group.1) {
        return Err("positions start at 1, inside their group");
    }
    let record = Record {
        position,
        previous,
        group,
        action,
        has,
    };
    // Only the canonical writing is a record: read back, it is written the same.
    let again = write_record(&record);
    if again != line {
        return Err("a record is written in its one writing");
    }
    Ok(record)
}

fn write_record(r: &Record) -> Vec<u8> {
    let a = marked(r.action.clone(), r.has);
    write(r.position, r.previous.as_deref(), r.group, &a)
}

/// An action whose own words are in the value store, each it has held as an
/// empty text: written as a record or a frame, it says which it has.
pub fn marked(mut action: Action, has: Has) -> Action {
    for (word, has) in action.words_mut().into_iter().zip(has) {
        *word = has.then(String::new);
    }
    action
}

fn read_action(json: &Json) -> Result<(Action, Has), Refusal> {
    let mut o = Obj::new(json)?;
    let facts = match o.get("facts") {
        Some(Json::List(fs)) => fs.iter().map(read_fact).collect::<Result<Vec<_>, _>>()?,
        _ => return Err("the facts are a list"),
    };
    let attachments = match o.get("attachments") {
        None => Vec::new(),
        Some(Json::List(fs)) => fs
            .iter()
            .map(|f| {
                f.as_text()
                    .and_then(Fingerprint::parse)
                    .ok_or("an attachment is a fingerprint")
            })
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err("the attachments are a list"),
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
        kind: o.text("kind")?,
        attachments,
        facts,
    };
    let mut has = Has::default();
    for (word, has) in WORDS.iter().zip(&mut has) {
        *has = o.flag(word)?;
    }
    o.done()?;
    Ok((action, has))
}

fn read_fact(json: &Json) -> Result<Fact, Refusal> {
    let mut o = Obj::new(json)?;
    let kind = FactKind::named(&o.need("kind")?).ok_or("a fact kind is one of six")?;
    let fact = Fact {
        id: o.need_id("id")?,
        entity: o.need_id("entity")?,
        property: o.need("property")?,
        value: None,
        valid: Time::parse(&o.need("valid")?).ok_or("a valid time is a date or an instant")?,
        kind,
        target: o.id("target")?,
        version: o.need("version")?,
    };
    o.done()?;
    Ok(fact)
}
