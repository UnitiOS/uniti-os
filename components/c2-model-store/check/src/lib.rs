//! C2 — Model store: **the checks of completeness** — stage 3 of the one
//! compiler ([C2 — for building](../../../../docs/guide/components/c2-model-store.md#the-compiler-inside)).
//!
//! Well formed is not complete (the module text format, principle 7): a
//! half-done draft reads; before it is frozen, every card holds the parts
//! the standard requires (appendix A §2.8) — CONCEPT-1, CONCEPT-3, CALC-4,
//! CALC-37, VALUE-12, VALUE-19 — and every call writes the arguments its
//! form requires (NOTATION-15); of the system's forms of stage 1, a kind of
//! action names its entities' concepts and its parts' properties
//! (`action_kind.1`, `action_kind.3`), and a read rule its concept and its
//! condition (`read_rule.4`; rule 10, `read_rule.2`). Every example holds the
//! parts of its kind (PROOF-2 – PROOF-4, PROOF-10, PROOF-20, FACT-9). Every
//! hole is reported at once, as data.
//!
//! **A card of a form read from a later stage is never complete here**: it
//! is kept as written, and nothing has looked at it (`module.4`). A view is
//! the exception: the linker reads it, as far as this build does.

use model_store_ir::{
    Argument, Body, Card, Example, ExampleKind, Fact, FactKind, Module, Node, Outcome, Status,
};
use model_store_text::Finding;
use std::collections::BTreeMap;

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
            if none(&t.label) {
                lack(check, "the label");
            }
            if none(&t.definition) {
                lack(check, "the definition");
            }
        };
        match &card.body {
            Body::Concept { .. } => {
                named(&mut lack, "CONCEPT-1");
                if no_member(&t.includes) {
                    lack("CONCEPT-1", "what it includes");
                }
                if no_member(&t.excludes) {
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
                if none(&c.message) {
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
            Body::ChangeRule(r) => {
                if r.concept.is_none() {
                    lack("change_rule.4", "the concept it applies to");
                }
                if r.properties.is_none() && r.which_property.is_none() {
                    lack("change_rule.4", "the properties it guards");
                }
                if r.condition.is_none() {
                    lack("change_rule.2", "the condition");
                }
                if none(&r.message) {
                    lack("change_rule.5", "the message");
                }
            }
            Body::Example(e) => example(e, &mut lack),
            // A view is read where the set is known, by the linker, which
            // refuses what this build does not read (slice 2, B-6).
            Body::NotYetRead { form, .. } if form == "view" => {}
            Body::NotYetRead { form, .. } => lack(
                "module.4",
                &format!("the reader of the form `{form}`, of a later stage,"),
            ),
            Body::ActionKind(_) => {}
        }
        calls(card, name, &mut out);
    }
    out
}

/// Text by language, in no language.
fn none(t: &Option<BTreeMap<String, String>>) -> bool {
    t.as_ref().is_none_or(BTreeMap::is_empty)
}

/// "At least one" (CONCEPT-1): a list with no member is none.
fn no_member(t: &Option<BTreeMap<String, Vec<String>>>) -> bool {
    t.as_ref().is_none_or(|t| t.values().all(Vec::is_empty))
}

/// The parts of an example (`form/08` §2.2). One with no status is active.
fn example(e: &Example, lack: &mut dyn FnMut(&'static str, &str)) {
    use ExampleKind as K;
    let mut need = |there: bool, check, what: &str| {
        if !there {
            lack(check, what);
        }
    };
    need(e.kind.is_some(), "PROOF-2", "the kind");
    need(e.title.is_some(), "PROOF-2", "the title");
    need(e.explanation.is_some(), "PROOF-2", "the explanation");
    let Some(kind) = e.kind else { return };
    // A call may be the first thing recorded.
    need(
        e.facts.is_some() || kind == K::Call,
        "PROOF-2",
        "the facts it starts from",
    );
    let questions = e.questions.as_deref().unwrap_or_default();
    match kind {
        K::Compute | K::Sees => need(!questions.is_empty(), "PROOF-3", "the question"),
        K::Accept | K::Reject => {
            need(e.action.is_some(), "PROOF-4", "the action tried");
            let result = e.action.as_ref().and_then(|a| a.result.as_ref());
            let (fits, what) = if kind == K::Accept {
                (matches!(result, Some(Outcome::Accepted)), "`accepted`")
            } else {
                let rejected = matches!(result, Some(Outcome::RejectedBy { .. }));
                (rejected, "the rule that rejects it")
            };
            need(
                fits,
                "PROOF-4",
                &format!("the result of the action, {what},"),
            );
        }
        K::Call => {
            let call = e.call.as_ref();
            need(call.is_some(), "PROOF-2", "the call");
            let kind = call.and_then(|c| c.action_kind.as_ref());
            need(kind.is_some(), "PROOF-2", "the kind of action called");
            let result = call.and_then(|c| c.result.as_ref());
            need(result.is_some(), "PROOF-2", "the result of the call");
        }
    }
    need(
        kind != K::Sees || e.reader.is_some(),
        "PROOF-2",
        "who reads",
    );
    for (n, q) in questions.iter().enumerate() {
        let mut part = |there: bool, what: &str| {
            need(there, "PROOF-3", &format!("{what} of question {}", n + 1));
        };
        part(q.entity.is_some(), "the entity");
        part(q.property.is_some() || kind == K::Sees, "the property");
        part(q.t.is_some(), "T");
        part(q.r.is_some(), "R");
        part(q.result.is_some(), "the result");
    }
    let start = e.facts.as_ref();
    let dated = start.is_some_and(|f| f.recorded.is_some());
    let rows = start.and_then(|f| f.rows.as_ref());
    let tried = e.action.as_ref().and_then(|a| a.facts.as_ref());
    for f in rows.into_iter().flatten() {
        let recorded = dated || f.recorded.is_some();
        need(
            recorded,
            "PROOF-10",
            &format!("the recorded time of {}", f.label),
        );
        fact(f, &mut need);
    }
    for f in tried.into_iter().flatten() {
        fact(f, &mut need);
    }
    if let Some(a) = &e.action {
        need(
            a.recorded.is_some(),
            "PROOF-10",
            "the recorded time of the action",
        );
    }
    need(
        e.status != Some(Status::Replaced) || e.reason.is_some(),
        "PROOF-20",
        "the reason it is replaced",
    );
}

fn fact(f: &Fact, need: &mut impl FnMut(bool, &'static str, &str)) {
    let name = &f.label;
    need(
        f.valid.is_some(),
        "PROOF-10",
        &format!("the valid time of {name}"),
    );
    need(
        f.kind.is_none() || f.target.is_some(),
        "FACT-9",
        &format!("the target of {name}"),
    );
    let without = matches!(
        f.kind,
        Some(FactKind::Ending | FactKind::Retraction | FactKind::Redaction)
    );
    need(
        without || f.value.is_some(),
        "FACT-2",
        &format!("the value of {name}"),
    );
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
        Body::ChangeRule(r) => nodes.extend(&r.condition),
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
        n.each(&mut |n| {
            let Node::Call {
                name: op,
                args,
                named,
            } = n
            else {
                return;
            };
            if !whole(op, args, named.as_ref()) {
                out.push(Finding {
                    check: "NOTATION-15",
                    path: format!("content.{name}"),
                    message: format!("the call of {op:?} lacks an argument its form requires"),
                });
            }
        });
    }
}

/// Whether a call of an operation of the form writes every argument its form
/// requires (NOTATION-15).
pub fn whole(op: &str, args: &[Argument], named: Option<&BTreeMap<String, Argument>>) -> bool {
    let Some((counts, required)) = arguments(op) else {
        return true;
    };
    let there = |r: &str| named.is_some_and(|n| n.contains_key(r));
    counts.contains(&args.len()) && required.iter().all(|r| there(r))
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
