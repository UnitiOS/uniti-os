//! **The tools of one reader** (D-198, D-200), those that read and those that
//! act ([`acts`]): made from the schema of the doors, as the read gate cuts it
//! (C12, door 2). Nothing here knows a module.
//!
//! **The list is clarity, not the guard**: what a tool gives is judged when
//! it is asked. A tool of a concept that is closed is as one that is not
//! there (D-186, F-82).

mod acts;

use std::collections::BTreeMap;

pub use acts::Acts;
use model_store::door_22::{Address, CardWords, Property, Schema, TypeKind};
use shared::canonical::sha256;
use shared::json::Json;

use crate::call::WORDS;
use crate::envelope::number;
use crate::mcp::Tool;
use crate::reading::{NAME, NAMED};

/// The system's own, whose names hold no `_` (F-81).
pub const SEARCH: &str = "search";
pub const FIND: &str = "find-tools";
pub const READ: &str = "read";
pub const MY_TASK: &str = "my-task";
pub const PROPOSE: &str = "propose";

/// More tools than these in one list, and they are asked by the joint way
/// (D-200, point 3; F-82).
const MOST: usize = 40;
/// How many "find tools" gives at a time, each with its schema.
const FOUND: usize = 10;
/// A client puts a prefix of its own before a name (F-81).
const LONGEST: usize = 64;
/// More choices than these are counted, not named.
const CHOICES: usize = 12;

/// What is read of a concept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum What {
    /// One entity.
    Read,
    /// The entities, page by page.
    List,
    /// What refers to one.
    Referring,
}

impl What {
    const ALL: [What; 3] = [What::Read, What::List, What::Referring];

    pub fn word(self) -> &'static str {
        match self {
            What::Read => "read",
            What::List => "list",
            What::Referring => "referring",
        }
    }

    pub fn of(word: &str) -> Option<What> {
        What::ALL.into_iter().find(|w| w.word() == word)
    }
}

/// What a tool does with what it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Does {
    Reads(What),
    /// It is a kind of action.
    Acts,
}

impl Does {
    fn word(self) -> &'static str {
        match self {
            Does::Reads(what) => what.word(),
            Does::Acts => PROPOSE,
        }
    }
}

/// The names of the tools of one reader (F-81). Looked up, never taken
/// apart.
///
/// Two that are alike when a client folds their letters are told apart by a
/// fingerprint **only where both are open to this reader** (F-94, 6), or the
/// name of one would tell of the other. So a name may change with what is
/// open; each tool answers to its other names too.
pub struct Names {
    listed: BTreeMap<String, (Address, Does)>,
    others: BTreeMap<String, (Address, Does)>,
}

impl Names {
    pub fn of(open: &Schema, acts: &Acts) -> Names {
        let all = open.concepts.keys();
        let all = all.flat_map(|a| What::ALL.map(|w| (a, w)));
        let all = all.filter(|(a, w)| is_open(open, a, *w));
        let all = all.map(|(a, w)| (a.clone(), Does::Reads(w)));
        let kinds = acts.kinds.keys().map(|a| (a.clone(), Does::Acts));
        Names::made(all.chain(kinds).collect())
    }

    fn made(all: Vec<(Address, Does)>) -> Names {
        let uncut = |a: &str, does: Does| {
            let a = a.replace('/', "_");
            match does {
                Does::Reads(what) => format!("{a}-{}", what.word()),
                Does::Acts => a,
            }
        };
        let mut alike: BTreeMap<String, usize> = BTreeMap::new();
        for (a, w) in &all {
            *alike.entry(uncut(a, *w).to_lowercase()).or_default() += 1;
        }
        let (mut listed, mut others) = (BTreeMap::new(), BTreeMap::new());
        for of in all {
            let name = uncut(&of.0, of.1);
            let alone = alike[&name.to_lowercase()] == 1;
            others.insert(name.clone(), of.clone());
            others.insert(short(name.clone(), false), of.clone());
            listed.insert(short(name, alone), of);
        }
        Names { listed, others }
    }
}

fn is_open(schema: &Schema, concept: &str, what: What) -> bool {
    let of = schema.concepts.get(concept);
    of.is_some_and(|c| what != What::Referring || !c.referring.is_empty())
}

/// SHA-256, in hexadecimal.
fn signs(of: &str) -> String {
    let of = sha256(of.as_bytes());
    of.rsplit(':').next().unwrap_or_default().to_owned()
}

/// A name that is long, or not alone when a client folds its letters, ends
/// in the fingerprint of all of it.
fn short(name: String, alone: bool) -> String {
    const SIGNS: usize = 16;
    if alone && name.len() <= LONGEST {
        return name;
    }
    let of = signs(&name);
    // Every sign of an address is one byte (ADDRESS-2).
    let kept = name.len().min(LONGEST - SIGNS - 1);
    format!("{}-{}", &name[..kept], &of[..SIGNS])
}

/// The tools of one reader.
pub struct Tools<'a> {
    pub names: &'a Names,
    /// As the read gate cut it for them.
    pub open: &'a Schema,
    pub acts: &'a Acts,
    /// Whether they work under a task, as an agent does.
    pub task: bool,
    pub language: &'a str,
}

fn object(parts: Vec<(&str, Json)>) -> Json {
    Json::Object(parts.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

fn text(of: impl Into<String>) -> Json {
    Json::Text(of.into())
}

/// What a tool is given: an object of these parts and no other.
fn input(parts: Vec<(&str, Json)>, required: &[&str]) -> Json {
    let mut of = vec![("type", text("object"))];
    if !parts.is_empty() {
        of.push(("properties", object(parts)));
    }
    if !required.is_empty() {
        let required = required.iter().map(|r| text(*r)).collect();
        of.push(("required", Json::List(required)));
    }
    of.push(("additionalProperties", Json::YesNo(false)));
    object(of)
}

/// Words to look for.
fn sought(why: &str) -> Json {
    object(vec![
        ("type", text("string")),
        ("maxLength", number(WORDS)),
        ("description", text(why)),
    ])
}

fn said(why: &str) -> Json {
    object(vec![("type", text("string")), ("description", text(why))])
}

fn identifier(why: &str) -> Json {
    let of = [("type", "string"), ("format", "uuid"), ("description", why)];
    object(of.map(|(k, v)| (k, text(v))).into())
}

fn addresses(why: &str) -> Json {
    object(vec![
        ("type", text("array")),
        ("maxItems", number(NAMED)),
        (
            "items",
            object(vec![
                ("type", text("string")),
                ("maxLength", number(NAME)),
                ("pattern", text("^[A-Za-z0-9/_-]*$")),
            ]),
        ),
        ("description", text(why)),
    ])
}

/// The points of asking of a reading (D-198).
fn times() -> [(&'static str, Json); 2] {
    let valid = "What holds at this time: a date, or an instant with its offset, as \
                 2026-12-01T09:00:00+07:00. Left out: now.";
    let known = "As it was known at this instant, written with its offset. Left out: all that \
                 is known now.";
    [("valid", said(valid)), ("known", said(known))]
}

fn page() -> [(&'static str, Json); 2] {
    let most = [
        ("type", "string"),
        ("pattern", "^([1-9][0-9]?|[1-4][0-9][0-9]|500)$"),
        (
            "description",
            "How many at most, 1 to 500, written as text. Left out: 50. One answer holds at \
             most 5000 values, its entities times the properties of each.",
        ),
    ];
    let after = "For the next page: the `after` of the page before.";
    [
        ("after", identifier(after)),
        ("most", object(most.map(|(k, v)| (k, text(v))).into())),
    ]
}

/// Words of a card in the reader's language, else in English, else in any.
fn words<'w>(by: &'w BTreeMap<String, String>, language: &str) -> Option<&'w str> {
    let of = by.get(language).or_else(|| by.get("en"));
    of.or_else(|| by.values().next()).map(String::as_str)
}

impl<'a> Tools<'a> {
    fn card(&self, address: &str) -> Option<&'a CardWords> {
        let of = self.open.words.get(address);
        of.or_else(|| self.acts.words.get(address))
    }

    /// What people call it: its label, or its own name where it has none.
    fn label(&self, address: &'a str) -> &'a str {
        let of = self.card(address);
        let of = of.and_then(|c| words(&c.label, self.language));
        of.unwrap_or_else(|| address.rsplit('/').next().unwrap_or(address))
    }

    fn definition(&self, address: &str) -> &'a str {
        let of = self.card(address);
        let of = of.and_then(|c| words(&c.definition, self.language));
        of.unwrap_or_default()
    }

    /// Whether this is there to be asked by this reader.
    pub fn open(&self, concept: &str, what: What) -> bool {
        is_open(self.open, concept, what)
    }

    /// Whether this kind of action is one this reader may be told of; what
    /// comes of it, the write gate says.
    pub fn may_call(&self, kind: &str) -> bool {
        self.acts.kinds.contains_key(kind)
    }

    fn there(&self, address: &str, does: Does) -> bool {
        match does {
            Does::Reads(what) => self.open(address, what),
            Does::Acts => self.may_call(address),
        }
    }

    /// The tool of this name, whether the list holds it or not.
    pub fn called(&self, name: &str) -> Option<(&'a str, Does)> {
        let of = self.names.listed.get(name);
        let (address, does) = of.or_else(|| self.names.others.get(name))?;
        self.there(address, *does).then_some((address, *does))
    }

    /// Those that a list holds.
    fn all(&self) -> impl Iterator<Item = (&'a str, &'a str, Does)> + '_ {
        let all = self.names.listed.iter();
        let all = all.map(|(name, (address, does))| (name.as_str(), address.as_str(), *does));
        all.filter(|(_, address, does)| match does {
            Does::Reads(what) => self.open(address, *what),
            Does::Acts => self.acts.listed.contains(*address),
        })
    }

    fn tool(&self, name: &str, address: &'a str, does: Does) -> Tool {
        match does {
            Does::Reads(what) => self.reading(name, address, what),
            Does::Acts => self.acting(name, address),
        }
    }

    /// The list, in an order of its own that is the same each time.
    pub fn listed(&self) -> Vec<Tool> {
        let own = self.task.then(my_task).into_iter().chain(self.search());
        let own: Vec<Tool> = own.collect();
        if self.all().count() + own.len() > MOST {
            let acts = !self.acts.listed.is_empty();
            let joint = [find(), read()].into_iter();
            return joint.chain(acts.then(acts::propose)).chain(own).collect();
        }
        let all = self.all().map(|(n, a, does)| self.tool(n, a, does));
        own.into_iter().chain(all).collect()
    }

    /// Every door over HTTP for this reader: its path, the tool it is, and
    /// which part of the document it answers with. However many: finding
    /// tools, and the joint ways, are of a list that is too long.
    pub(crate) fn doors(&self) -> Vec<(String, Tool, &'static str)> {
        let search = self.search();
        let search = search.map(|tool| (format!("/api/{}", tool.name), tool, "List"));
        let all = self.all().map(|(name, address, does)| {
            let (door, answers) = match does {
                Does::Reads(what @ What::Read) => (what.word(), "One"),
                Does::Reads(what @ What::List) => (what.word(), "List"),
                Does::Reads(what @ What::Referring) => (what.word(), "Referring"),
                Does::Acts => ("action", "Outcome"),
            };
            let path = format!("/api/{door}/{address}");
            (path, self.tool(name, address, does), answers)
        });
        search.into_iter().chain(all).collect()
    }

    /// Whether the texts of a concept are searched, for this reader.
    fn searched(&self, concept: &str) -> bool {
        let mut of = self.open.concepts[concept].properties.keys();
        of.any(|p| self.open.properties.get(p).is_some_and(|p| p.searchable))
    }

    /// None, where no text is searched for this reader.
    fn search(&self) -> Option<Tool> {
        let all = self.open.concepts.keys().filter(|c| self.searched(c));
        let all: Vec<_> = all.map(|c| format!("`{c}` ({})", self.label(c))).collect();
        if all.is_empty() {
            return None;
        }
        let why = "Finds entities of one concept by the words of a text of theirs: the whole \
                   text first, then the start of a word, then a part of one. At most 25, as \
                   things are now; where there are more, ask with more of the words. To find \
                   where to begin; the rest is read by the tools of each concept.";
        let parts = vec![
            ("concept", said("The address of the concept.")),
            ("text", sought("The words, or a part of one.")),
            (
                "properties",
                addresses(
                    "Which properties to give of each, by address, beside the text that matched. \
                     Left out: the one that names it.",
                ),
            ),
        ];
        Some(Tool {
            name: SEARCH.into(),
            title: "Search".into(),
            description: format!("{why}\nConcepts with texts to search: {}.", all.join(", ")),
            input: input(parts, &["concept", "text"]),
            address: None,
            acts: false,
        })
    }

    fn reading(&self, name: &str, concept: &'a str, what: What) -> Tool {
        let c = &self.open.concepts[concept];
        let label = self.label(concept);
        let does = match what {
            What::Read => format!(
                "Reads one {label}, by its identifier: each of its properties as it holds, or \
                 why it is not shown."
            ),
            What::List => format!(
                "Lists the entities that are a {label}, as far as you may see, a page at a time."
            ),
            What::Referring => format!(
                "Finds what refers to one {label}: the entities that hold a reference to it, by \
                 each property that may, a page of each."
            ),
        };
        let title = match what {
            What::Read => format!("{label}: read one"),
            What::List => format!("{label}: list them"),
            What::Referring => format!("{label}: find what refers to one"),
        };
        let mut lines = vec![does];
        let is = self.definition(concept);
        lines.extend((!is.is_empty()).then(|| format!("{label}: {is}")));
        lines.push(format!("Its address: `{concept}`. Its properties:"));
        let of: Vec<&'a Address> = match what {
            What::Referring => {
                lines.pop();
                lines.push(format!("Its address: `{concept}`. By these properties:"));
                c.referring.iter().collect()
            }
            _ => c.properties.keys().collect(),
        };
        // Whole where one is read; by name alone where many are.
        lines.extend(of.into_iter().map(|p| self.property(p, what)));
        let entity = identifier("The identifier of the entity.");
        let of_each = "Which properties to give of each, by address.";
        let [valid, known] = times();
        let [after, most] = page();
        let (parts, required): (_, &[&str]) = match what {
            What::Read => {
                let why = "Which of its properties, by address. Left out: every one.";
                let properties = ("properties", addresses(why));
                (
                    vec![("entity", entity), properties, valid, known],
                    &["entity"],
                )
            }
            What::List => {
                let why = format!("{of_each} Left out: every one.");
                let properties = ("properties", addresses(&why));
                (vec![properties, after, most, valid, known], &[])
            }
            What::Referring => {
                let by = "By which property alone, by address; needed with `after` and `most`. \
                          Left out: by each of them.";
                let why = format!("{of_each} Left out: the one that names it.");
                let parts = vec![
                    ("entity", entity),
                    ("by", said(by)),
                    ("properties", addresses(&why)),
                    after,
                    most,
                    valid,
                    known,
                ];
                (parts, &["entity"])
            }
        };
        let mut input = input(parts, required);
        if let (What::Referring, Json::Object(parts)) = (what, &mut input) {
            // Each property has a page of its own.
            let by = || Json::List(vec![text("by")]);
            let needs = object(vec![("after", by()), ("most", by())]);
            parts.push(("dependentRequired".into(), needs));
        }
        Tool {
            name: name.into(),
            title,
            description: lines.join("\n"),
            input,
            address: Some(concept.into()),
            acts: false,
        }
    }

    /// A line of one property: how it is called, what it holds, and, where
    /// one entity is read, what it means.
    fn property(&self, address: &'a str, what: What) -> String {
        let mut line = format!("- `{address}` ({})", self.label(address));
        if let Some(of) = self.open.properties.get(address)
            && let Some(kind) = self.kind(of)
        {
            line = format!("{line}: {kind}");
        }
        let means = match what {
            What::Read => self.definition(address),
            _ => "",
        };
        if !means.is_empty() {
            line = format!("{line}. {means}");
        }
        line
    }

    fn kind(&self, p: &'a Property) -> Option<String> {
        let of = p.of.as_ref()?;
        let to = of.to.as_deref();
        let mut said = match of.kind {
            TypeKind::Text => "text".to_owned(),
            TypeKind::Number => "a number".to_owned(),
            TypeKind::YesNo => "yes or no".to_owned(),
            TypeKind::Date => "a date".to_owned(),
            TypeKind::Instant => "an instant".to_owned(),
            TypeKind::Choice if p.choices.len() > CHOICES => {
                format!("one of {} choices", p.choices.len())
            }
            TypeKind::Choice => {
                let all: Vec<_> = p.choices.iter().map(|c| format!("`{c}`")).collect();
                format!("one of {}", all.join(", "))
            }
            // Of one that is cut it is not said to what (F-91, 2).
            TypeKind::Reference => match to {
                Some(to) => format!("refers to `{to}`"),
                None => "refers to something".to_owned(),
            },
            TypeKind::Collection | TypeKind::Record | TypeKind::Range => return None,
        };
        if of.many {
            said.push_str(", several");
        }
        if p.computed {
            said.push_str(", computed");
        }
        Some(said)
    }

    /// "Find tools": the tools whose words hold these, the best first,
    /// with their schemas. **One that is closed is not found, as one that is
    /// not there** (F-82).
    pub fn found(&self, by: &Finds) -> Json {
        let words = by.words.as_deref().unwrap_or_default().to_lowercase();
        let mut words: Vec<&str> = words.split_whitespace().collect();
        // "a", "to": they are in every text, and say nothing beside others.
        let says = |w: &&str| w.chars().count() > 2;
        if words.iter().any(says) {
            words.retain(says);
        }
        let of = |address: &'a str| {
            let parts: Vec<&str> = match self.open.concepts.get(address) {
                Some(c) => c
                    .properties
                    .keys()
                    .chain(&c.referring)
                    .map(String::as_str)
                    .collect(),
                None => {
                    let kind = &self.acts.kinds[address];
                    let given = kind.given.values().filter_map(|g| g.property.as_deref());
                    let of = kind.entities.values().filter_map(|e| e.concept.as_deref());
                    given.chain(of).collect()
                }
            };
            // What it is called counts most, then what is said of it, then
            // what is said of its parts.
            let labels = self.card(address).into_iter();
            let labels = labels.flat_map(|c| c.label.values().map(String::as_str));
            let last = address.rsplit('/').next();
            let called: Vec<&str> = labels.chain(last).collect();
            let called = called.join("\n").to_lowercase();
            let own = self.says(std::iter::once(address));
            let parts = self.says(parts.into_iter());
            let worth = words.iter().map(|w| match w {
                w if called.contains(w) => 5,
                w if own.contains(w) => 3,
                w if parts.contains(w) => 1,
                _ => 0,
            });
            worth.sum::<usize>()
        };
        let mut worth: BTreeMap<&str, usize> = BTreeMap::new();
        let mut all: Vec<_> = self
            .all()
            .map(|(name, address, does)| {
                let worth = *worth.entry(address).or_insert_with(|| of(address));
                (usize::MAX - worth, name, address, does)
            })
            .filter(|(worth, ..)| words.is_empty() || *worth != usize::MAX)
            .collect();
        all.sort();
        let from = match &by.after {
            None => 0,
            Some(after) => {
                let at = all.iter().position(|(_, name, ..)| name == after);
                at.map_or(all.len(), |n| n + 1)
            }
        };
        let rest = &all[from..];
        let page = &rest[..rest.len().min(FOUND)];
        let tools = page.iter().map(|(_, name, address, does)| {
            let t = self.tool(name, address, *does);
            object(vec![
                ("name", text(t.name)),
                ("address", text(*address)),
                ("what", text(does.word())),
                ("title", text(t.title)),
                ("description", text(t.description)),
                ("input", t.input),
            ])
        });
        let more = rest.len() > page.len();
        let mut told = vec![
            ("scope", crate::reading::scope()),
            ("tools", Json::List(tools.collect())),
            ("more", Json::YesNo(more)),
        ];
        let last = page.last().filter(|_| more);
        told.extend(last.map(|(_, name, ..)| ("after", text(*name))));
        object(told)
    }

    /// Every word that is said of these, in every language, to be looked in.
    fn says<'n>(&self, of: impl Iterator<Item = &'n str>) -> String {
        let mut all = String::new();
        for address in of {
            all.push_str(address);
            all.push('\n');
            let card = self.card(address).into_iter();
            for said in card.flat_map(|c| c.label.values().chain(c.definition.values())) {
                all.push_str(said);
                all.push('\n');
            }
        }
        all.to_lowercase()
    }
}

/// What "find tools" is asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Finds {
    pub words: Option<String>,
    /// The name of the last one of the page before.
    pub after: Option<String>,
}

fn my_task() -> Tool {
    Tool {
        name: MY_TASK.into(),
        title: "My task".into(),
        description: "Tells the task you work under: for which person, until when, and what you \
                      may do in it. It is taken from your login, so nothing is given. Ask it \
                      first."
            .into(),
        input: input(Vec::new(), &[]),
        address: None,
        acts: false,
    }
}

fn find() -> Tool {
    let words = "What to look for: words of what is to be read or done, as people call it. Left \
                 out: every tool.";
    let after = "For the next page: the `after` of the page before.";
    let parts = vec![("words", sought(words)), ("after", said(after))];
    Tool {
        name: FIND.into(),
        title: "Find tools".into(),
        description: "Finds the tools for reading and for proposing actions: too many to be \
                      listed here. Each is told with what it does and the schema of what it is \
                      given. Call it by its own name; or, by its `address`, through the tool \
                      `propose` where its `what` is `propose`, and through `read` where it is \
                      another."
            .into(),
        input: input(parts, &[]),
        address: None,
        acts: false,
    }
}

fn read() -> Tool {
    let what = object(vec![
        ("type", text("string")),
        (
            "enum",
            Json::List(What::ALL.iter().map(|w| text(w.word())).collect()),
        ),
        (
            "description",
            text(
                "`read`: one entity. `list`: the entities of the concept. `referring`: what \
                 refers to one.",
            ),
        ),
    ]);
    let with = object(vec![
        ("type", text("object")),
        (
            "description",
            text("What that tool is given, by the schema \"find-tools\" tells of it."),
        ),
    ]);
    let parts = vec![
        ("address", said("The address of the concept.")),
        ("what", what),
        ("with", with),
    ];
    Tool {
        name: READ.into(),
        title: "Read".into(),
        description: "Reads by any tool that \"find-tools\" finds, which it names by its \
                      `address` and its `what`: the same reading, with the same answer."
            .into(),
        input: input(parts, &["address", "what"]),
        address: None,
        acts: false,
    }
}

#[cfg(test)]
mod tests;
