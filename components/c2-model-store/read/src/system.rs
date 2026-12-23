//! The system's forms of stage 1: the kind of action, the read rule, the
//! change rule (F-56; `change_rule.1` – `change_rule.3`), and
//! the parts of their examples, `call` and `sees` (the module text format,
//! "The kind of action", "The read rule"; checks `action_kind.5`,
//! `read_rule.1` – `read_rule.3`, `example.2`).

use crate::ctx::{Ctx, Parts, SHAPE};
use crate::formula::{self, Names};
use crate::written;
use model_store_ir::{
    ActionEntity, ActionKind, Body, Call, CallEntity, ChangeRule, ClosedWhy, EntityIs, Fixed,
    FixedValue, Given, GivenValue, Json, Mark, Mode, Node, Outcome, ReadRule, Recorded, Value,
    Which,
};

pub const ACTION_KIND: &[&str] = &[
    "entities",
    "given",
    "fixed",
    "reason_required",
    "as_written",
];
pub const READ_RULE: &[&str] = &["applies_to", "closes", "condition", "readers"];
pub const CHANGE_RULE: &[&str] = &["applies_to", "condition", "message"];

pub fn action_kind(c: &mut Ctx, p: &Parts) -> Body {
    let k = ActionKind {
        entities: p.read(c, "entities", |c, v| c.map(v, |c, _, e| entity(c, e))),
        given: p.read(c, "given", |c, v| c.map(v, |c, _, g| given(c, g))),
        fixed: p.read(c, "fixed", |c, v| {
            c.map(v, |c, _, props| c.map(props, |c, _, f| fixed(c, f)))
        }),
        reason_required: p.flag(c, "reason_required"),
        as_written: p.flag(c, "as_written"),
    };
    if k.as_written && (k.entities.is_some() || k.given.is_some() || k.fixed.is_some()) {
        c.bad(
            "action_kind.5",
            "a kind given as written declares no entities, parts, or fixed facts",
        );
    }
    for name in k.entities.iter().flatten().map(|(name, _)| name) {
        if within_itself(&k, name) {
            c.at(format!("entities.{name}.within"), |c| {
                c.shape("what it belongs to belongs to it")
            });
        }
    }
    // Every entity a part names is an entity of the action.
    let declared = |name: &str| k.entities.as_ref().is_some_and(|e| e.contains_key(name));
    let mut named: Vec<(String, String)> = Vec::new();
    for (name, e) in k.entities.iter().flatten() {
        if let Some(w) = &e.within {
            named.push((format!("entities.{name}.within"), w.clone()));
        }
    }
    for (name, g) in k.given.iter().flatten() {
        if let Some(e) = &g.entity {
            named.push((format!("given.{name}.entity"), e.clone()));
        }
    }
    for (entity, props) in k.fixed.iter().flatten() {
        named.push((format!("fixed.{entity}"), entity.clone()));
        for (property, f) in props {
            if let Some(FixedValue::Entity(e)) = &f.value {
                named.push((format!("fixed.{entity}.{property}.value"), e.clone()));
            }
        }
    }
    for (path, name) in named {
        if !declared(&name) {
            c.at(path, |c| {
                c.shape(format!("{name:?} is not an entity of the action"))
            });
        }
    }
    Body::ActionKind(k)
}

/// Whether following `within` from an entity comes back to it.
fn within_itself(k: &ActionKind, name: &str) -> bool {
    let next = |n: &str| k.entities.as_ref()?.get(n)?.within.clone();
    let mut at = next(name);
    for _ in 0..k.entities.as_ref().map_or(0, |e| e.len()) {
        match at {
            Some(n) if n == name => return true,
            Some(n) => at = next(&n),
            None => return false,
        }
    }
    false
}

fn entity(c: &mut Ctx, x: &Json) -> Option<ActionEntity> {
    let q = c.object(
        x,
        &[
            "concept",
            "which_concept",
            "narrower",
            "is",
            "repeats",
            "within",
        ],
        &[],
    )?;
    let e = ActionEntity {
        concept: q.text(c, "concept"),
        which_concept: q.read(c, "which_concept", |c, v| {
            c.one_of(v, &[("any", Which::Any)])
        }),
        narrower: q.flag(c, "narrower"),
        is: q.read(c, "is", |c, v| {
            c.one_of(
                v,
                &[
                    ("new", EntityIs::New),
                    ("existing", EntityIs::Existing),
                    ("existing_or_new", EntityIs::ExistingOrNew),
                ],
            )
        }),
        repeats: q.flag(c, "repeats"),
        within: q.text(c, "within"),
    };
    if e.concept.is_some() && q.has("which_concept") {
        c.shape("`which_concept` is written instead of `concept`, not beside it");
    }
    if e.within.is_some() && !e.repeats {
        c.shape("only an entity that repeats names what it repeats within");
    }
    let created = matches!(e.is, Some(EntityIs::New | EntityIs::ExistingOrNew));
    if created && e.which_concept.is_some() {
        c.shape("an entity that may be created names its concept");
    }
    if e.narrower && (e.is == Some(EntityIs::Existing) || e.which_concept.is_some()) {
        c.shape(
            "`narrower` is for an entity that may be created: an existing one may always be of a narrower concept",
        );
    }
    Some(e)
}

fn mode(c: &mut Ctx, v: &Json) -> Option<Mode> {
    c.one_of(
        v,
        &[
            ("add", Mode::Add),
            ("end", Mode::End),
            ("correct", Mode::Correct),
            ("retract", Mode::Retract),
        ],
    )
}

fn given(c: &mut Ctx, x: &Json) -> Option<Given> {
    let q = c.object(
        x,
        &[
            "entity",
            "property",
            "which_property",
            "required",
            "many",
            "mode",
            "when_new",
        ],
        &[],
    )?;
    let g = Given {
        entity: q.text(c, "entity"),
        property: q.text(c, "property"),
        which_property: q.read(c, "which_property", |c, v| {
            c.one_of(v, &[("setting", Which::Setting), ("any", Which::Any)])
        }),
        required: q.flag(c, "required"),
        many: q.flag(c, "many"),
        mode: q.read(c, "mode", mode),
        when_new: q.flag(c, "when_new"),
    };
    if g.property.is_some() && q.has("which_property") {
        c.shape("`which_property` is written instead of `property`, not beside it");
    }
    Some(g)
}

fn fixed(c: &mut Ctx, x: &Json) -> Option<Fixed> {
    let q = c.object(x, &["value", "mode"], &[])?;
    let value = q.read(c, "value", |c, v| {
        if v.get("call").is_some() {
            let w = c.object(v, &["call"], &["call"])?;
            let actor = w.read(c, "call", |c, v| {
                c.one_of(v, &[("actor", true), ("responsible", false)])
            })?;
            return Some(if actor {
                FixedValue::Actor
            } else {
                FixedValue::Responsible
            });
        }
        match formula::value(c, v, Names::Example)? {
            Value::Entity(e) => Some(FixedValue::Entity(e)),
            Value::Concept(_) => {
                c.shape("a fixed fact is a value, a choice, an entity of the action, or the actor or the one responsible");
                None
            }
            v => Some(FixedValue::Value(v)),
        }
    });
    Some(Fixed {
        value,
        mode: q.read(c, "mode", mode),
    })
}

pub fn read_rule(c: &mut Ctx, p: &Parts) -> Body {
    if p.has("readers") {
        c.at("readers", |c| {
            c.bad(
                "read_rule.3",
                "no list of readers on the card: who reads is said by the condition",
            )
        });
    }
    let mut r = ReadRule {
        applies_to: p.has("applies_to"),
        closes: p.flag(c, "closes"),
        ..ReadRule::default()
    };
    p.read(c, "applies_to", |c, v| {
        let q = applied(c, v, "read_rule.1", &["concept", "properties"])?;
        (r.concept, r.properties) = concept_and_properties(c, &q, "read_rule.1");
        Some(())
    });
    r.condition = p.read(c, "condition", |c, v| {
        let v = a_formula(c, v, "read_rule.2")?;
        let before = std::mem::replace(&mut c.own_values, &["reader", "question_time"]);
        let n = formula::node(c, v);
        c.own_values = before;
        Some(n)
    });
    Body::ReadRule(r)
}

/// What a rule applies to: a concept and a list, never one text.
fn applied<'j>(c: &mut Ctx, v: &'j Json, check: &'static str, parts: &[&str]) -> Option<Parts<'j>> {
    if let Json::Text(t) = v {
        let why = format!("what a rule applies to is a concept and a list, never one text: {t:?}");
        c.bad(check, why);
        return None;
    }
    c.object(v, parts, &[])
}

type Applied = (Option<String>, Option<Vec<String>>);

fn concept_and_properties(c: &mut Ctx, q: &Parts, check: &'static str) -> Applied {
    let concept = q.read(c, "concept", |c, v| {
        let t = c.text(v)?;
        if t.contains('.') {
            c.bad(
                check,
                format!("a concept, never one text with a dot: {t:?}"),
            );
        } else if !written::name(&t) {
            c.bad("formula.1", format!("not written as a name: {t:?}"));
        }
        Some(t)
    });
    let properties = q.read(c, "properties", |c, v| {
        let names = c.texts(v)?;
        if names.is_empty() {
            c.bad(check, "a list of properties has members");
        }
        for (n, name) in names.iter().enumerate() {
            if names[..n].contains(name) {
                c.bad(check, format!("{name:?} is named twice"));
            }
            if !written::name(name) {
                c.bad("formula.1", format!("not written as a name: {name:?}"));
            }
        }
        Some(names)
    });
    (concept, properties)
}

fn a_formula<'j>(c: &mut Ctx, v: &'j Json, check: &'static str) -> Option<&'j Json> {
    if let Json::Text(t) = v {
        let why = format!("the condition is a formula, never a text: {t:?}");
        c.bad(check, why);
        return None;
    }
    Some(v)
}

/// A change rule (F-56): `this` is the entity changed, `this_action` who
/// acts. All of it is read as it stood before the action, so
/// `before_action` is never written.
pub fn change_rule(c: &mut Ctx, p: &Parts) -> Body {
    let mut r = ChangeRule {
        applies_to: p.has("applies_to"),
        ..ChangeRule::default()
    };
    p.read(c, "applies_to", |c, v| {
        let parts = ["concept", "properties", "which_property"];
        let q = applied(c, v, "change_rule.1", &parts)?;
        (r.concept, r.properties) = concept_and_properties(c, &q, "change_rule.1");
        r.which_property = q.read(c, "which_property", |c, v| {
            c.one_of(v, &[("setting", Which::Setting)])
        });
        if q.has("properties") && q.has("which_property") {
            let why = "`which_property` is written instead of `properties`, not beside it";
            c.bad("change_rule.1", why);
        }
        Some(())
    });
    r.condition = p.read(c, "condition", |c, v| {
        let v = a_formula(c, v, "change_rule.2")?;
        let before = std::mem::replace(&mut c.constraint, true);
        let n = formula::node(c, v);
        c.constraint = before;
        let mut twice = false;
        n.each(&mut |n| twice |= matches!(n, Node::Call { name, .. } if name == "before_action"));
        if twice {
            let why = "the condition is read as it stood before the action: `before_action` is not written";
            c.bad("change_rule.3", why);
        }
        Some(n)
    });
    r.message = p.read(c, "message", |c, v| c.by_language(v));
    Body::ChangeRule(r)
}

/// The parts of an example of each kind beyond those every example has.
pub fn example_parts(kind: Option<&str>) -> &'static [&'static str] {
    match kind {
        Some("call") => &["call"],
        Some("sees") => &["reader", "read_at", "on_behalf_of", "workflow"],
        // A question, and no action (`form/08` §2.2).
        Some("compute") => &[],
        _ => &["action"],
    }
}

/// The call of an example `call`.
pub fn call(c: &mut Ctx, v: &Json) -> Option<Call> {
    let q = c.object(
        v,
        &[
            "action_kind",
            "recorded",
            "actor",
            "approver",
            "reason",
            "task",
            "on_behalf_of",
            "valid",
            "entities",
            "result",
        ],
        &[],
    )?;
    let time = |c: &mut Ctx, v: &Json| {
        c.text_as(v, SHAPE, written::time, "a date or an instant, ISO 8601")
    };
    let call = Call {
        action_kind: q.text(c, "action_kind"),
        recorded: q.read(c, "recorded", time),
        actor: q.text(c, "actor"),
        approver: q.text(c, "approver"),
        reason: q.text(c, "reason"),
        task: q.text(c, "task"),
        on_behalf_of: q.text(c, "on_behalf_of"),
        valid: q.read(c, "valid", time),
        entities: q.read(c, "entities", |c, v| {
            c.map(v, |c, _, list| c.list(list, call_entity))
        }),
        result: q.read(c, "result", |c, v| {
            outcome(c, v, &["recorded", "rejected_by"])
        }),
    };
    Some(call)
}

fn call_entity(c: &mut Ctx, v: &Json) -> Option<CallEntity> {
    let q = c.object(v, &["id", "given", "within", "new", "concept"], &[])?;
    Some(CallEntity {
        id: q.text(c, "id"),
        given: q.read(c, "given", |c, v| {
            c.map(v, |c, _, g| match g {
                Json::List(_) => Some(GivenValue::Many(
                    c.list(g, |c, m| formula::value(c, m, Names::Example))?,
                )),
                _ if g.get("property").is_some() => {
                    let w = c.object(g, &["property", "value"], &["property", "value"])?;
                    Some(GivenValue::Named {
                        property: w.text(c, "property")?,
                        value: w.read(c, "value", |c, v| formula::value(c, v, Names::Example))?,
                    })
                }
                _ => formula::value(c, g, Names::Example).map(GivenValue::One),
            })
        }),
        within: q.text(c, "within"),
        new: q.flag(c, "new"),
        concept: q.text(c, "concept"),
    })
}

/// The results of the system's examples: `recorded`, `rejected_by`
/// (`call`); `visible`, `closed`, `closed_by` (`sees`). `None` where the
/// result is not one of `kinds`; the caller then reads it as the
/// standard's.
pub fn outcome(c: &mut Ctx, v: &Json, kinds: &[&str]) -> Option<Outcome> {
    let written: Vec<&str> = v
        .as_object()
        .unwrap_or_default()
        .iter()
        .map(|(k, _)| k.as_str())
        .filter(|k| {
            kinds.contains(k)
                || ["visible", "closed", "closed_by", "recorded", "rejected_by"].contains(k)
        })
        .collect();
    let [kind] = written.as_slice() else {
        c.shape(format!("a result is one of: {}", kinds.join(", ")));
        return None;
    };
    if !kinds.contains(kind) {
        c.bad(
            "example.2",
            format!("a result {kind:?} belongs to another kind of example"),
        );
        return None;
    }
    let allowed: &[&str] = if *kind == "rejected_by" {
        &["rejected_by", "entity", "at"]
    } else {
        std::slice::from_ref(kind)
    };
    let q = c.object(v, allowed, &[])?;
    Some(match *kind {
        "recorded" => Outcome::Recorded(q.read(c, "recorded", |c, v| c.list(v, recorded))?),
        "rejected_by" => Outcome::RejectedBy {
            constraint: q.text(c, "rejected_by")?,
            entity: q.text(c, "entity"),
            at: q.read(c, "at", |c, v| {
                c.text_as(v, SHAPE, written::time, "a date or an instant, ISO 8601")
            }),
        },
        "visible" => {
            q.flag(c, "visible");
            Outcome::Visible
        }
        "closed" => Outcome::Closed(q.read(c, "closed", |c, v| {
            c.one_of(
                v,
                &[
                    ("no_opening", ClosedWhy::NoOpening),
                    ("not_there", ClosedWhy::NotThere),
                    ("floor", ClosedWhy::Floor),
                ],
            )
        })?),
        _ => Outcome::ClosedBy(q.text(c, "closed_by")?),
    })
}

fn recorded(c: &mut Ctx, v: &Json) -> Option<Recorded> {
    const MARKS: [(&str, Mark); 4] = [
        ("added", Mark::Added),
        ("ended", Mark::Ended),
        ("corrected", Mark::Corrected),
        ("retracted", Mark::Retracted),
    ];
    let q = c.object(
        v,
        &[
            "entity",
            "property",
            "value",
            "added",
            "ended",
            "corrected",
            "retracted",
        ],
        &["entity", "property"],
    )?;
    let mut mark = None;
    for (word, m) in MARKS {
        if q.flag(c, word) {
            if mark.is_some() {
                c.shape("a fact recorded carries at most one mark");
            }
            mark = Some(m);
        }
    }
    Some(Recorded {
        entity: q.text(c, "entity")?,
        property: q.text(c, "property")?,
        value: q.read(c, "value", |c, v| formula::value(c, v, Names::Example)),
        mark,
    })
}
