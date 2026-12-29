//! **The entities of an example**, by the local names it gives them: each an
//! identifier, in the order of the names (PROOF-31), so that what hangs on
//! the order of identifiers comes out the same at every run.

use std::collections::{BTreeMap, BTreeSet};

use kernel::{Id, Value as Held};
use model_store::door_42::{Called, Example, Given, Outcome, Value};
use write_gate::{Fault, door_1};

pub struct Names(BTreeMap<String, Id>);

impl Names {
    /// Every name the example writes, also of an entity its call creates.
    pub fn of(e: &Example) -> Result<Names, Fault> {
        let names = written(e);
        let new = names.iter().map(|_| door_1::identifier());
        let mut ids = new.collect::<Result<Vec<Id>, Fault>>()?;
        ids.sort();
        let names = names.into_iter().map(str::to_owned);
        Ok(Names(names.zip(ids).collect()))
    }

    pub fn all(&self) -> &BTreeMap<String, Id> {
        &self.0
    }

    /// `None` for a name the example does not write.
    pub fn id(&self, name: &str) -> Option<&Id> {
        self.0.get(name)
    }

    /// A value as a fact holds it: an entity by its identifier, a concept or
    /// a choice by its address.
    pub fn held(&self, value: &Value) -> Option<Held> {
        match value {
            Value::Entity(name) => self.id(name).cloned().map(Held::Reference),
            Value::Concept(c) => Some(Held::Choice(c.clone())),
            // How a module writes any other is the write gate's to read; it
            // asks for an entity and a property, which it does not look at.
            v => door_1::Given::written(self.0.values().next()?, "", v)?.value,
        }
    }
}

fn written(e: &Example) -> BTreeSet<&str> {
    let mut names: BTreeSet<&str> = BTreeSet::new();
    let mut values: Vec<&Value> = Vec::new();
    let action = e.action.as_ref();
    for f in e.facts.iter().chain(action.iter().flat_map(|a| &a.facts)) {
        names.insert(&f.entity);
        values.extend(&f.value);
    }
    if let Some(a) = action {
        let who = [&a.actor, &a.approver, &a.task, &a.on_behalf_of];
        names.extend(who.into_iter().flatten().map(String::as_str));
        names.extend(a.rejected_by.iter().filter_map(|by| by.1.as_deref()));
    }
    if let Some(c) = &e.call {
        let who = [&c.actor, &c.approver, &c.task, &c.on_behalf_of];
        names.extend(who.into_iter().flatten().map(String::as_str));
        for Called {
            id, given, within, ..
        } in c.entities.values().flatten()
        {
            names.extend([id, within].into_iter().flatten().map(String::as_str));
            for given in given.values() {
                match given {
                    Given::One(v) | Given::Named { value: v, .. } => values.push(v),
                    Given::Many(of) => values.extend(of),
                }
            }
        }
        match &c.result {
            Outcome::RejectedBy(by) => names.extend(by.1.as_deref()),
            Outcome::Recorded(facts) => {
                names.extend(facts.iter().map(|f| f.entity.as_str()));
                values.extend(facts.iter().filter_map(|f| f.value.as_ref()));
            }
        }
    }
    names.extend(e.questions.iter().map(|q| q.entity.as_str()));
    if let Some(s) = &e.sees {
        names.insert(&s.reader);
        names.extend(s.on_behalf_of.as_deref());
        names.extend(s.questions.iter().map(|q| q.entity.as_str()));
    }
    for v in values {
        if let Value::Entity(name) = v {
            names.insert(name);
        }
    }
    names
}
