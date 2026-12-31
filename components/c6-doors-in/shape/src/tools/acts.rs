//! **The kinds of action, for one reader** (D-71, D-196, D-200): the call of
//! the module text, written as a schema. To an agent each is a proposal, which
//! its person approves (F-62); its answer holds the link to where (F-85).
//!
//! **Which are told of rests on the read gate's word alone** (C12, door 2):
//! one that names a concept or a property closed to the reader is as one that
//! is not there. A property that is personal is closed to an agent and open
//! to its person: it is told of where a new entity is given it, for an agent
//! may propose one (F-71), and never what its value is.
//!
//! **The list is clarity, not the guard** (C6, MCP tools, point 2): one that
//! is told of nowhere in the list, for an agent never may do it or it would
//! always be refused, is judged by the write gate when it is called.

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use model_store::door_22::{Address, CardWords, Property, Schema, TypeKind};
use model_store::door_23::{Entity, EntityIs, Given, Kind, Kinds};
use shared::json::Json;

use super::{CHOICES, Tools, identifier, input, object, said, text};
use crate::envelope::number;
use crate::mcp::Tool;

/// The kinds of action one reader may be told of.
#[derive(Clone, Debug, Default)]
pub struct Acts {
    /// All of them, each with what it can be given.
    pub(super) kinds: BTreeMap<Address, Kind>,
    /// Those that stand in a list.
    pub(super) listed: BTreeSet<Address>,
    pub(super) properties: BTreeMap<Address, Property>,
    pub(super) words: BTreeMap<Address, CardWords>,
}

/// Whether there is such a property to read of an entity of this concept, or
/// of one below it.
fn has(schema: &Schema, concept: Option<&Address>, property: &Address) -> bool {
    let of = schema.concepts.values();
    let mut of = of.filter(|c| concept.is_none_or(|a| c.above.contains(a)));
    of.any(|c| c.properties.contains_key(property))
}

impl Acts {
    /// `open`: what the read gate opens to the reader; `person`: to the one an
    /// agent works for. `never`: kinds that stand in no list of this reader's.
    pub fn of(all: Kinds, (open, person): (&Schema, Option<&Schema>), never: &[&str]) -> Acts {
        let mut out = Acts::default();
        let personal = |p: &Address, concept: Option<&Address>| {
            let of = person.filter(|s| has(s, concept, p));
            of.filter(|s| {
                s.properties
                    .get(p)
                    .is_some_and(|p| p.personal == Some(true))
            })
        };
        for (address, mut kind) in all.kinds {
            let concept = |g: &Given| {
                let of = g.entity.as_ref().and_then(|e| kind.entities.get(e));
                of.and_then(|e| e.concept.clone())
            };
            let told = |g: &Given| {
                let Some(p) = &g.property else { return true };
                has(open, concept(g).as_ref(), p) || personal(p, concept(g).as_ref()).is_some()
            };
            let there = |e: &Entity| {
                let of = e.concept.as_ref();
                of.is_none_or(|c| open.concepts.contains_key(c))
            };
            if !kind.entities.values().all(there) || !kind.given.values().all(told) {
                continue;
            }
            // Of an entity that is there already, an agent proposes no change
            // of what is personal: it would always be refused (F-71).
            let refused = |g: &Given| {
                let of = g.entity.as_ref().and_then(|e| kind.entities.get(e));
                let there = of.is_some_and(|e| e.is == Some(EntityIs::Existing));
                let closed = |p| !has(open, concept(g).as_ref(), p);
                there && g.property.as_ref().is_some_and(closed)
            };
            let refused: Vec<String> = kind
                .given
                .iter()
                .filter(|(_, g)| refused(g))
                .map(|(n, _)| n.clone())
                .collect();
            let needed = refused.iter().any(|n| kind.given[n].required);
            let nothing = !refused.is_empty() && refused.len() == kind.given.len();
            if !needed && !nothing && !never.contains(&address.as_str()) {
                out.listed.insert(address.clone());
            }
            kind.given.retain(|n, _| !refused.contains(n));

            for g in kind.given.values() {
                let Some(p) = &g.property else { continue };
                let from = open.properties.get(p).map(|of| (open, of));
                let person = person.and_then(|s| Some((s, s.properties.get(p)?)));
                let Some((from, of)) = from.or(person) else {
                    continue;
                };
                let mut of = of.clone();
                if let Some(of) = of.of.as_mut().filter(|t| t.kind == TypeKind::Reference) {
                    // As a reading of it says (F-91, 2).
                    of.to = of.to.take().filter(|a| open.concepts.contains_key(a));
                }
                for a in of.choices.iter().chain([p]) {
                    let words = from.words.get(a).cloned();
                    out.words.extend(words.map(|w| (a.clone(), w)));
                }
                out.properties.insert(p.clone(), of);
            }
            let words = all.words.get(&address).cloned();
            out.words.extend(words.map(|w| (address.clone(), w)));
            out.kinds.insert(address, kind);
        }
        out
    }
}

/// A part, with what it is for.
fn means(mut of: Json, why: String) -> Json {
    if let Json::Object(parts) = &mut of {
        parts.retain(|(k, _)| k != "description");
        parts.push(("description".into(), text(why)));
    }
    of
}

/// A list of these.
fn many(of: Json, least: bool, most: Option<usize>) -> Vec<(&'static str, Json)> {
    let mut parts = vec![("type", text("array")), ("items", of)];
    parts.extend(least.then(|| ("minItems", number(1))));
    parts.extend(most.map(|n| ("maxItems", number(n))));
    parts
}

fn any_value() -> Json {
    let why = "A value, as an object of one kind: `text`, `number` with its `unit`, `yes_no`, \
               `date`, `instant`, `choice` by its address, or `entity` by its identifier; as a \
               reading tells it.";
    object(vec![("type", text("object")), ("description", text(why))])
}

/// What a call needs whatever its kind.
fn key() -> Json {
    identifier(
        "A new random UUID (version 4) of this action alone. Sent again with the same content, \
         it gives the first answer again, and nothing is done twice.",
    )
}

impl<'a> Tools<'a> {
    /// A value of this property, as a call writes it.
    fn value(&self, p: &'a Property) -> Json {
        let Some(of) = &p.of else { return any_value() };
        let one = |kind: &str, of: Json| input(vec![(kind, of)], &[kind]);
        let written =
            |format: &str| object(vec![("type", text("string")), ("format", text(format))]);
        match of.kind {
            TypeKind::Text => {
                let lang = said("The language it is in, as `en`. Left out where it is in none.");
                let of = object(vec![("type", text("string"))]);
                input(vec![("text", of), ("lang", lang)], &["text"])
            }
            TypeKind::Number => {
                let digits = said("Its digits, written as text: `1500.50`.");
                let mut parts = vec![("number", digits)];
                let code = object(vec![("type", text("string"))]);
                let unit = object(vec![
                    ("type", text("object")),
                    ("additionalProperties", code),
                    (
                        "description",
                        text("Its unit, each code with its power: `{\"IDR\": \"1\"}`."),
                    ),
                ]);
                parts.extend(of.quantity.is_some().then_some(("unit", unit)));
                input(parts, &["number"])
            }
            TypeKind::YesNo => one("yes_no", object(vec![("type", text("boolean"))])),
            TypeKind::Date => one("date", written("date")),
            TypeKind::Instant => one("instant", written("date-time")),
            TypeKind::Choice if p.choices.len() > CHOICES => {
                let why = format!("The address of one of {} choices.", p.choices.len());
                one("choice", said(&why))
            }
            TypeKind::Choice => {
                let all = p.choices.iter().map(text_of).collect();
                let of = vec![("type", text("string")), ("enum", Json::List(all))];
                one("choice", object(of))
            }
            TypeKind::Reference => {
                let why = match &of.to {
                    Some(to) => format!("The identifier of a {}, of `{to}`.", self.label(to)),
                    None => "The identifier of an entity.".to_owned(),
                };
                one("entity", identifier(&why))
            }
            TypeKind::Collection | TypeKind::Record | TypeKind::Range => any_value(),
        }
    }

    fn part(&self, g: &'a Given) -> Json {
        let reason = if g.repairs { " Give a `reason`." } else { "" };
        let Some(address) = &g.property else {
            let why = format!("The property meant, by its address, and its value.{reason}");
            let property = said("The address of the property.");
            let of = input(
                vec![("property", property), ("value", any_value())],
                &["property"],
            );
            return means(of, why);
        };
        let Some(p) = self.acts.properties.get(address) else {
            return any_value();
        };
        let mut why = format!("{} (`{address}`).", self.label(address));
        let is = self.definition(address);
        if !is.is_empty() {
            why = format!("{why} {is}");
        }
        if g.when_new {
            why.push_str(" Only for one that is new.");
        }
        why.push_str(reason);
        let of = self.value(p);
        means(
            if g.many {
                object(many(of, false, None))
            } else {
                of
            },
            why,
        )
    }

    /// An entity of the call: a list, of one where it does not repeat.
    fn entity(&self, name: &str, of: &'a Entity, kind: &'a Kind) -> Json {
        let label = of
            .concept
            .as_deref()
            .map_or("entity of any concept", |c| self.label(c));
        let mut parts = Vec::new();
        let mut required = Vec::new();
        let id = |why: &str| ("id", identifier(why));
        let why = match of.is {
            Some(EntityIs::New) => {
                // To be named by another part of the same call.
                if kind.entities.len() > 1 {
                    let why =
                        "A new random UUID, only to refer to this one elsewhere in this action.";
                    parts.push(id(why));
                }
                format!("A new {label}, made by this action.")
            }
            Some(EntityIs::ExistingOrNew) => {
                parts.push(id("The identifier of one that is there."));
                let new = "`true` for one made by this action, instead of its identifier.";
                let new = vec![("type", text("boolean")), ("description", text(new))];
                parts.push(("new", object(new)));
                format!("A {label} that is there, or a new one.")
            }
            _ => {
                parts.push(id("Its identifier."));
                required.push("id");
                format!("The {label} this is about.")
            }
        };
        if of.narrower {
            parts.push((
                "concept",
                said("The address of a concept below it, for a new one."),
            ));
        }
        if let Some(outer) = &of.within {
            let why = format!("The identifier of the `{outer}` it belongs to.");
            parts.push(("within", identifier(&why)));
            required.push("within");
        }
        let given = kind.given.iter();
        let given: Vec<_> = given
            .filter(|(_, g)| g.entity.as_deref() == Some(name))
            .collect();
        let needed = |g: &Given| g.required && (!g.when_new || of.is == Some(EntityIs::New));
        let all: Vec<&str> = given
            .iter()
            .filter(|(_, g)| needed(g))
            .map(|(n, _)| n.as_str())
            .collect();
        if !given.is_empty() {
            let given = given
                .iter()
                .map(|(n, g)| (n.as_str(), self.part(g)))
                .collect();
            parts.push(("given", input(given, &all)));
            required.extend((!all.is_empty()).then_some("given"));
        }
        let most = (!of.repeats).then_some(1);
        let of = many(input(parts, &required), !of.repeats, most);
        means(object(of), why)
    }

    /// What a call of this kind is written as (D-196, point 1).
    fn call(&self, kind: &'a Kind) -> Json {
        let all = kind.entities.iter();
        let entities = all
            .map(|(n, e)| (n.as_str(), self.entity(n, e, kind)))
            .collect();
        let needed = |(name, e): &(&'a String, &'a Entity)| {
            let mut given = kind.given.values();
            let given = given.any(|g| g.entity.as_ref() == Some(*name) && g.required);
            !e.repeats && (e.is != Some(EntityIs::New) || given)
        };
        let needed: Vec<&str> = kind
            .entities
            .iter()
            .filter(needed)
            .map(|(n, _)| n.as_str())
            .collect();
        let reason = kind.reason_required || kind.given.values().any(|g| g.repairs && g.required);
        let why = match self.task {
            true => "Why, in your words: your person reads it before they approve.",
            false => "Why this is done.",
        };
        let valid = "From when it holds: a date, or an instant with its offset. Left out: from \
                     when it is recorded.";
        let mut required = vec!["request_key"];
        required.extend((!needed.is_empty()).then_some("entities"));
        required.extend(reason.then_some("reason"));
        let parts = vec![
            ("request_key", key()),
            ("entities", input(entities, &needed)),
            ("reason", said(why)),
            ("valid", said(valid)),
        ];
        input(parts, &required)
    }

    /// A kind of action, as a tool of its own.
    pub(crate) fn acting(&self, name: &str, address: &'a str) -> Tool {
        let kind = &self.acts.kinds[address];
        let label = self.label(address);
        let does = match self.task {
            true => format!(
                "Proposes this action: {label}. Nothing of it is recorded until your person \
                 approves it, on the system's own page: the answer holds the link to that page, \
                 which you give them."
            ),
            false => format!("Records this action: {label}."),
        };
        let mut lines = vec![does];
        let is = self.definition(address);
        lines.extend((!is.is_empty()).then(|| is.to_owned()));
        lines.push(format!("Its address: `{address}`."));
        let title = match self.task {
            true => format!("{label}: propose it"),
            false => label.to_owned(),
        };
        Tool {
            name: name.into(),
            title,
            description: lines.join("\n"),
            input: self.call(kind),
            address: Some(address.into()),
            acts: true,
        }
    }
}

fn text_of(of: &Address) -> Json {
    text(of.as_str())
}

/// The joint way to propose, where the list would be too long.
pub(super) fn propose() -> Tool {
    let with = "What that tool is given, by the schema \"find-tools\" tells of it.";
    let with = object(vec![("type", text("object")), ("description", text(with))]);
    let parts = vec![
        ("address", said("The address of the kind of action.")),
        ("with", with),
    ];
    Tool {
        name: super::PROPOSE.into(),
        title: "Propose an action".into(),
        description: "Proposes an action of any kind that \"find-tools\" finds, which it names by \
                      its `address`. Nothing of it is recorded until your person approves it, on \
                      the system's own page: the answer holds the link to that page, which you \
                      give them."
            .into(),
        input: input(parts, &["address", "with"]),
        address: None,
        acts: true,
    }
}
