//! **Every action of the standard's corpus, through the write gate**
//! (D-99, PROOF-32): accepted, or rejected for the rule the example names and
//! for no other — a constraint, or a rule of the form, as the reference
//! calculator does.

#[path = "../../../c3-evaluator/door/tests/example/mod.rs"]
mod example;

use std::path::Path;

use evaluator::door_6;
use example::{by_form, each, prepare, seconds};
use kernel::{Id, Kernel};
use model_store::ModelStore;
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::door_16::Example;
use reactions_and_clock::door_1 as the_clock;
use write_gate::door_1::{After, By, Content, Given, Sent, submit};
use write_gate::{Answer, Reason, Source};

/// The set of an example, named beside its kernel.
struct Of(SetFingerprint);

impl SetResolver<Kernel> for Of {
    type Error = std::convert::Infallible;

    fn set(&self, _: &Kernel, _: At) -> Result<Option<SetFingerprint>, Self::Error> {
        Ok(Some(self.0.clone()))
    }
}

fn run(
    graph: &ModelStore,
    set: &SetFingerprint,
    module: &str,
    e: &Example,
    at: &Path,
) -> Vec<String> {
    let Some(a) = &e.action else {
        return Vec::new();
    };
    let (mut kernel, mut run) = prepare(graph, set, e, at);
    let named = |n: &Option<String>| n.as_ref().map(|n| run.names[n].clone());
    let (actor, approver) = (named(&a.actor), named(&a.approver));
    let given = |f: kernel::Fact| Given {
        entity: f.entity,
        property: f.property,
        value: f.value,
        valid: Some(f.valid),
        kind: f.kind,
        target: f.target,
    };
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
        content: Content::Facts(a.facts.iter().map(|f| given(run.fact(f))).collect()),
    };
    let clock = the_clock::set(seconds(e, &a.recorded));
    let sets = Of(set.clone());
    let mut answers = submit(
        &mut kernel,
        graph,
        &sets,
        &clock,
        &By::Doors,
        &[sent],
        After::Stop,
    );
    let answer = answers.pop().expect("one answer");
    let mut problems = Vec::new();
    match (&a.rejected_by, &answer) {
        (None, Answer::Recorded(_)) => {}
        (Some((by, entity, at)), Answer::Rejected(r)) => {
            let names = |r: &Reason| match &r.by {
                Source::Rule(rule) => by == rule,
                Source::Constraint { address, .. } => {
                    address == by || *address == format!("{module}/{by}")
                }
                Source::Code(_) => false,
            };
            let is = |r: &Reason| {
                let of = |e: &String| r.entity.as_ref() == Some::<&Id>(&run.names[e]);
                let then = |t: &String| r.at.as_ref().is_some_and(|x| x.as_str() == t);
                entity.as_ref().is_none_or(of) && at.as_ref().is_none_or(then)
            };
            if !r.reasons.iter().all(names) || !r.reasons.iter().any(is) {
                problems.push(format!("rejected by {by}, got {:?}", r.reasons));
            }
        }
        (expected, got) => problems.push(format!("expected {expected:?}, got {got:?}")),
    }
    let asked = match door_6::questions(&kernel, graph, set, &e.questions, &run.names) {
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

#[test]
fn every_action_has_the_outcome_it_expects() {
    let (mut accepted, mut rejected, mut form) = (0, 0, 0);
    let problems = each("write-gate", "standard/", |graph, set, module, e, at| {
        match &e.action {
            Some(a) if by_form(a) => form += 1,
            Some(a) if a.rejected_by.is_some() => rejected += 1,
            Some(_) => accepted += 1,
            None => {}
        }
        run(graph, set, module, e, at)
    });
    let Some(problems) = problems else { return };
    eprintln!(
        "corpus: {accepted} accepted, {rejected} rejected by a constraint, {form} by a rule of the form; {} otherwise than expected",
        problems.len()
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(accepted > 0 && rejected > 0 && form > 0);
}
