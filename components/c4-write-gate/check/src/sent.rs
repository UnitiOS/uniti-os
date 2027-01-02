//! What a writer sends (D-93, D-196): who acts is given by the caller, from
//! the login; never the recorded time, the place in the order, or the
//! version used.

use std::collections::BTreeMap;

use kernel::{Fact, FactKind, Fingerprint, Id, Time, Value};
use model_store::door_1::SetFingerprint;
use model_store::door_7;

use shared::canonical;
use shared::json::Json;

use crate::state::held;

/// One action to record.
#[derive(Clone, Debug)]
pub struct Sent {
    pub actor: Id,
    /// The task of an agent, from its login: never from what it writes.
    pub task: Option<Id>,
    pub approver: Option<Id>,
    /// Where the facts come from (FACT-19): a label.
    pub source: String,
    /// One per action, unique per actor: sent again, it gives the first
    /// result (D-28, D-97).
    pub request_key: Option<String>,
    /// The action in human words (FACT-22).
    pub name: Option<String>,
    pub reason: Option<String>,
    pub confidence: Option<String>,
    pub authority: Option<String>,
    pub attachments: Vec<Fingerprint>,
    pub content: Content,
}

/// The form a fingerprint is written in: a new one, whenever [`Sent`] or its
/// writing below changes.
const FORM: &str = "1/";

impl Sent {
    /// The fingerprint of **what the writer sent** (D-97, rule c; F-38): every
    /// part of it, as it was sent, but who and under which key; never what
    /// the gate fills in. **For whom an agent works is a part of it**,
    /// `person`: one agent works for several people, and what it sent for
    /// one is never the answer to another; under a new task for the same
    /// one, it is (F-62, 8). It names the form it is written in, so that one of
    /// another form is never taken for other content.
    pub(crate) fn fingerprint(&self, person: Option<&Id>) -> String {
        let id = |i: &Id| text(i.as_str());
        let files = self.attachments.iter().map(|f| text(f.as_str())).collect();
        let of = canonical::fingerprint(&object([
            ("for", person.map(id)),
            ("approver", self.approver.as_ref().map(id)),
            ("source", Some(text(&self.source))),
            ("name", self.name.as_ref().map(text)),
            ("reason", self.reason.as_ref().map(text)),
            ("confidence", self.confidence.as_ref().map(text)),
            ("authority", self.authority.as_ref().map(text)),
            ("attachments", Some(Json::List(files))),
            match &self.content {
                Content::Call(call) => ("call", Some(call.json())),
                Content::Facts(all) => {
                    let all = all.iter().map(Given::json).collect();
                    ("facts", Some(Json::List(all)))
                }
                Content::Propose(p) => ("propose", Some(p.json())),
            },
        ]));
        format!("{FORM}{of}")
    }

    /// Whether what was sent before, by its fingerprint, was something else.
    pub(crate) fn is_other(&self, before: &str, person: Option<&Id>) -> bool {
        before.starts_with(FORM) && before != self.fingerprint(person)
    }
}

fn text(s: impl Into<String>) -> Json {
    Json::Text(s.into())
}

fn object<const N: usize>(parts: [(&str, Option<Json>); N]) -> Json {
    let there = parts
        .into_iter()
        .filter_map(|(k, v)| Some((k.to_owned(), v?)));
    Json::Object(there.collect())
}

fn value(v: &Value) -> Json {
    match v {
        Value::Text { text: t, lang } => object([
            ("text", Some(text(t))),
            ("language", lang.as_ref().map(text)),
        ]),
        Value::Number { number, unit } => {
            let unit = unit.as_ref().map(text);
            object([("number", Some(text(number))), ("unit", unit)])
        }
        Value::YesNo(x) => object([("yes_no", Some(Json::YesNo(*x)))]),
        Value::Date(s) => object([("date", Some(text(s)))]),
        Value::Instant(s) => object([("instant", Some(text(s)))]),
        Value::Choice(c) => object([("choice", Some(text(c)))]),
        Value::Reference(id) => object([("reference", Some(text(id.as_str())))]),
    }
}

#[derive(Clone, Debug)]
pub enum Content {
    /// A call of a kind of action (D-71).
    Call(Call),
    /// Facts as written: the general door (D-196).
    Facts(Vec<Given>),
    /// An action for a person to approve (F-11).
    Propose(Box<Proposes>),
}

/// What an agent proposes: a call, with the words that would go with it.
#[derive(Clone, Debug, Default)]
pub struct Proposes {
    pub call: Call,
    pub name: Option<String>,
    pub reason: Option<String>,
    pub attachments: Vec<Fingerprint>,
    /// Left out, the person the agent works for.
    pub approver: Option<Id>,
}

impl Proposes {
    fn json(&self) -> Json {
        let files = self.attachments.iter().map(|f| text(f.as_str())).collect();
        object([
            ("call", Some(self.call.json())),
            ("name", self.name.as_ref().map(text)),
            ("reason", self.reason.as_ref().map(text)),
            ("attachments", Some(Json::List(files))),
            ("approver", self.approver.as_ref().map(|a| text(a.as_str()))),
        ])
    }
}

/// A call of a kind of action: *which* facts it records follows from its
/// declaration and what is in force (D-159).
#[derive(Clone, Debug, Default)]
pub struct Call {
    /// The address of the kind.
    pub kind: String,
    /// One for the whole call; left out, it is the recorded time (D-196).
    pub valid: Option<Time>,
    /// By the name of the entity in the kind's declaration.
    pub entities: BTreeMap<String, Vec<One>>,
}

impl Call {
    fn json(&self) -> Json {
        let of = |all: &Vec<One>| Json::List(all.iter().map(One::json).collect());
        let entities = self.entities.iter().map(|(k, all)| (k.clone(), of(all)));
        object([
            ("kind", Some(text(&self.kind))),
            ("valid", self.valid.as_ref().map(|t| text(t.as_str()))),
            ("entities", Some(Json::Object(entities.collect()))),
        ])
    }
}

/// One entity of a call.
#[derive(Clone, Debug, Default)]
pub struct One {
    /// Left out for a new one, the gate makes it.
    pub id: Option<Id>,
    /// Of one that may be found or created: it is created.
    pub new: bool,
    /// A concept below the declared one, where the kind allows it.
    pub concept: Option<String>,
    /// The one it belongs to, where those repeat.
    pub within: Option<Id>,
    /// By the name of the part.
    pub given: BTreeMap<String, Part>,
}

impl One {
    fn json(&self) -> Json {
        let part = |p: &Part| match p {
            Part::Value(v) => object([("value", Some(value(v)))]),
            Part::List(all) => {
                object([("list", Some(Json::List(all.iter().map(value).collect())))])
            }
            Part::Of(property, v) => object([
                ("property", Some(text(property))),
                ("value", v.as_ref().map(value)),
            ]),
        };
        let given = self.given.iter().map(|(k, p)| (k.clone(), part(p)));
        object([
            ("id", self.id.as_ref().map(|i| text(i.as_str()))),
            ("new", self.new.then_some(Json::YesNo(true))),
            ("concept", self.concept.as_ref().map(text)),
            ("within", self.within.as_ref().map(|i| text(i.as_str()))),
            ("given", Some(Json::Object(given.collect()))),
        ])
    }
}

#[derive(Clone, Debug)]
pub enum Part {
    Value(Value),
    /// For a part with `many`.
    List(Vec<Value>),
    /// For a part whose property the caller names (D-85); no value where one
    /// in force is retracted.
    Of(String, Option<Value>),
}

/// A fact as written.
#[derive(Clone, Debug)]
pub struct Given {
    pub entity: Id,
    pub property: String,
    pub value: Option<Value>,
    /// Left out, it is the recorded time (D-196).
    pub valid: Option<Time>,
    pub kind: FactKind,
    pub target: Option<Id>,
}

impl Given {
    pub fn statement(entity: &Id, property: &str, value: Value) -> Given {
        Given {
            entity: entity.clone(),
            property: property.to_owned(),
            value: Some(value),
            valid: None,
            kind: FactKind::Statement,
            target: None,
        }
    }

    /// A value as a module writes it; `None` for one that a fact does not
    /// hold so: an entity or a concept by its name.
    pub fn written(entity: &Id, property: &str, value: &door_7::Value) -> Option<Given> {
        held(value).map(|v| Given::statement(entity, property, v))
    }

    fn json(&self) -> Json {
        object([
            ("entity", Some(text(self.entity.as_str()))),
            ("property", Some(text(&self.property))),
            ("value", self.value.as_ref().map(value)),
            ("valid", self.valid.as_ref().map(|t| text(t.as_str()))),
            ("kind", Some(text(self.kind.name()))),
            ("target", self.target.as_ref().map(|t| text(t.as_str()))),
        ])
    }

    pub(crate) fn fact(&self, id: Id, valid: &Time) -> Fact {
        Fact {
            id,
            entity: self.entity.clone(),
            property: self.property.clone(),
            value: self.value.clone(),
            valid: self.valid.clone().unwrap_or_else(|| valid.clone()),
            kind: self.kind,
            target: self.target.clone(),
            version: String::new(),
        }
    }
}

/// Who submits it: some kinds of action come only from one of them.
#[derive(Clone, Debug)]
pub enum By {
    /// The doors in, for anyone who acts.
    Doors,
    /// Identity, for an act confirmed on the system's own pages (F-26).
    Identity,
    /// The module lifecycle, for the first action of a kernel (D-41, D-163):
    /// checked with the set it installs; its actor may be created in it. The
    /// facts beside the call are the lifecycle's own: the installation, and
    /// the defaults of settings.
    Birth {
        set: SetFingerprint,
        beside: Vec<Given>,
    },
    /// The module lifecycle, for an installation after the birth (D-23,
    /// B-38): the two facts of what is installed and nothing else, by a
    /// person who may install. That what is installed changes by nothing
    /// else is a rule of the modules; this is that one way.
    Install,
    /// The module lifecycle's runner of examples, for the action of an
    /// example as it is written (F-69): **only in an example kernel**, by the
    /// kernel's own state. What it states here is what a rule reads of the
    /// action; the task is in [`Sent`].
    Example {
        /// The kind that facts written out are recorded under, each held
        /// against it. A call names its own.
        kind: Option<String>,
        on_behalf_of: Option<Id>,
    },
}
