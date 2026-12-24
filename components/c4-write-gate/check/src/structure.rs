//! Stage 4 — **structure** (`form/04` §2.7): a property applies to what its
//! entity is, a reference points to the right concept, what is required is
//! there, and nothing is left hanging when a type goes. Everything is read
//! after the action; what fails is gathered.

use std::collections::{BTreeMap, BTreeSet};

use kernel::{Action, FactKind, Holding, Id, Time, Value, door_4, door_10};

use crate::answer::{Checked, Code, Reason, Source, Warning};
use crate::state::{Frame, TYPE, concept, touched};

fn broken(by: Source, why: &str, entity: &Id, at: &Time, property: &str) -> Reason {
    Reason::new(by, 4, why).at(entity, at).part(property)
}

pub fn check(
    frame: &Frame<'_>,
    action: &Action,
    targets: &BTreeMap<Id, Holding>,
    warnings: &mut Vec<Warning>,
) -> Checked<Vec<Reason>> {
    let mut out = Vec::new();
    for f in &action.facts {
        if f.property == TYPE || !f.kind.has_value() {
            continue;
        }
        let types = frame.types(&f.entity, &f.valid, Some(action))?;
        if !frame.applies(&types)?.contains_key(&f.property) {
            let why = "this property does not apply to what the entity is then";
            let rule = Source::Rule("CONCEPT-6".to_owned());
            out.push(broken(rule, why, &f.entity, &f.valid, &f.property));
        }
        if let Some(Value::Reference(other)) = &f.value
            && !points_well(frame, action, &f.property, other, &f.valid)?
        {
            let why = "what it refers to is not there then, or is something else";
            let rule = Source::Rule("VALUE-16".to_owned());
            out.push(broken(rule, why, &f.entity, &f.valid, &f.property));
        }
    }
    one_line_of_types(frame, action, &mut out)?;
    required(frame, action, targets, &mut out, warnings)?;
    if !frame.example {
        types_gone(frame, action, targets, &mut out)?;
    }
    Ok(out)
}

/// CONCEPT-15: no type an action states is, at any time, a parent or a child
/// of another the entity has. The standard's calculator does not ask it
/// (F-40).
fn one_line_of_types(frame: &Frame<'_>, action: &Action, out: &mut Vec<Reason>) -> Checked<()> {
    for f in action.facts.iter().filter(|f| f.property == TYPE) {
        let Some(stated) = concept(&f.value) else {
            continue;
        };
        for (from, types) in frame.types_over_time(&f.entity, Some(action))? {
            if !types.contains(&stated) {
                continue;
            }
            let mut of_one_line = false;
            for other in types.iter().filter(|o| **o != stated) {
                let (a, b) = (std::slice::from_ref(&stated), std::slice::from_ref(other));
                of_one_line |= frame.is_a(a, other)? || frame.is_a(b, &stated)?;
            }
            if of_one_line {
                let at = if frame.seconds(&from) < frame.seconds(&f.valid) {
                    &f.valid
                } else {
                    &from
                };
                let why = "it is something above or below this already";
                let rule = Source::Rule("CONCEPT-15".to_owned());
                out.push(broken(rule, why, &f.entity, at, TYPE));
                break;
            }
        }
    }
    Ok(())
}

/// VALUE-16: the entity referred to is, at `t`, of the concept the property
/// refers to.
fn points_well(
    frame: &Frame<'_>,
    action: &Action,
    property: &str,
    other: &Id,
    t: &Time,
) -> Checked<bool> {
    let Some(to) = frame.property(property)?.and_then(|p| p.0.to) else {
        return Ok(true);
    };
    let types = frame.types(other, t, Some(action))?;
    frame.is_a(&types, &to)
}

/// CONCEPT-18: at each time the action touches, an entity has every property
/// required of what it is. A gap that was there before does not refuse.
fn required(
    frame: &Frame<'_>,
    action: &Action,
    targets: &BTreeMap<Id, Holding>,
    out: &mut Vec<Reason>,
    warnings: &mut Vec<Warning>,
) -> Checked<()> {
    let mut seen: BTreeSet<(&Id, &str)> = BTreeSet::new();
    for (f, t) in touched(action, targets) {
        if !seen.insert((&f.entity, t.as_str())) {
            continue;
        }
        let types = frame.types(&f.entity, t, Some(action))?;
        let types_before = frame.types(&f.entity, t, None)?;
        let before = frame.applies(&types_before)?;
        for (property, required) in frame.applies(&types)? {
            let held = |plus| frame.holds(&f.entity, &property, t, plus);
            if !required || !held(Some(action))?.is_empty() {
                continue;
            }
            if before.get(&property) == Some(&true) && held(None)?.is_empty() {
                warnings.push(Warning::OldGap {
                    entity: f.entity.clone(),
                    property: property.clone(),
                    at: t.clone(),
                });
                continue;
            }
            let why = "a required property has no value";
            let rule = Source::Rule("CONCEPT-18".to_owned());
            out.push(broken(rule, why, &f.entity, t, &property));
        }
    }
    Ok(())
}

/// **A type corrected or retracted leaves nothing hanging** (D-56, D-96):
/// every other fact of the entity still applies to what it is, and every
/// reference to it still points to the right concept — each at its own valid
/// time, where it did before. The standard asks this only of what the action
/// itself states, so it is asked beyond it, and not in an example kernel.
fn types_gone(
    frame: &Frame<'_>,
    action: &Action,
    targets: &BTreeMap<Id, Holding>,
    out: &mut Vec<Reason>,
) -> Checked<()> {
    for f in action.facts.iter().filter(|f| f.property == TYPE) {
        let code = match f.kind {
            FactKind::Correction => Code::ReferenceBroken,
            FactKind::Retraction => Code::TypeStillUsed,
            _ => continue,
        };
        let Some(target) = f.target.as_ref().and_then(|t| targets.get(t)) else {
            continue;
        };
        // Wherever something may start to hold from then on.
        let first = match frame.seconds(&f.valid) < frame.seconds(&target.fact.valid) {
            true => &f.valid,
            false => &target.fact.valid,
        };
        let mut times = vec![first.clone()];
        times.extend(door_4::later(frame.kernel, first, Some(action))?);
        let mut own: BTreeMap<Id, Holding> = BTreeMap::new();
        let mut others: BTreeMap<Id, Holding> = BTreeMap::new();
        for t in &times {
            let held = frame.entity(&f.entity, t, Some(action))?;
            let held = held.into_iter().filter(|(p, _)| p != TYPE);
            own.extend(held.flat_map(|x| x.1).map(|h| (h.fact.id.clone(), h)));
            let asked = std::slice::from_ref(&f.entity);
            let r = frame.known(Some(action));
            let found = door_10::referring(frame.kernel, asked, t, r, None, Some(action))?;
            let found = found.into_iter().flatten();
            others.extend(found.map(|h| (h.fact.id.clone(), h)));
        }
        for h in own.values() {
            let p = &h.fact.property;
            let applies = |plus| -> Checked<bool> {
                let types = frame.types(&f.entity, &h.fact.valid, plus)?;
                Ok(frame.applies(&types)?.contains_key(p))
            };
            if applies(None)? && !applies(Some(action))? {
                let why = "another fact of it stays, which says something only of what it was";
                out.push(broken(Source::Code(code), why, &f.entity, &h.fact.valid, p));
            }
        }
        for h in others.values() {
            let (p, at) = (&h.fact.property, &h.fact.valid);
            let Some(to) = frame.property(p)?.and_then(|p| p.0.to) else {
                continue;
            };
            let was = frame.types(&f.entity, at, None)?;
            let is = frame.types(&f.entity, at, Some(action))?;
            if frame.is_a(&was, &to)? && !frame.is_a(&is, &to)? {
                let why = "something still refers to it as what it was";
                out.push(broken(Source::Code(code), why, &h.fact.entity, at, p));
            }
        }
    }
    Ok(())
}
