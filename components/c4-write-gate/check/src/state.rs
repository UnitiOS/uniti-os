//! What one action is checked against: the kernel at the action's place in
//! the order, and the module set in force there (D-46, D-93).

use std::collections::{BTreeMap, BTreeSet};

use evaluator::door_4;
use kernel::{
    Action, AsOf, FactKind, Holding, Id, Kernel, Time, Value, door_2 as kernel_2, door_5, door_13,
};
use model_store::door_1::SetFingerprint;
use model_store::door_7::LinkedType;
use model_store::{ModelStore, door_2, door_6, door_7};
use reactions_and_clock::Clock;

use crate::answer::{Checked, fault};

/// The basic property *type*, owned by the form (FACT-7).
pub const TYPE: &str = "standard/type";

pub struct Frame<'a> {
    pub kernel: &'a Kernel,
    pub graph: &'a ModelStore,
    pub clock: &'a Clock,
    pub set: SetFingerprint,
    /// The last order number: the state before the action.
    pub last: u64,
    pub example: bool,
    /// The default time zone, in seconds east of UTC.
    pub zone: i64,
    /// The recorded time the action is given.
    pub recorded: Time,
}

impl<'a> Frame<'a> {
    pub fn new(
        kernel: &'a Kernel,
        graph: &'a ModelStore,
        clock: &'a Clock,
        set: SetFingerprint,
        now: i64,
    ) -> Checked<Frame<'a>> {
        let state = door_13::state(kernel);
        let zone = shared::written::offset_seconds(&state.zone)
            .ok_or_else(|| fault(format!("{:?} is not a time zone", state.zone)))?;
        // FACT-15: never earlier than the action before it, whatever the
        // server's clock says.
        let last = door_13::last_recorded(kernel)?;
        let recorded = now.max(last.unwrap_or(now));
        let written = shared::written::write_instant(recorded, zone);
        let recorded = written.and_then(|w| Time::parse(&w));
        Ok(Frame {
            kernel,
            graph,
            clock,
            set,
            last: state.last,
            example: state.kind == kernel::door_9::Kind::Example,
            zone,
            recorded: recorded.ok_or_else(|| fault(format!("no instant {now}")))?,
        })
    }

    /// What a property, or a concept, is called by its card, for a person to
    /// read: in English, as the write gate's own words are; its name where it
    /// has no card.
    pub fn label(&self, address: &str) -> Checked<String> {
        let words = door_2::words(self.graph, &self.set, address)?;
        let label = words.and_then(|w| {
            let of = w.label.get("en").or_else(|| w.label.values().next());
            of.cloned()
        });
        let name = || address.rsplit('/').next().unwrap_or(address).to_owned();
        Ok(label.unwrap_or_else(name))
    }

    pub fn seconds(&self, t: &Time) -> i64 {
        t.seconds(self.zone).unwrap_or(i64::MIN)
    }

    /// The facts in force for a property, before the action, or after it.
    pub fn holds(
        &self,
        entity: &Id,
        property: &str,
        t: &Time,
        plus: Option<&Action>,
    ) -> Checked<Vec<Holding>> {
        let ask = kernel_2::Ask {
            entity: entity.clone(),
            property: property.to_owned(),
            t: t.clone(),
            r: self.known(plus),
        };
        let mut found = kernel_2::holds(self.kernel, &[ask], plus)?;
        Ok(found.pop().unwrap_or_default())
    }

    /// The order number up to which facts are known.
    pub fn known(&self, plus: Option<&Action>) -> AsOf {
        AsOf::Position(self.last + u64::from(plus.is_some()))
    }

    /// The concepts stated of an entity at `t`.
    pub fn types(&self, entity: &Id, t: &Time, plus: Option<&Action>) -> Checked<Vec<String>> {
        let held = self.holds(entity, TYPE, t, plus)?;
        Ok(held.iter().filter_map(|h| concept(&h.fact.value)).collect())
    }

    /// The same over the whole of valid time: from each time, up to the
    /// next.
    pub fn types_over_time(
        &self,
        entity: &Id,
        plus: Option<&Action>,
    ) -> Checked<Vec<(Time, Vec<String>)>> {
        let day = |n| shared::written::write_date(n).and_then(|d| Time::parse(&d));
        let (first, last) = shared::written::DAYS;
        let ends = day(first).zip(day(last));
        let (from, until) = ends.ok_or_else(|| fault("the calendar has no ends"))?;
        let r = self.known(plus);
        let periods = kernel::door_4::history(self.kernel, entity, TYPE, &from, &until, r, plus)?;
        let of = |p: kernel::door_4::Period| {
            let stated = p.holding.iter().filter_map(|h| concept(&h.fact.value));
            (p.from, stated.collect())
        };
        Ok(periods.into_iter().map(of).collect())
    }

    pub fn is_a(&self, concepts: &[String], of: &str) -> Checked<bool> {
        for c in concepts {
            if door_6::is_a(self.graph, &self.set, c, of)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The concepts of the configuration layer an entity of these is of.
    pub fn of_the_configuration(&self, concepts: &[String]) -> Checked<BTreeSet<String>> {
        let mut out = BTreeSet::new();
        for c in concepts {
            out.extend(door_6::of_the_configuration(self.graph, &self.set, c)?);
        }
        Ok(out)
    }

    pub fn applies(&self, concepts: &[String]) -> Checked<BTreeMap<String, bool>> {
        let concepts: Vec<&str> = concepts.iter().map(String::as_str).collect();
        Ok(door_6::applies(self.graph, &self.set, &concepts)?)
    }

    /// The type a property is recorded with, and the version of its module.
    pub fn property(&self, property: &str) -> Checked<Option<(LinkedType, String)>> {
        Ok(door_7::recorded(self.graph, &self.set, property)?)
    }

    /// Every property in force of an entity at `t`.
    pub fn entity(
        &self,
        entity: &Id,
        t: &Time,
        plus: Option<&Action>,
    ) -> Checked<Vec<(String, Vec<Holding>)>> {
        Ok(door_5::entity(
            self.kernel,
            entity,
            t,
            self.known(plus),
            plus,
        )?)
    }

    /// A right, computed for a person at the recorded time, as it stood
    /// before the action (F-13, F-22). One that cannot be computed is none.
    pub fn may(&self, right: &str, person: &Id) -> Checked<bool> {
        let ask = door_4::Ask {
            rule: right,
            entity: person,
            t: &self.recorded,
            r: self.known(None),
            reader: None,
            question_time: None,
        };
        let found = door_4::compute(self.kernel, self.graph, &self.set, &[ask])?;
        let yes =
            |a: &door_4::Answer| matches!(a, door_4::Answer::Value(evaluator::Value::YesNo(true)));
        Ok(found.first().is_some_and(yes))
    }
}

/// The concept a fact of type states.
pub fn concept(value: &Option<Value>) -> Option<String> {
    match value {
        Some(Value::Choice(c)) => Some(c.clone()),
        _ => None,
    }
}

/// The entities and valid times an action touches (`form/04` §2.7): the time
/// of each fact, and that of the target of one that corrects, retracts, or
/// redacts. `targets`: the facts touched, by identifier.
pub fn touched<'f>(
    action: &'f Action,
    targets: &'f BTreeMap<Id, Holding>,
) -> Vec<(&'f kernel::Fact, &'f Time)> {
    let mut out = Vec::new();
    for f in &action.facts {
        out.push((f, &f.valid));
        if let (FactKind::Correction | FactKind::Retraction | FactKind::Redaction, Some(t)) =
            (f.kind, &f.target)
            && let Some(h) = targets.get(t)
        {
            out.push((f, &h.fact.valid));
        }
    }
    out
}

/// A value as the graph knows one, its unit read as it is shown (F-19,
/// point 6); `None` for a unit that is not so shown.
pub fn written(v: &Value) -> Option<door_7::Value> {
    use door_7::Value as W;
    Some(match v.clone() {
        Value::Text { text, lang } => W::Text { text, lang },
        Value::Number { number, unit } => {
            let powers = |u: String| {
                let parts = shared::unit::shown(&u)?;
                Some(parts.iter().map(|(c, p)| ((*c).to_owned(), *p)).collect())
            };
            W::Number {
                number,
                unit: match unit {
                    Some(u) => Some(powers(u)?),
                    None => None,
                },
            }
        }
        Value::YesNo(x) => W::YesNo(x),
        Value::Date(s) => W::Date(s),
        Value::Instant(s) => W::Instant(s),
        Value::Choice(c) => W::Choice(c),
        Value::Reference(id) => W::Entity(id.as_str().to_owned()),
    })
}

/// The other way: a value a module fixes, as a fact holds it. `None` for one
/// that only an example writes.
pub fn held(v: &door_7::Value) -> Option<Value> {
    use door_7::Value as W;
    Some(match v.clone() {
        W::Number { number, unit } => Value::Number {
            number,
            unit: unit.map(|u| {
                let parts: Vec<(&str, i64)> = u.iter().map(|(c, p)| (c.as_str(), *p)).collect();
                shared::unit::show(&parts)
            }),
        },
        W::Percent(p) => {
            let n = evaluator::Number::percent(&p).ok()??;
            Value::Number {
                number: n.value.write()?,
                unit: None,
            }
        }
        W::Text { text, lang } => Value::Text { text, lang },
        W::YesNo(x) => Value::YesNo(x),
        W::Date(s) => Value::Date(s),
        W::Instant(s) => Value::Instant(s),
        W::Choice(c) => Value::Choice(c),
        W::Entity(_) | W::Concept(_) => return None,
    })
}
