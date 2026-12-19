//! What a writer sends (D-93, D-196): who acts is given by the caller, from
//! the login; never the recorded time, the place in the order, or the
//! version used.

use std::collections::BTreeMap;

use kernel::{Fact, FactKind, Fingerprint, Id, Time, Value};
use model_store::door_1::SetFingerprint;
use model_store::door_7;

use crate::state::held;

/// One action to record.
#[derive(Clone, Debug)]
pub struct Sent {
    pub actor: Id,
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

#[derive(Clone, Debug)]
pub enum Content {
    /// A call of a kind of action (D-71).
    Call(Call),
    /// Facts as written: the general door (D-196).
    Facts(Vec<Given>),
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
}
