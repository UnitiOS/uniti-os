//! Values, units, value types, and formula trees (the module text format,
//! "Values" and "Formulas"; checks `formula.1` – `formula.6`, `iterate.1`,
//! `functions.1`; the standard's NOTATION-15 and CONCEPT-5).

use crate::ctx::{Ctx, NO_WRITTEN};
use crate::written;
use model_store_ir::{
    Argument, BinaryOp, Direction, Json, Node, Powers, TypeKind, Value, ValueType,
};
use std::collections::BTreeMap;

/// The kinds of name a value may be, beside a fixed value.
#[derive(Clone, Copy)]
pub enum Names {
    /// In a formula: none.
    None,
    /// The default of a setting: a choice.
    Choice,
    /// In an example: a choice, an entity, a concept.
    Example,
}

pub fn value(c: &mut Ctx, x: &Json, names: Names) -> Option<Value> {
    let Json::Object(parts) = x else {
        c.shape("expected a value");
        return None;
    };
    let mut kinds = vec!["number", "percent", "text", "yes_no", "date", "instant"];
    match names {
        Names::None => {}
        Names::Choice => kinds.push("choice"),
        Names::Example => kinds.extend(["choice", "entity", "concept"]),
    }
    let found: Vec<&str> = parts
        .iter()
        .map(|(k, _)| k.as_str())
        .filter(|k| kinds.contains(k))
        .collect();
    let [kind] = found.as_slice() else {
        let all: Vec<&str> = parts.iter().map(|(k, _)| k.as_str()).collect();
        c.shape(format!("a value has exactly one kind, found {all:?}"));
        return None;
    };
    let extra: &[&str] = match *kind {
        "number" => &["number", "unit"],
        "text" => &["text", "lang"],
        k => &[k][..],
    };
    let extra: Vec<&str> = extra.to_vec();
    let p = c.object(x, &extra, &[kind])?;
    let fixed = |c: &mut Ctx, ok: fn(&str) -> bool, what: &str| {
        p.read(c, kind, |c, v| c.text_as(v, crate::ctx::SHAPE, ok, what))
    };
    Some(match *kind {
        "number" => Value::Number {
            number: fixed(c, written::number, "a number")?,
            unit: p.read(c, "unit", unit),
        },
        "percent" => Value::Percent(fixed(c, written::number, "a number")?),
        "text" => Value::Text {
            text: p.text(c, "text")?,
            lang: p.read(c, "lang", |c, v| {
                let lang = c.text(v)?;
                c.language(&lang);
                Some(lang)
            }),
        },
        "yes_no" => Value::YesNo(p.read(c, "yes_no", |c, v| c.yes_no(v))?),
        "date" => Value::Date(fixed(c, written::date, "a date, ISO 8601")?),
        "instant" => Value::Instant(fixed(
            c,
            written::instant,
            "an instant, ISO 8601 to the second with its offset",
        )?),
        "choice" => Value::Choice(p.text(c, "choice")?),
        "entity" => Value::Entity(p.text(c, "entity")?),
        _ => Value::Concept(p.text(c, "concept")?),
    })
}

/// Each code or name with its power: a whole number, never zero.
pub fn powers(c: &mut Ctx, x: &Json) -> Option<Powers> {
    c.map(x, |c, _, v| {
        let t = c.text(v)?;
        let p = written::power(&t);
        if p.is_none() {
            c.shape(format!("a power is a whole number, never zero: {t:?}"));
        }
        p
    })
}

/// A unit has a code above the line (`formula.3`).
pub fn unit(c: &mut Ctx, x: &Json) -> Option<Powers> {
    let u = powers(c, x)?;
    if !u.values().any(|p| *p > 0) {
        c.bad(
            "formula.3",
            "a unit has a code above the line; an empty unit is left out",
        );
    }
    Some(u)
}

const QUANTITIES: &[&str] = &["money", "duration", "mass", "length"];

/// A value type. `intermediate`: a helper's result, which may also be a
/// collection, a record, or a range, and needs no direction.
pub fn value_type(c: &mut Ctx, x: &Json, intermediate: bool) -> Option<ValueType> {
    let p = c.object(
        x,
        &["type", "to", "quantity", "direction", "many"],
        &["type"],
    )?;
    let mut kinds = vec![
        ("text", TypeKind::Text),
        ("number", TypeKind::Number),
        ("yes_no", TypeKind::YesNo),
        ("date", TypeKind::Date),
        ("instant", TypeKind::Instant),
        ("choice", TypeKind::Choice),
        ("reference", TypeKind::Reference),
    ];
    if intermediate {
        kinds.extend([
            ("collection", TypeKind::Collection),
            ("record", TypeKind::Record),
            ("range", TypeKind::Range),
        ]);
    }
    let kind = p.read(c, "type", |c, v| c.one_of(v, &kinds))?;
    let to = p.text(c, "to");
    let quantity = p.read(c, "quantity", powers);
    let direction = p.read(c, "direction", |c, v| {
        c.one_of(
            v,
            &[
                ("increase", Direction::Increase),
                ("decrease", Direction::Decrease),
                ("no_direction", Direction::NoDirection),
                ("position", Direction::Position),
            ],
        )
    });
    let many = p.flag(c, "many");
    // The standard's rules on a value type (appendix A §2.8, CONCEPT-5).
    let points = matches!(kind, TypeKind::Reference | TypeKind::Choice);
    if points != p.has("to") {
        c.bad(
            "CONCEPT-5",
            "`to` is written with a reference or a choice, and only then",
        );
    }
    if to.as_deref().is_some_and(|t| !written::type_target(t)) {
        c.bad("CONCEPT-5", "`to` is not written as a name");
    }
    if kind != TypeKind::Number && (p.has("quantity") || p.has("direction")) {
        c.bad("CONCEPT-5", "`quantity` and `direction` only with a number");
    }
    if kind == TypeKind::Number && !intermediate && !p.has("direction") {
        c.bad(
            "CONCEPT-5",
            "a number of a property or a computed rule has a direction",
        );
    }
    if let Some(q) = &quantity
        && let Some(bad) = q.keys().find(|k| !QUANTITIES.contains(&k.as_str()))
    {
        c.bad(
            "CONCEPT-5",
            format!("{bad:?} is not a quantity: money, duration, mass, or length"),
        );
    }
    Some(ValueType {
        kind,
        to,
        quantity,
        direction,
        many,
    })
}

/// The forms of a core operation's call (appendix A §2.7, NOTATION-15): the
/// ways its plain arguments may be written, and its named arguments with
/// their kind and whether each is required. `u` a formula, `k` a concept's
/// name, `p` a binding of one name, `p2` of two, `s` a unit.
pub struct CallForm {
    pub positional: &'static [&'static str],
    pub named: &'static [(&'static str, &'static str, bool)],
    /// The form that must be stated to use it, for an extension.
    pub extension: Option<&'static str>,
}

const fn core(
    positional: &'static [&'static str],
    named: &'static [(&'static str, &'static str, bool)],
) -> CallForm {
    CallForm {
        positional,
        named,
        extension: None,
    }
}

const fn ext(
    form: &'static str,
    positional: &'static [&'static str],
    named: &'static [(&'static str, &'static str, bool)],
) -> CallForm {
    CallForm {
        positional,
        named,
        extension: Some(form),
    }
}

const PRECISION: &[(&str, &str, bool)] = &[("to", "u", true)];

pub fn call_form(name: &str) -> Option<CallForm> {
    Some(match name {
        "all" => core(&["k", "k p"], &[]),
        "single" | "count" | "exists" | "unit_of" | "before_action" | "not_computable" => {
            core(&["u"], &[])
        }
        "each" | "each_merged" | "all_match" | "any_match" => core(&["u p"], &[]),
        "group" => core(&["u"], &[("by", "p", true)]),
        "sum" => core(&["u", "u p"], &[]),
        "min" | "max" => core(&["u", "u p", "u u"], &[]),
        "power" | "range" | "overlap" | "at" | "append" => core(&["u u"], &[]),
        "floor_multiple" => core(&["u"], &[("of", "u", true)]),
        "difference" => core(&["u u s"], &[]),
        "span" => core(&["u s"], &[]),
        "split" => core(&["u"], &[("step", "u", true)]),
        "history" => core(&["u"], &[("in", "u", true)]),
        "convert" => core(&["u"], &[("to", "s", true)]),
        "fold" => core(
            &["u"],
            &[
                ("order_by", "p", false),
                ("descending", "u", false),
                ("initial", "u", true),
                ("step", "p2", true),
            ],
        ),
        "iterate" => ext(
            "iterate",
            &[""],
            &[
                ("initial", "u", true),
                ("step", "p", true),
                ("until", "p", true),
                ("limit", "u", true),
            ],
        ),
        "length" => ext("text_operations", &["u"], &[]),
        // D-160: an instant as text in a zone.
        "text" => ext("text_operations", &["u"], &[("zone", "u", false)]),
        "cut" => ext(
            "text_operations",
            &["u"],
            &[("from", "u", true), ("count", "u", true)],
        ),
        "join" => ext("text_operations", &["u"], &[("with", "u", true)]),
        "contains" => ext("text_operations", &["u u"], &[]),
        "root" => ext("functions", &["u u"], PRECISION),
        "exp" | "ln" | "sin" | "cos" | "atan" => ext("functions", &["u"], PRECISION),
        "pi" => ext("functions", &[""], PRECISION),
        "filter" => ext("order_and_filter", &["u p"], &[]),
        _ => return None,
    })
}

/// The named arguments of the format (`formula.6`).
const NAMED: &[&str] = &[
    "by",
    "of",
    "in",
    "to",
    "order_by",
    "initial",
    "step",
    "descending",
    "until",
    "limit",
    "from",
    "count",
    "with",
    "zone",
];

/// The parts of the action read on `this_action` that need the form
/// `action_parts`; `recorded`, the time the action is recorded, is F-22.
const ACTION_PARTS: &[&str] = &["kind", "task", "on_behalf_of", "recorded"];

/// The state before the action, and the action itself, are read only in a
/// constraint (CALC-40), and who acts in a change rule too (F-56): a helper
/// they use is given them as arguments.
fn only_in_a_constraint(c: &mut Ctx, what: &str) {
    if !c.constraint {
        c.bad("CALC-40", format!("{what} is written only in a constraint"));
    }
}

/// A formula tree. Reading never stops: a node that cannot be read is a
/// hole, and its finding says why.
pub fn node(c: &mut Ctx, x: &Json) -> Node {
    c.used.insert("formula");
    let Some(op) = x.get("op").and_then(Json::as_text) else {
        c.shape("expected a formula node with its op");
        return Node::Hole;
    };
    let read_node = |c: &mut Ctx, p: &crate::ctx::Parts, key: &str| {
        p.read(c, key, |c, v| Some(node(c, v)))
            .unwrap_or(Node::Hole)
    };
    let boxed = |c: &mut Ctx, p: &crate::ctx::Parts, key: &str| Box::new(read_node(c, p, key));
    let simple = |c: &mut Ctx, n: Node| {
        c.object(x, &["op"], &[]);
        n
    };
    if let Some(b) = BinaryOp::ALL.iter().find(|b| b.word() == op) {
        let Some(p) = c.object(x, &["op", "a", "b"], &["a", "b"]) else {
            return Node::Hole;
        };
        return Node::Binary {
            op: *b,
            a: boxed(c, &p, "a"),
            b: boxed(c, &p, "b"),
        };
    }
    match op {
        "value" => {
            let Some(p) = c.object(x, &["op", "value"], &["value"]) else {
                return Node::Hole;
            };
            let v = p.read(c, "value", |c, v| value(c, v, Names::None));
            if let Some(Value::Number { number: n, .. } | Value::Percent(n)) = &v
                && n.starts_with('-')
            {
                c.bad(
                    "formula.4",
                    "a number written in a formula is never negative: use the op negate",
                );
            }
            v.map(Node::Value).unwrap_or(Node::Hole)
        }
        "name" => {
            let Some(p) = c.object(x, &["op", "name"], &["name"]) else {
                return Node::Hole;
            };
            match p.read(c, "name", |c, v| c.text(v)) {
                Some(n) => {
                    if !written::free_name(&n) {
                        c.at("name", |c| {
                            c.bad("formula.1", format!("not written as a name: {n:?}"))
                        });
                    }
                    Node::Name(n)
                }
                None => Node::Hole,
            }
        }
        "this" => simple(c, Node::This),
        "T" => simple(c, Node::T),
        "this_action" => {
            only_in_a_constraint(c, "this_action");
            simple(c, Node::ThisAction)
        }
        "contributions" => simple(c, Node::Contributions),
        "reader" | "question_time" | "subject" | "subject_key" => {
            if !c.own_values.contains(&op) {
                c.bad(
                "formula.5",
                format!("{op:?} is written only in the formulas of a read rule, a workflow, a reading, a view, or the navigation"),
            );
            }
            simple(
                c,
                match op {
                    "reader" => Node::Reader,
                    "question_time" => Node::QuestionTime,
                    "subject" => Node::Subject,
                    _ => Node::SubjectKey,
                },
            )
        }
        "get" => {
            let Some(p) = c.object(x, &["op", "from", "name", "args"], &["from", "name"]) else {
                return Node::Hole;
            };
            let from = boxed(c, &p, "from");
            let name = p.read(c, "name", |c, v| c.text(v));
            let args = p.read(c, "args", |c, v| c.list(v, |c, m| Some(node(c, m))));
            let Some(name) = name else {
                return Node::Hole;
            };
            if !written::name(&name) {
                c.at("name", |c| {
                    c.bad("formula.1", format!("not written as a name: {name:?}"))
                });
            }
            if *from == Node::ThisAction && ACTION_PARTS.contains(&name.as_str()) {
                c.used.insert("action_parts");
            }
            Node::Get { from, name, args }
        }
        "call" => call(c, x),
        "helper" => {
            let Some(p) = c.object(x, &["op", "name", "args"], &["name", "args"]) else {
                return Node::Hole;
            };
            let name = p.read(c, "name", |c, v| c.text(v));
            let args = p
                .read(c, "args", |c, v| c.list(v, |c, m| Some(node(c, m))))
                .unwrap_or_default();
            let Some(name) = name else {
                return Node::Hole;
            };
            if !written::free_name(&name) {
                c.at("name", |c| {
                    c.bad("formula.1", format!("not written as a name: {name:?}"))
                });
            }
            Node::Helper { name, args }
        }
        "negate" | "not" => {
            let Some(p) = c.object(x, &["op", "x"], &["x"]) else {
                return Node::Hole;
            };
            let inner = boxed(c, &p, "x");
            if op == "negate" {
                Node::Negate(inner)
            } else {
                Node::Not(inner)
            }
        }
        "if" => {
            let Some(p) = c.object(
                x,
                &["op", "condition", "then", "else"],
                &["condition", "then", "else"],
            ) else {
                return Node::Hole;
            };
            Node::If {
                condition: boxed(c, &p, "condition"),
                then: boxed(c, &p, "then"),
                otherwise: boxed(c, &p, "else"),
            }
        }
        "with" | "let" => {
            let (first, check): (&str, fn(&str) -> bool) = if op == "with" {
                ("record", written::name)
            } else {
                ("body", written::local)
            };
            let required = ["name", "value", first];
            let Some(p) = c.object(x, &["op", "name", "value", first], &required) else {
                return Node::Hole;
            };
            let name = p.read(c, "name", |c, v| c.text(v));
            let value = boxed(c, &p, "value");
            let other = boxed(c, &p, first);
            let Some(name) = name else {
                return Node::Hole;
            };
            if !check(&name) {
                c.at("name", |c| {
                    c.bad("formula.1", format!("not written as a name: {name:?}"))
                });
            }
            if op == "with" {
                Node::With {
                    record: other,
                    name,
                    value,
                }
            } else {
                Node::Let {
                    name,
                    value,
                    body: other,
                }
            }
        }
        "record" => {
            let Some(p) = c.object(x, &["op", "parts"], &["parts"]) else {
                return Node::Hole;
            };
            let parts = p
                .read(c, "parts", |c, v| {
                    c.list(v, |c, m| {
                        let q = c.object(m, &["name", "value"], &["name", "value"])?;
                        let name = q.read(c, "name", |c, v| c.text(v))?;
                        if !written::name(&name) {
                            c.bad("formula.1", format!("not written as a name: {name:?}"));
                        }
                        Some((name, read_node(c, &q, "value")))
                    })
                })
                .unwrap_or_default();
            let mut seen = std::collections::BTreeSet::new();
            for (name, _) in &parts {
                if !seen.insert(name) {
                    c.at("parts", |c| {
                        c.bad(
                            "formula.2",
                            format!("the parts of a record have different names: {name:?}"),
                        )
                    });
                }
            }
            Node::Record(parts)
        }
        "list" => {
            let Some(p) = c.object(x, &["op", "members"], &["members"]) else {
                return Node::Hole;
            };
            Node::List(
                p.read(c, "members", |c, v| c.list(v, |c, m| Some(node(c, m))))
                    .unwrap_or_default(),
            )
        }
        other => {
            c.shape(format!("unknown op: {other:?}"));
            Node::Hole
        }
    }
}

fn call(c: &mut Ctx, x: &Json) -> Node {
    let Some(p) = c.object(x, &["op", "name", "args", "named"], &["name", "args"]) else {
        return Node::Hole;
    };
    let name = p.read(c, "name", |c, v| c.text(v));
    let args = p
        .read(c, "args", |c, v| c.list(v, |c, m| Some(argument(c, m))))
        .unwrap_or_default();
    let named = p.read(c, "named", |c, v| {
        c.map(v, |c, k, a| {
            if !NAMED.contains(&k) {
                c.bad("formula.6", format!("{k:?} is not a named argument"));
            }
            Some(argument(c, a))
        })
    });
    let Some(name) = name else {
        return Node::Hole;
    };
    if name == "before_action" {
        only_in_a_constraint(c, "before_action");
    }
    let Some(form) = call_form(&name) else {
        c.at("name", |c| c.shape(format!("{name:?} is not an operation")));
        return Node::Hole;
    };
    if let Some(ext) = form.extension {
        c.used.insert(ext);
    }
    let named_map = named.clone().unwrap_or_default();
    if named_map.contains_key("descending") {
        c.used.insert("order_and_filter");
    }
    written_call(c, &name, &form, &args, &named_map);
    fixed_parts(c, &name, &named_map);
    Node::Call { name, args, named }
}

fn kind_of(a: &Argument) -> &'static str {
    match a {
        Argument::Bind { names, .. } => match names.len() {
            1 => "p",
            2 => "p2",
            _ => "?",
        },
        Argument::Unit(_) => "s",
        Argument::Node(Node::Name(_)) => "k",
        Argument::Node(_) => "u",
    }
}

fn fits(kind: &str, a: &Argument) -> bool {
    let found = kind_of(a);
    if kind == "u" {
        found == "u" || found == "k"
    } else {
        found == kind
    }
}

/// NOTATION-15: what is written of a call fits its form. An argument not
/// written yet is the compiler's to find (principle 7).
fn written_call(
    c: &mut Ctx,
    name: &str,
    form: &CallForm,
    args: &[Argument],
    named: &BTreeMap<String, Argument>,
) {
    let positional_ok = form.positional.iter().any(|f| {
        let kinds: Vec<&str> = f.split_whitespace().collect();
        kinds.len() >= args.len() && kinds.iter().zip(args).all(|(k, a)| fits(k, a))
    });
    let named_ok = named.iter().all(|(k, a)| {
        form.named
            .iter()
            .any(|(n, kind, _)| n == k && fits(kind, a))
    });
    let history_ok =
        name != "history" || matches!(args.first(), None | Some(Argument::Node(Node::Get { .. })));
    if !(positional_ok && named_ok && history_ok) {
        c.bad(
            "NOTATION-15",
            format!("the call of {name:?} writes an argument its form does not take, or of the wrong kind"),
        );
    }
}

fn fixed<'a>(named: &'a BTreeMap<String, Argument>, key: &str) -> Option<&'a Value> {
    match named.get(key) {
        Some(Argument::Node(Node::Value(v))) => Some(v),
        _ => None,
    }
}

/// What an extension asks to be written in the formula itself, as a fixed
/// value: the limit of steps, the precision, and `descending`.
fn fixed_parts(c: &mut Ctx, name: &str, named: &BTreeMap<String, Argument>) {
    if name == "iterate" && named.contains_key("limit") {
        let ok = matches!(fixed(named, "limit"),
            Some(Value::Number { number, unit: None }) if written::whole(number));
        if !ok {
            c.bad(
                "iterate.1",
                "the limit of steps is a whole number above zero, written in the formula",
            );
        }
    }
    let precision = matches!(call_form(name).and_then(|f| f.extension), Some("functions"));
    if precision && named.contains_key("to") {
        let ok = matches!(fixed(named, "to"),
            Some(Value::Number { number, .. }) if number != "0" && !number.starts_with('-'));
        if !ok {
            c.bad(
                "functions.1",
                "the precision is a number above zero, written in the formula",
            );
        }
    }
    if named.contains_key("descending") && fixed(named, "descending") != Some(&Value::YesNo(true)) {
        c.bad(
            NO_WRITTEN,
            "descending is written only as yes; left out otherwise",
        );
    }
}

/// An argument of a core operation: a node, a binding, or a unit
/// (`formula.6`).
fn argument(c: &mut Ctx, x: &Json) -> Argument {
    if x.get("bind").is_some() {
        let Some(p) = c.object(x, &["bind", "body"], &["bind", "body"]) else {
            return Argument::Node(Node::Hole);
        };
        let names = p
            .read(c, "bind", |c, v| {
                c.list(v, |c, m| {
                    let n = c.text(m)?;
                    if !written::local(&n) {
                        c.bad("formula.1", format!("not written as a local name: {n:?}"));
                    }
                    Some(n)
                })
            })
            .unwrap_or_default();
        let body = p
            .read(c, "body", |c, v| Some(node(c, v)))
            .unwrap_or(Node::Hole);
        Argument::Bind { names, body }
    } else if x.get("unit").is_some() {
        let Some(p) = c.object(x, &["unit"], &["unit"]) else {
            return Argument::Node(Node::Hole);
        };
        Argument::Unit(p.read(c, "unit", unit).unwrap_or_default())
    } else if x.get("op").is_some() {
        Argument::Node(node(c, x))
    } else {
        c.bad("formula.6", "an argument is a node, a binding, or a unit");
        Argument::Node(Node::Hole)
    }
}
