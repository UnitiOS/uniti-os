//! The system's forms of stage 1, linked: kinds of action and read rules,
//! their names resolved, with the checks that need the whole set —
//! `action_kind.1`, `action_kind.2`, `action_kind.3`, `action_kind.6`,
//! `read_rule.4`, `change_rule.4`, and `setting.1` for the default of a setting.
//!
//! A fact is never stated for a computed property (CALC-5). Which modules are the configuration layer
//! (`action_kind.4`, `action_kind.5`) and the organisation's own
//! (`read_rule.5`) is known at installing.

use crate::set::{Address, Found, Kind, Linker, Set};
use crate::units::{of_card, written};
use model_store_ir::{
    Body, Direction, EntityIs, FixedValue, Mode, Module, Powers, TypeKind, Value, Which,
};
use std::collections::{BTreeMap, BTreeSet};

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
                    let mut properties = r.properties.as_ref().map(|_| Vec::new());
                    for (n, p) in r.properties.iter().flatten().enumerate() {
                        let at = format!("{path}.applies_to.properties.{n}");
                        let Some(p) = l.resolve_as(m, &at, p, Kind::AnyProperty, "read_rule.4")
                        else {
                            continue;
                        };
                        if concept.as_ref().is_some_and(|c| !set.may_have(c, &p, true)) {
                            let why = format!("{p} applies to no entity the rule speaks of");
                            l.bad(m, &at, "read_rule.4", why);
                        }
                        properties.get_or_insert_with(Vec::new).push(p);
                    }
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
                Body::ChangeRule(r) => {
                    let guarded = change_rule(l, set, m, &path, r);
                    set.change_rules.insert(address, guarded);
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

/// `change_rule.4`: what a change rule guards — the recorded properties it
/// names, or every setting an entity of its concept may have, of any module
/// of the set (F-56).
fn change_rule(
    l: &mut Linker,
    set: &Set,
    m: &Module,
    path: &str,
    r: &model_store_ir::ChangeRule,
) -> BTreeSet<Address> {
    let check = "change_rule.4";
    let at = format!("{path}.applies_to.concept");
    let concept = r.concept.as_ref();
    let concept = concept.and_then(|c| l.resolve_as(m, &at, c, Kind::Concept, check));
    let mut out = BTreeSet::new();
    for (n, p) in r.properties.iter().flatten().enumerate() {
        let at = format!("{path}.applies_to.properties.{n}");
        let Some(p) = recorded(l, m, &at, p, check) else {
            continue;
        };
        if concept.as_ref().is_some_and(|c| !set.may_have(c, &p, true)) {
            let why = format!("{p} applies to no entity the rule speaks of");
            l.bad(m, &at, check, why);
        }
        out.insert(p);
    }
    if let (Some(Which::Setting), Some(c)) = (r.which_property, &concept) {
        let settings = set.properties.iter().filter(|(_, p)| p.setting);
        let of = settings.filter(|(p, _)| set.may_have(c, p, true));
        out.extend(of.map(|(p, _)| p.clone()));
    }
    out
}

/// The property a fact of a kind of action is for: recorded, since the value
/// of a computed property is never stated (CALC-5).
fn recorded(
    l: &mut Linker,
    m: &Module,
    at: &str,
    name: &str,
    check: &'static str,
) -> Option<Address> {
    if let Found::Other(p, Kind::Computed) = l.lookup(m, name, Kind::Property) {
        let why = format!("{p} is a computed property: its value is never stated as a fact");
        l.bad(m, at, "CALC-5", why);
        return None;
    }
    l.resolve_as(m, at, name, Kind::Property, check)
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
    // An entity that exists may be of a concept below (CONCEPT-12), as may
    // one created where the card says so.
    let applies = |entity: Option<&String>, property: &str| -> bool {
        let Some(e) = entity.and_then(|e| entities.get(e)) else {
            return true;
        };
        e.concept
            .as_ref()
            .is_none_or(|c| set.may_have(c, property, e.narrower || e.is != Some(EntityIs::New)))
    };
    let mut given = BTreeMap::new();
    for (name, g) in k.given.iter().flatten() {
        let at = format!("{path}.given.{name}");
        let property = g
            .property
            .as_ref()
            .and_then(|p| recorded(l, m, &format!("{at}.property"), p, "action_kind.3"));
        if let Some(p) = &property {
            if !applies(g.entity.as_ref(), p) {
                l.bad(
                    m,
                    &at,
                    "action_kind.3",
                    format!("{p} does not apply to the entity it is given to"),
                );
            }
            mode(l, set, m, &at, p, g.mode, Enters::Given { many: g.many });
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
            let Some(p) = recorded(l, m, &at, prop, "action_kind.1") else {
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
            let value = f.value.is_some();
            mode(l, set, m, &at, &p, f.mode, Enters::Fixed { value });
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

/// Whether the caller gives the value, or the card has it.
enum Enters {
    Given { many: bool },
    Fixed { value: bool },
}

/// `action_kind.6`, and the table of *From a call to facts*: how a value may
/// enter a property of one value, and of many. The value in force of a
/// property of one value is ended or retracted with no value given; of many,
/// the value says which, and a fixed fact without one means every value in
/// force.
fn mode(
    l: &mut Linker,
    set: &Set,
    m: &Module,
    at: &str,
    p: &str,
    mode: Option<Mode>,
    enters: Enters,
) {
    let Some(t) = set.properties.get(p).and_then(|p| p.value_type.as_ref()) else {
        return;
    };
    let takes_away = matches!(mode, Some(Mode::End | Mode::Retract));
    let wrong = match (mode, enters) {
        (Some(Mode::Add), _) if !t.many => Some("`add` only on a property with many values"),
        (Some(Mode::Correct), _) if t.many => Some("`correct` only on a property with one value"),
        (None, Enters::Given { many: false } | Enters::Fixed { .. }) if t.many => {
            Some("a property with many values is set only with `many`")
        }
        (_, Enters::Given { many: true }) if !t.many => {
            Some("`many` only on a property with many values")
        }
        (_, Enters::Given { .. }) if takes_away && !t.many => {
            Some("the value in force is ended or retracted by a fixed fact: no value is given")
        }
        (_, Enters::Fixed { value: true }) if takes_away && !t.many => {
            Some("the value in force is ended or retracted: no value is written")
        }
        (_, Enters::Fixed { value: false }) if !takes_away => Some("a value is missing"),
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

impl Set {
    /// **Whether a value fits its property** (VALUE-2): the rule of the
    /// standard it breaks, and why. Its names are resolved; what a reference
    /// points to is not asked (VALUE-16).
    pub fn fits(&self, property: &str, v: &Value) -> Result<(), (&'static str, String)> {
        let of = |rule, why: Result<(), String>| why.map_err(|why| (rule, why));
        let Some(t) = self
            .properties
            .get(property)
            .and_then(|p| p.value_type.as_ref())
        else {
            return Err(("VALUE-2", format!("{property} takes no value")));
        };
        let kind = match v {
            Value::Number { .. } | Value::Percent(_) => TypeKind::Number,
            Value::Text { .. } => TypeKind::Text,
            Value::YesNo(_) => TypeKind::YesNo,
            Value::Date(_) => TypeKind::Date,
            Value::Instant(_) => TypeKind::Instant,
            Value::Choice(_) | Value::Concept(_) => TypeKind::Choice,
            Value::Entity(_) => TypeKind::Reference,
        };
        if kind != t.kind {
            let why = format!("{property} does not take this kind of value");
            return Err(("VALUE-2", why));
        }
        match v {
            Value::Number { number, unit } => {
                of(
                    "VALUE-5",
                    quantity(property, t.quantity.as_ref(), unit.as_ref()),
                )?;
                of("VALUE-18", direction(property, t.direction, number))
            }
            Value::Choice(_) => of(
                "VALUE-14",
                fits_resolved(self, property, &FixedValue::Value(v.clone())),
            ),
            _ => Ok(()),
        }
    }
}

/// VALUE-18.
fn direction(p: &str, of: Option<Direction>, number: &str) -> Result<(), String> {
    if of == Some(Direction::NoDirection) && number.starts_with('-') {
        return Err(format!(
            "{p} has no direction: it is never negative (VALUE-18)"
        ));
    }
    Ok(())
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
                if list.choices.contains(c) {
                    Ok(())
                } else {
                    Err(format!("{c} is not in the effective list of {p}"))
                }
            }
            Value::Number { number, unit } => {
                kind(TypeKind::Number)?;
                quantity(p, t.quantity.as_ref(), unit.as_ref())?;
                direction(p, t.direction, number)
            }
            Value::Percent(_) => {
                kind(TypeKind::Number)?;
                quantity(p, t.quantity.as_ref(), None)
            }
            Value::Text { .. } => kind(TypeKind::Text),
            Value::YesNo(_) => kind(TypeKind::YesNo),
            Value::Date(_) => kind(TypeKind::Date),
            Value::Instant(_) => kind(TypeKind::Instant),
            Value::Entity(_) | Value::Concept(_) => Ok(()),
        },
    }
}

/// VALUE-5: a number is in a unit of the quantity of its property, and has
/// none where that has none. A percentage has none.
fn quantity(p: &str, card: Option<&Powers>, unit: Option<&Powers>) -> Result<(), String> {
    let none = Powers::new();
    let unit = unit.unwrap_or(&none);
    if of_card(card, unit)? {
        return Ok(());
    }
    let card = card.unwrap_or(&none);
    Err(if card.is_empty() {
        format!(
            "{p} takes a number without a unit, not one in {}",
            written(unit)
        )
    } else {
        format!(
            "{p} is in {}: the number is in {}",
            written(card),
            written(unit)
        )
    })
}
