//! **Every example of the standard's corpus, through the write gate**
//! (D-99, PROOF-32): accepted, or rejected for the rule the example names and
//! for no other — a constraint, or a rule of the form, as the reference
//! calculator does. Its starting facts enter through the gate too (F-67), so
//! that one action for each recorded time gives what the standard expects.

#[path = "../../../c3-evaluator/door/tests/example/mod.rs"]
mod example;
#[allow(dead_code)]
mod started;

use std::path::Path;

use evaluator::door_6;
use example::{by_form, each, seconds};
use kernel::Id;
use model_store::ModelStore;
use model_store::door_1::SetFingerprint;
use model_store::door_16::{Example, ExampleAction};
use reactions_and_clock::door_1 as the_clock;
use started::{Of, Started};
use write_gate::door_1::{After, By, Content, Given, Sent, submit};
use write_gate::{Answer, Reason, Source};

fn run(
    graph: &ModelStore,
    set: &SetFingerprint,
    module: &str,
    e: &Example,
    at: &Path,
) -> Vec<String> {
    let mut of = match Started::new(graph, set, e, at) {
        Ok(of) => of,
        Err(why) => return vec![format!("not started: {why:?}")],
    };
    let mut problems = Vec::new();
    if let Some(a) = &e.action {
        problems.extend(acted(graph, set, module, (e, a), &mut of));
    }
    let asked = door_6::questions(&of.kernel, graph, set, &e.questions, &of.run.names);
    let asked = match asked {
        Ok(asked) => asked,
        Err(e) => return vec![e.to_string()],
    };
    for (q, a) in e.questions.iter().zip(asked) {
        if !a.passed {
            problems.push(format!("{}.{}: {:?}", q.entity, q.property, a.given));
        }
    }
    problems
}

/// What its action came to, otherwise than the example says.
fn acted<'a>(
    graph: &ModelStore,
    set: &SetFingerprint,
    module: &str,
    (e, a): (&'a Example, &'a ExampleAction),
    of: &mut Started<'a>,
) -> Option<String> {
    let named = |n: &Option<String>| n.as_ref().map(|n| of.run.names[n].clone());
    let (actor, approver) = (named(&a.actor), named(&a.approver));
    let given = |f: kernel::Fact| Given {
        entity: f.entity,
        property: f.property,
        value: f.value,
        valid: Some(f.valid),
        kind: f.kind,
        target: f.target,
    };
    let read: Vec<_> = a.facts.iter().map(|f| of.run.fact(f)).collect();
    let facts = read.into_iter().map(|f| given(of.touching(f))).collect();
    let sent = Sent {
        actor: actor.unwrap_or_else(|| example::id(0xffff)),
        task: None,
        approver,
        source: "example".into(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Facts(facts),
    };
    let clock = the_clock::set(seconds(e, &a.recorded));
    let sets = Of(set.clone());
    let mut answers = submit(
        &mut of.kernel,
        graph,
        &sets,
        &clock,
        &By::Doors,
        &[sent],
        After::Stop,
    );
    let answer = answers.pop().expect("one answer");
    match (&a.rejected_by, &answer) {
        (None, Answer::Recorded(_)) => None,
        (Some((by, entity, at)), Answer::Rejected(r)) => {
            let names = |r: &Reason| match &r.by {
                Source::Rule(rule) => by == rule,
                Source::Constraint { address, .. } => {
                    address == by || *address == format!("{module}/{by}")
                }
                Source::Code(_) => false,
            };
            let is = |r: &Reason| {
                let of = |e: &String| r.entity.as_ref() == Some::<&Id>(&of.run.names[e]);
                let then = |t: &String| r.at.as_ref().is_some_and(|x| x.as_str() == t);
                entity.as_ref().is_none_or(of) && at.as_ref().is_none_or(then)
            };
            let as_expected = r.reasons.iter().all(names) && r.reasons.iter().any(is);
            (!as_expected).then(|| format!("rejected by {by}, got {:?}", r.reasons))
        }
        (expected, got) => Some(format!("expected {expected:?}, got {got:?}")),
    }
}

#[test]
fn every_example_has_the_outcome_it_expects() {
    let (mut accepted, mut rejected, mut form, mut computed) = (0, 0, 0, 0);
    let problems = each("write-gate", "standard/", |graph, set, module, e, at| {
        match &e.action {
            Some(a) if by_form(a) => form += 1,
            Some(a) if a.rejected_by.is_some() => rejected += 1,
            Some(_) => accepted += 1,
            None => computed += 1,
        }
        run(graph, set, module, e, at)
    });
    let Some(problems) = problems else { return };
    eprintln!(
        "corpus: {accepted} accepted, {rejected} rejected by a constraint, {form} by a rule of the form, {computed} only computed; {} otherwise than expected",
        problems.len()
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(accepted > 0 && rejected > 0 && form > 0 && computed > 0);
}
