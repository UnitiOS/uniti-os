//! C2 — Model store: **the checks of completeness** — stage 3 of the one
//! compiler ([C2 — for building](../../../../specification/implementation/components/c2-model-store.md#the-compiler-inside)).
//!
//! Well formed is not complete (the module text format, principle 7): a
//! half-done draft reads; before it is frozen, every card holds the parts
//! the standard requires (appendix A §2.8) — CONCEPT-1, CONCEPT-3, CALC-4,
//! CALC-37, VALUE-12, VALUE-19 — and every call writes the arguments its
//! form requires (NOTATION-15); of the system's forms of stage 1, a kind of
//! action names its entities' concepts and its parts' properties
//! (`action_kind.1`, `action_kind.3`), and a read rule its concept and its
//! condition (`read_rule.4`; rule 10, `read_rule.2`). Every hole is reported
//! at once, as data.

use model_store_ir::{Argument, Body, Card, Module, Node, Outcome};
use model_store_text::Finding;

/// What a module version lacks before it can be frozen; empty if complete.
pub fn complete(m: &Module) -> Vec<Finding> {
    let mut out = Vec::new();
    for (name, card) in m.cards.iter().flatten() {
        let mut lack = |check: &'static str, what: &str| {
            out.push(Finding {
                check,
                path: format!("content.{name}"),
                message: format!("{what} is missing"),
            });
        };
        let t = &card.text;
        let named = |lack: &mut dyn FnMut(&'static str, &str), check| {
            if t.label.is_none() {
                lack(check, "the label");
            }
            if t.definition.is_none() {
                lack(check, "the definition");
            }
        };
        match &card.body {
            Body::Concept { .. } => {
                named(&mut lack, "CONCEPT-1");
                if t.includes.is_none() {
                    lack("CONCEPT-1", "what it includes");
                }
                if t.excludes.is_none() {
                    lack("CONCEPT-1", "what it excludes");
                }
            }
            Body::Property(p) => {
                named(&mut lack, "CONCEPT-3");
                if p.personal.is_none() {
                    lack("CONCEPT-3", "the mark of personal data");
                }
                if p.value_type.is_none() {
                    lack("CONCEPT-3", "the value type");
                }
            }
            Body::ChoiceList { kind, choices, .. } => {
                named(&mut lack, "VALUE-19");
                if kind.is_none() {
                    lack("VALUE-12", "open, closed, or a code list");
                }
                if choices.is_none() {
                    lack("VALUE-12", "the choices");
                }
            }
            Body::Choice { list } => {
                if list.is_none() {
                    lack("CALC-4", "the list it is added to");
                }
            }
            Body::Computed(c) => {
                named(&mut lack, "CALC-4");
                if c.rule.personal.is_none() {
                    lack("CALC-4", "the mark of personal data");
                }
                if c.concept.is_none() {
                    lack("CALC-4", "the concept");
                }
                if c.result.is_none() {
                    lack("CALC-4", "the value type of the result");
                }
                if c.open.is_none() {
                    lack("CALC-4", "open or closed");
                }
                if c.rule.formula.is_none() {
                    lack("CALC-4", "the formula");
                }
            }
            Body::Helper(h) => {
                if h.result.is_none() {
                    lack("CALC-4", "the value type of the result");
                }
                if h.rule.formula.is_none() {
                    lack("CALC-4", "the formula");
                }
            }
            Body::Constraint(c) => {
                named(&mut lack, "CALC-37");
                if c.message.is_none() {
                    lack("CALC-37", "the message");
                }
                if c.concept.is_none() {
                    lack("CALC-37", "the concept");
                }
                if c.rule.formula.is_none() {
                    lack("CALC-37", "the formula");
                }
            }
            Body::Contribution(c) => {
                if c.to.is_none() {
                    lack("CALC-4", "what it adds to");
                }
                if c.rule.formula.is_none() {
                    lack("CALC-4", "the formula");
                }
            }
            Body::ActionKind(k) if !k.as_written => {
                for (entity, e) in k.entities.iter().flatten() {
                    if e.is.is_none() {
                        lack(
                            "action_kind.1",
                            &format!("whether {entity} is new or existing"),
                        );
                    }
                    if e.concept.is_none() && e.which_concept.is_none() {
                        lack("action_kind.1", &format!("the concept of {entity}"));
                    }
                }
                for (part, g) in k.given.iter().flatten() {
                    if g.entity.is_none() {
                        lack("action_kind.3", &format!("the entity {part} is about"));
                    }
                    if g.property.is_none() && g.which_property.is_none() {
                        lack("action_kind.3", &format!("the property {part} gives"));
                    }
                }
            }
            Body::ReadRule(r) => {
                if r.concept.is_none() {
                    lack("read_rule.4", "the concept it applies to");
                }
                // Rule 10: a card with no condition opens nothing.
                if r.condition.is_none() {
                    lack("read_rule.2", "the condition");
                }
            }
            Body::ActionKind(_) | Body::Example(_) | Body::NotYetRead { .. } => {}
        }
        calls(card, name, &mut out);
    }
    out
}

/// NOTATION-15: every call writes every argument its form requires.
fn calls(card: &Card, name: &str, out: &mut Vec<Finding>) {
    let mut nodes: Vec<&Node> = Vec::new();
    match &card.body {
        Body::Computed(c) => nodes.extend(&c.rule.formula),
        Body::Helper(h) => nodes.extend(&h.rule.formula),
        Body::Constraint(c) => nodes.extend(&c.rule.formula),
        Body::Contribution(c) => nodes.extend(&c.rule.formula),
        Body::ReadRule(r) => nodes.extend(&r.condition),
        Body::Example(e) => {
            for q in e.questions.iter().flatten() {
                nodes.extend(q.args.iter().flatten());
                if let Some(Outcome::Value(n)) = &q.result {
                    nodes.push(n);
                }
            }
        }
        _ => {}
    }
    for n in nodes {
        walk(n, &mut |n| {
            let Node::Call {
                name: op,
                args,
                named,
            } = n
            else {
                return;
            };
            let Some((counts, required)) = arguments(op) else {
                return;
            };
            let named_keys: Vec<&str> = named.iter().flatten().map(|(k, _)| k.as_str()).collect();
            let missing_named = required.iter().find(|r| !named_keys.contains(r));
            if !counts.contains(&args.len()) || missing_named.is_some() {
                out.push(Finding {
                    check: "NOTATION-15",
                    path: format!("content.{name}"),
                    message: format!("the call of {op:?} lacks an argument its form requires"),
                });
            }
        });
    }
}

/// The numbers of plain arguments a call may have, and its required named
/// arguments (appendix A §2.7, as the form readers' table of call forms).
type Arguments = (&'static [usize], &'static [&'static str]);

fn arguments(op: &str) -> Option<Arguments> {
    const ONE: &[usize] = &[1];
    const TWO: &[usize] = &[2];
    const ONE_OR_TWO: &[usize] = &[1, 2];
    const NONE: &[usize] = &[0];
    const PRECISION: &[&str] = &["to"];
    let found: Arguments = match op {
        "all" | "sum" | "min" | "max" => (ONE_OR_TWO, &[]),
        "single" | "count" | "exists" | "unit_of" | "before_action" | "not_computable"
        | "length" | "text" => (ONE, &[]),
        "each" | "each_merged" | "all_match" | "any_match" | "filter" => (TWO, &[]),
        "exp" | "ln" | "sin" | "cos" | "atan" => (ONE, PRECISION),
        "root" => (TWO, PRECISION),
        "pi" => (NONE, PRECISION),
        "power" | "range" | "overlap" | "at" | "append" | "contains" | "span" => (TWO, &[]),
        "difference" => (&[3], &[]),
        "group" => (ONE, &["by"]),
        "floor_multiple" => (ONE, &["of"]),
        "split" => (ONE, &["step"]),
        "history" => (ONE, &["in"]),
        "convert" => (ONE, &["to"]),
        "fold" => (ONE, &["initial", "step"]),
        "iterate" => (NONE, &["initial", "step", "until", "limit"]),
        "cut" => (ONE, &["from", "count"]),
        "join" => (ONE, &["with"]),
        _ => return None,
    };
    Some(found)
}

fn walk<'a>(n: &'a Node, f: &mut impl FnMut(&'a Node)) {
    f(n);
    let arg = |a: &'a Argument, f: &mut dyn FnMut(&'a Node)| match a {
        Argument::Node(n) | Argument::Bind { body: n, .. } => f(n),
        Argument::Unit(_) => {}
    };
    match n {
        Node::Get { from, args, .. } => {
            walk(from, f);
            for a in args.iter().flatten() {
                walk(a, f);
            }
        }
        Node::Call { args, named, .. } => {
            let mut inner: Vec<&'a Node> = Vec::new();
            for a in args.iter().chain(named.iter().flatten().map(|(_, a)| a)) {
                arg(a, &mut |n| inner.push(n));
            }
            for n in inner {
                walk(n, f);
            }
        }
        Node::Helper { args, .. } | Node::List(args) => {
            for a in args {
                walk(a, f);
            }
        }
        Node::Negate(x) | Node::Not(x) => walk(x, f),
        Node::Binary { a, b, .. } => {
            walk(a, f);
            walk(b, f);
        }
        Node::If {
            condition,
            then,
            otherwise,
        } => {
            walk(condition, f);
            walk(then, f);
            walk(otherwise, f);
        }
        Node::With { record, value, .. } => {
            walk(record, f);
            walk(value, f);
        }
        Node::Let { value, body, .. } => {
            walk(value, f);
            walk(body, f);
        }
        Node::Record(parts) => {
            for (_, v) in parts {
                walk(v, f);
            }
        }
        _ => {}
    }
}
