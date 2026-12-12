//! The system's forms of stage 1, linked: kinds of action and read rules,
//! their names resolved, with the checks that need the whole set —
//! `action_kind.1`, `action_kind.2`, `action_kind.3`, `action_kind.6`,
//! `read_rule.4`, and `setting.1` for the default of a setting.
//!
//! Units are judged against quantities with door 5 (unit → quantity);
//! until then a number fits a quantity if it has a unit, and a plain
//! number if it has none. Which modules are the configuration layer
//! (`action_kind.4`, `action_kind.5`) and the organisation's own
//! (`read_rule.5`) is known at installing.

use crate::set::{Address, Kind, Linker, Set};
use model_store_ir::{Body, EntityIs, FixedValue, ListKind, Mode, Module, TypeKind, Value, Which};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedActionKind {
    pub module: String,
    pub entities: BTreeMap<String, LinkedEntity>,
    pub given: BTreeMap<String, LinkedGiven>,
    /// By entity, then by the property's address.
    pub fixed: BTreeMap<String, BTreeMap<Address, LinkedFixed>>,
    pub reason_required: bool,
    pub as_written: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedEntity {
    /// None for `which_concept: any`.
    pub concept: Option<Address>,
    pub is: Option<EntityIs>,
    pub narrower: bool,
    pub repeats: bool,
    pub within: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedGiven {
    pub entity: Option<String>,
    pub property: Option<Address>,
    pub which_property: Option<Which>,
    pub required: bool,
    pub many: bool,
    pub mode: Option<Mode>,
    pub when_new: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedFixed {
    /// A choice is given by its address.
    pub value: Option<FixedValue>,
    pub mode: Option<Mode>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedReadRule {
    pub module: String,
    pub concept: Option<Address>,
    pub properties: Option<Vec<Address>>,
    pub closes: bool,
}

pub(crate) fn link(l: &mut Linker, set: &mut Set, members: &[&Module]) {
    for m in members {
        let module = m.address.clone().unwrap_or_default();
        for (name, card) in m.cards.iter().flatten() {
            let address = format!("{module}/{name}");
            let path = format!("content.{name}");
            match &card.body {
                Body::ActionKind(k) => {
                    let linked = action_kind(l, set, m, &path, k);
                    set.action_kinds.insert(address, linked);
                }
                Body::ReadRule(r) => {
                    let concept = r.concept.as_ref().and_then(|c| {
                        l.resolve_as(
                            m,
                            &format!("{path}.applies_to.concept"),
                            c,
                            Kind::Concept,
                            "read_rule.4",
                        )
                    });
                    let properties = r.properties.as_ref().map(|ps| {
                        ps.iter()
                            .enumerate()
                            .filter_map(|(n, p)| {
                                l.resolve_as(
                                    m,
                                    &format!("{path}.applies_to.properties.{n}"),
                                    p,
                                    Kind::Property,
                                    "read_rule.4",
                                )
                            })
                            .collect()
                    });
                    set.read_rules.insert(
                        address,
                        LinkedReadRule {
                            module: module.clone(),
                            concept,
                            properties,
                            closes: r.closes,
                        },
                    );
                }
                Body::Property(p) => {
                    if let Some(default) = &p.default {
                        let fits = fits(
                            l,
                            set,
                            m,
                            &format!("{path}.default"),
                            &address,
                            &FixedValue::Value(default.clone()),
                        );
                        if let Err(why) = fits {
                            l.bad(m, &format!("{path}.default"), "setting.1", why);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn action_kind(
    l: &mut Linker,
    set: &Set,
    m: &Module,
    path: &str,
    k: &model_store_ir::ActionKind,
) -> LinkedActionKind {
    let mut entities = BTreeMap::new();
    for (name, e) in k.entities.iter().flatten() {
        let concept = e.concept.as_ref().and_then(|c| {
            l.resolve_as(
                m,
                &format!("{path}.entities.{name}.concept"),
                c,
                Kind::Concept,
                "action_kind.1",
            )
        });
        entities.insert(
            name.clone(),
            LinkedEntity {
                concept,
                is: e.is,
                narrower: e.narrower,
                repeats: e.repeats,
                within: e.within.clone(),
            },
        );
    }
    // A property applies to the entity's concept — or, where the caller may
    // name a narrower concept, to one below it.
    let applies = |entity: Option<&String>, property: &str| -> bool {
        let Some(e) = entity.and_then(|e| entities.get(e)) else {
            return true;
        };
        let Some(concept) = &e.concept else {
            return true;
        };
        if set.applies_to(concept).contains_key(property) {
            return true;
        }
        e.narrower
            && set
                .concepts
                .keys()
                .any(|c| set.is_a(c, concept) && set.applies_to(c).contains_key(property))
    };
    let mut given = BTreeMap::new();
    for (name, g) in k.given.iter().flatten() {
        let at = format!("{path}.given.{name}");
        let property = g.property.as_ref().and_then(|p| {
            l.resolve_as(
                m,
                &format!("{at}.property"),
                p,
                Kind::Property,
                "action_kind.3",
            )
        });
        if let Some(p) = &property {
            if !applies(g.entity.as_ref(), p) {
                l.bad(
                    m,
                    &at,
                    "action_kind.3",
                    format!("{p} does not apply to the entity it is given to"),
                );
            }
            mode(l, set, m, &at, p, g.mode, g.many);
        }
        given.insert(
            name.clone(),
            LinkedGiven {
                entity: g.entity.clone(),
                property,
                which_property: g.which_property,
                required: g.required,
                many: g.many,
                mode: g.mode,
                when_new: g.when_new,
            },
        );
    }
    let mut fixed: BTreeMap<String, BTreeMap<Address, LinkedFixed>> = BTreeMap::new();
    for (entity, props) in k.fixed.iter().flatten() {
        for (prop, f) in props {
            let at = format!("{path}.fixed.{entity}.{prop}");
            let Some(p) = l.resolve_as(m, &at, prop, Kind::Property, "action_kind.1") else {
                continue;
            };
            if !applies(Some(entity), &p) {
                l.bad(
                    m,
                    &at,
                    "action_kind.1",
                    format!("{p} does not apply to {entity}"),
                );
            }
            mode(l, set, m, &at, &p, f.mode, false);
            let value = match &f.value {
                Some(FixedValue::Value(Value::Choice(c))) => l
                    .resolve_as(m, &format!("{at}.value"), c, Kind::Choice, "action_kind.2")
                    .map(|c| FixedValue::Value(Value::Choice(c))),
                other => other.clone(),
            };
            if let Some(v) = &value {
                let v = match v {
                    FixedValue::Entity(e) => {
                        match entities.get(e).and_then(|e| e.concept.clone()) {
                            Some(c) => FixedValue::Entity(c),
                            None => FixedValue::Actor,
                        }
                    }
                    v => v.clone(),
                };
                if let Err(why) = fits_resolved(set, &p, &v) {
                    l.bad(m, &format!("{at}.value"), "action_kind.2", why);
                }
            }
            fixed.entry(entity.clone()).or_default().insert(
                p,
                LinkedFixed {
                    value,
                    mode: f.mode,
                },
            );
        }
    }
    LinkedActionKind {
        module: m.address.clone().unwrap_or_default(),
        entities,
        given,
        fixed,
        reason_required: k.reason_required,
        as_written: k.as_written,
    }
}

/// `action_kind.6`: `add` only on a property with many values, `correct`
/// only on one with one value, set on many values only with `many`.
fn mode(l: &mut Linker, set: &Set, m: &Module, at: &str, p: &str, mode: Option<Mode>, many: bool) {
    let Some(t) = set.properties.get(p).and_then(|p| p.value_type.as_ref()) else {
        return;
    };
    let wrong = match mode {
        Some(Mode::Add) if !t.many => Some("`add` only on a property with many values"),
        Some(Mode::Correct) if t.many => Some("`correct` only on a property with one value"),
        None if t.many && !many => Some("a property with many values is set only with `many`"),
        _ => None,
    };
    if let Some(why) = wrong {
        l.bad(m, at, "action_kind.6", format!("{p}: {why}"));
    }
}

/// A value written in `m` fits the property: its kind, and a choice in the
/// effective list.
fn fits(
    l: &mut Linker,
    set: &Set,
    m: &Module,
    at: &str,
    p: &str,
    v: &FixedValue,
) -> Result<(), String> {
    let v = match v {
        FixedValue::Value(Value::Choice(c)) => {
            match l.resolve_as(m, at, c, Kind::Choice, "setting.1") {
                Some(c) => FixedValue::Value(Value::Choice(c)),
                None => return Ok(()),
            }
        }
        v => v.clone(),
    };
    fits_resolved(set, p, &v)
}

/// A value whose names are resolved fits the property. An entity is given
/// by its concept; the actor and the one responsible fit any reference.
fn fits_resolved(set: &Set, p: &str, v: &FixedValue) -> Result<(), String> {
    let Some(t) = set.properties.get(p).and_then(|p| p.value_type.as_ref()) else {
        return Ok(());
    };
    let kind = |k: TypeKind| {
        if t.kind == k {
            Ok(())
        } else {
            Err(format!("{p} does not take this kind of value"))
        }
    };
    match v {
        FixedValue::Actor | FixedValue::Responsible => kind(TypeKind::Reference),
        FixedValue::Entity(concept) => {
            kind(TypeKind::Reference)?;
            match &t.to {
                Some(to) if !set.is_a(concept, to) && !set.is_a(to, concept) => {
                    Err(format!("{p} refers to {to}, not to {concept}"))
                }
                _ => Ok(()),
            }
        }
        FixedValue::Value(v) => match v {
            Value::Choice(c) => {
                kind(TypeKind::Choice)?;
                let Some(list) = t.to.as_ref().and_then(|to| set.choice_lists.get(to)) else {
                    return Ok(());
                };
                if list.choices.contains(c) || list.kind == Some(ListKind::Code) {
                    Ok(())
                } else {
                    Err(format!("{c} is not in the effective list of {p}"))
                }
            }
            Value::Number { unit, .. } => {
                kind(TypeKind::Number)?;
                match (t.quantity.is_some(), unit.is_some()) {
                    (true, false) => Err(format!("{p} is a quantity: the number has a unit")),
                    (false, true) => Err(format!("{p} takes a number without a unit")),
                    _ => Ok(()),
                }
            }
            Value::Percent(_) => kind(TypeKind::Number),
            Value::Text { .. } => kind(TypeKind::Text),
            Value::YesNo(_) => kind(TypeKind::YesNo),
            Value::Date(_) => kind(TypeKind::Date),
            Value::Instant(_) => kind(TypeKind::Instant),
            Value::Entity(_) | Value::Concept(_) => Ok(()),
        },
    }
}
