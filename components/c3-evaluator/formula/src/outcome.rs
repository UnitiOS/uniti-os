//! **What came of the action of an example, compared with what it expects**
//! (door 6; D-108, D-365): the facts it recorded, at the level of meaning, or
//! what rejected it (PROOF-32).
//!
//! | A fact | Its meaning |
//! |---|---|
//! | A statement, or a replacement, of a property with one value | Its value, with no mark |
//! | A statement of a property with many values | `added`: its value |
//! | An ending, a retraction | `ended`, `retracted`: of a property with many values, the value of the fact it touches; of one with one value, none (D-137) |
//! | A correction | `corrected`: its new value |
//!
//! The type of an entity has no mark where it is stated: it holds many values
//! by the standard, and an example writes it as a plain value.

use std::collections::BTreeMap;
use std::rc::Rc;

use kernel::{AsOf, Fact, FactKind, Id, Kernel, door_2, door_6};
use model_store::door_14::{Node, Plans, Value as Written};
use model_store::door_16::{Mark, RecordedFact, RejectedBy};

use crate::ask::{expected, same, time, zone};
use crate::card::one;
use crate::compute::{Env, Evaluator};
use crate::facts::{Facts, TYPE, read};
use crate::value::{Fault, Stop, Value};

/// A fact an action recorded, at the level of meaning.
#[derive(Clone, Debug, PartialEq)]
pub struct Meant {
    pub entity: Id,
    pub property: String,
    pub value: Option<Value>,
    pub mark: Option<Mark>,
}

/// Where what was recorded is not what the example expects: nothing in either
/// where it is exactly that.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Differs {
    /// Expected, and not recorded.
    pub missing: Vec<RecordedFact>,
    /// Recorded, and not expected.
    pub beyond: Vec<Meant>,
}

impl Differs {
    pub fn nothing(&self) -> bool {
        self.missing.is_empty() && self.beyond.is_empty()
    }
}

/// The facts of the action at `position`, compared exactly with those
/// expected: no more and no fewer, whatever their order. What an action only
/// proposes, it does not record.
///
/// **What it cannot see**, since an example does not write it: a fact recorded
/// at another valid time than the call's; and one that touches another fact
/// than it should, where both hold the same value.
pub fn recorded(
    kernel: &Kernel,
    plans: &Plans,
    position: u64,
    wanted: &[RecordedFact],
    names: &BTreeMap<String, Id>,
) -> Result<Differs, Fault> {
    let found = door_6::changes(kernel, position, 1).map_err(fault)?;
    let Some((_, action)) = found.into_iter().find(|(n, _)| *n == position) else {
        return Err(Fault::Wrong(format!("no action is at position {position}")));
    };
    let mut beyond = Vec::with_capacity(action.facts.len());
    for f in &action.facts {
        beyond.push(meant(kernel, plans, f)?);
    }
    let zone = zone(kernel)?;
    let facts = Facts::new(kernel, AsOf::Position(position), None, zone);
    let written: Vec<Option<Node>> = wanted.iter().map(|w| w.value.as_ref().map(node)).collect();
    let mut evaluator = Evaluator::new(plans, Rc::new(facts), zone);
    evaluator.names = Some(names);
    let env = Env::at(time(&action.recorded)?, false);
    let mut missing = Vec::new();
    for (w, node) in wanted.iter().zip(&written) {
        let entity = names.get(&w.entity);
        let value = match node {
            None => None,
            Some(n) => Some(expected(&evaluator, &env, n)?),
        };
        let is = |m: &Meant| {
            Some(&m.entity) == entity
                && m.property == w.property
                && m.mark == w.mark
                && match (&value, &m.value) {
                    (None, None) => true,
                    (Some(a), Some(b)) => same(a, b, zone),
                    _ => false,
                }
        };
        match beyond.iter().position(is) {
            Some(n) => drop(beyond.remove(n)),
            None => missing.push(w.clone()),
        }
    }
    Ok(Differs { missing, beyond })
}

/// A concept, which no formula has as a value, as a fact states a type.
fn node(value: &Written) -> Node {
    match value {
        Written::Concept(c) => Node::Choice(c.clone()),
        v => Node::Value(v.clone()),
    }
}

fn meant(kernel: &Kernel, plans: &Plans, f: &Fact) -> Result<Meant, Fault> {
    let of_type = f.property == TYPE;
    let many = match plans.properties.get(&f.property) {
        Some(p) => p.many,
        None if of_type => true,
        None => return Err(Fault::Wrong(format!("{} is not of the set", f.property))),
    };
    let mark = match f.kind {
        FactKind::Statement if many && !of_type => Some(Mark::Added),
        FactKind::Statement | FactKind::Replacement => None,
        FactKind::Ending => Some(Mark::Ended),
        FactKind::Correction => Some(Mark::Corrected),
        FactKind::Retraction => Some(Mark::Retracted),
        FactKind::Redaction => {
            return Err(Fault::Wrong("no example says what is redacted".into()));
        }
    };
    let touched = match (mark, &f.target) {
        (Some(Mark::Ended | Mark::Retracted), Some(target)) if many => {
            let found = door_2::facts(kernel, std::slice::from_ref(target)).map_err(fault)?;
            found.into_iter().next().flatten().map(|h| h.fact)
        }
        _ => None,
    };
    let value = f
        .value
        .as_ref()
        .or(touched.as_ref().and_then(|t| t.value.as_ref()));
    Ok(Meant {
        entity: f.entity.clone(),
        property: f.property.clone(),
        value: value.map(read).transpose().map_err(stated)?,
        mark,
    })
}

/// Why this value is not of the card of its recorded property; `None` where
/// it is. A starting fact of an example enters unchecked (F-67).
pub fn misfit(
    plans: &Plans,
    property: &str,
    value: &kernel::Value,
) -> Result<Option<String>, Fault> {
    let Some(of) = plans.properties.get(property) else {
        return Err(Fault::Wrong(format!("{property} is not of the set")));
    };
    match read(value).and_then(|v| one(property, of, v, true)) {
        Ok(_) => Ok(None),
        Err(Stop::Reason { detail, .. }) => Ok(Some(detail)),
        Err(Stop::Fault(f)) if f.of_the_example() => Ok(Some(f.to_string())),
        Err(Stop::Fault(f)) => Err(f),
    }
}

/// One reason an action was rejected for, as the write gate gave it.
#[derive(Clone, Copy, Debug)]
pub struct Refusal<'a> {
    /// The address of the constraint or change rule, the rule of the
    /// standard, or the code of the system's own check.
    pub by: &'a str,
    pub entity: Option<&'a Id>,
    pub at: Option<&'a kernel::Time>,
}

/// Whether an action was rejected as the example expects (PROOF-32): **every**
/// reason is the one named, and, where an entity or a time is named, one is
/// at both. With no reason at all it was not.
pub fn rejected(
    kernel: &Kernel,
    wanted: &RejectedBy,
    refusals: &[Refusal<'_>],
    names: &BTreeMap<String, Id>,
) -> Result<bool, Fault> {
    let (by, entity, at) = wanted;
    let zone = zone(kernel)?;
    let at = match at {
        None => None,
        Some(t) => Some(Value::Time(time(t)?)),
    };
    let mut there = false;
    for r in refusals {
        if r.by != by {
            return Ok(false);
        }
        let here = match entity {
            None => true,
            Some(e) => r.entity.is_some() && r.entity == names.get(e),
        };
        let then = match (&at, r.at) {
            (None, _) => true,
            (Some(at), Some(t)) => same(at, &Value::Time(time(t.as_str())?), zone),
            (Some(_), None) => false,
        };
        there |= here && then;
    }
    Ok(there)
}

fn fault(e: kernel::Error) -> Fault {
    Fault::Kernel(Rc::new(e))
}

/// A value a fact states is no result of computing.
fn stated(stop: Stop) -> Fault {
    match stop {
        Stop::Fault(f) => f,
        Stop::Reason { detail, .. } => Fault::Wrong(detail),
    }
}
