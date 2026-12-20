//! **Every example of the standard's corpus, computed** (PROOF-6, D-13):
//! its facts recorded in a kernel of its own, its action held against the
//! constraints, its questions asked — through the doors alone. An example
//! rejected by a rule of the form (`CONCEPT-18`) is the write gate's, whose
//! own test runs it; it is counted here.

mod example;

use std::path::Path;

use evaluator::{door_3, door_6};
use example::{by_form, each, instant, prepare};
use kernel::{door_1, door_13};
use model_store::ModelStore;
use model_store::door_1::SetFingerprint;
use model_store::door_16::{Example, ExampleKind};

/// What went otherwise than the example expects.
fn run(
    graph: &ModelStore,
    set: &SetFingerprint,
    module: &str,
    e: &Example,
    at: &Path,
) -> Vec<String> {
    let (mut kernel, mut run) = prepare(graph, set, e, at);
    let mut problems = Vec::new();
    if let Some(a) = &e.action {
        let facts = a.facts.iter().map(|f| run.fact(f)).collect();
        let mut action = run.action(&instant(e, &a.recorded), facts);
        if let Some(actor) = &a.actor {
            action.actor = run.names[actor].clone();
        }
        action.approver = a.approver.as_ref().map(|x| run.names[x].clone());
        action.kind = a.kind.clone();
        let checked = match door_3::check(&kernel, graph, set, &action) {
            Ok(checked) => checked,
            Err(e) => return vec![e.to_string()],
        };
        let got = format!("{:?}", checked.refused);
        match &a.rejected_by {
            None if checked.refused.is_empty() => {
                let last = door_13::state(&kernel).last;
                door_1::add(&mut kernel, last, &[action]).expect("the action recorded");
            }
            None => problems.push(format!("accepted, got {got}")),
            Some((by, entity, at)) => {
                let by = match by.contains('/') {
                    true => by.clone(),
                    false => format!("{module}/{by}"),
                };
                let one = checked.refused.iter().any(|n| {
                    entity.as_ref().is_none_or(|e| run.names[e] == n.entity)
                        && at.as_ref().is_none_or(|t| n.at.to_string() == *t)
                });
                if !one || checked.refused.iter().any(|n| n.constraint != by) {
                    problems.push(format!("rejected by {by}, got {got}"));
                }
            }
        }
    }
    let asked = match door_6::questions(&kernel, graph, set, &e.questions, &run.names) {
        Ok(asked) => asked,
        Err(e) => return vec![e.to_string()],
    };
    for (q, a) in e.questions.iter().zip(asked) {
        if !a.passed {
            problems.push(format!(
                "{}.{}: expected {:?}, got {:?}",
                q.entity, q.property, q.result, a.given
            ));
        }
    }
    problems
}

#[test]
fn every_example_gives_what_it_expects() {
    let (mut kinds, mut form) = ([0; 3], 0);
    let problems = each("evaluator", "standard/", |graph, set, module, e, at| {
        if e.action.as_ref().is_some_and(by_form) {
            form += 1;
            return Vec::new();
        }
        kinds[match e.kind {
            ExampleKind::Compute => 0,
            ExampleKind::Accept => 1,
            _ => 2,
        }] += 1;
        run(graph, set, module, e, at)
    });
    let Some(problems) = problems else { return };
    eprintln!(
        "corpus: {} compute, {} accept, {} reject by a constraint; {form} reject by a rule of the form, not run here; {} otherwise than expected",
        kinds[0],
        kinds[1],
        kinds[2],
        problems.len()
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(kinds.iter().all(|n| *n > 0));
}

/// What the standard's examples do not hold: a rate of exchange given by a
/// computed property, and reasons that hang on no order (CALC-52).
const REASONS: &str = include_str!("own/test.reasons@v1.json");
/// And answers that hang on no order of members that have none, nor on one
/// of them having no type yet; and what is no rate of exchange (F-40).
const ORDER: &str = include_str!("own/test.order@v1.json");
const UNITS: &str =
    r#"{"content":{},"forms":{"module":"1"},"module":"uniti/unit","uses":{},"version":"v1"}"#;

#[test]
fn the_examples_of_our_own() {
    let at = example::folder("own");
    let own = [
        ("test.reasons@v1.json".to_owned(), REASONS.to_owned()),
        ("test.order@v1.json".to_owned(), ORDER.to_owned()),
    ];
    let problems = example::examples(&at, "own", &own, &[UNITS], &mut run);
    let _ = std::fs::remove_dir_all(&at);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
