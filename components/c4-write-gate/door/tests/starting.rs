//! **What an example may do that nothing else may** (F-67): its starting
//! facts enter unchecked, in its own kernel while that is empty, and in no
//! other kernel, whoever asks.

#[allow(dead_code)]
#[path = "../../../c3-evaluator/door/tests/example/mod.rs"]
mod example;
#[allow(dead_code)]
#[path = "../../../c10-module-lifecycle/door/tests/package/mod.rs"]
mod package;
#[allow(dead_code)]
mod started;

use std::path::Path;

use kernel::door_9::{self, Kind};
use kernel::{FactKind, Id, Kernel, Time, Value, door_6, door_13};
use model_store::ModelStore;
use model_store::door_1::SetFingerprint;
use model_store::door_16::Example;
use module_lifecycle::door_2::{Founding, found, trial};
use reactions_and_clock::door_1 as the_clock;
use started::{Of, Started};
use write_gate::door_1::{After, By, Content, Given, NotStarted, Sent, Starting, start, submit};
use write_gate::{Answer, Source};

const TYPE: &str = "standard/type";
const STATUS: &str = "demo/approval/status";
/// 1 December 2026, 09:00 in Jakarta.
const NINE: i64 = 1_796_090_400;

/// One example of `demo/approval`, of the system's corpus, with its set and a
/// folder for its kernel.
fn with(name: &str, mut one: impl FnMut(&ModelStore, &SetFingerprint, &Example, &Path)) {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("starting: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return;
    };
    let module = "demo.approval@v1.json";
    let text = Path::new(&corpus).join("system/rules").join(module);
    let text = std::fs::read_to_string(text).expect("the module");
    let mut met = 0;
    let at = example::folder(name);
    let mut each = |graph: &ModelStore, set: &SetFingerprint, _: &str, e: &Example, at: &Path| {
        if at.ends_with("demo.approval.approved_through_its_kind-v1") {
            met += 1;
            one(graph, set, e, at);
        }
        Vec::new()
    };
    example::examples(&at, name, &[(module.to_owned(), text)], &[], &mut each);
    assert_eq!(met, 1);
    let _ = std::fs::remove_dir_all(&at);
}

/// A choice, or a concept, of the module.
fn choice(s: &str) -> Option<Value> {
    Some(Value::Choice(format!("demo/approval/{s}")))
}

fn time(s: &str) -> Time {
    Time::parse(s).expect("a time")
}

const MORNING: &str = "2026-10-10T09:00:00+07:00";

fn stated(entity: &Id, property: &str, value: Option<Value>) -> Starting {
    Starting {
        entity: entity.clone(),
        property: property.into(),
        value,
        valid: time("2026-10-10"),
        recorded: time(MORNING),
        kind: FactKind::Statement,
        target: None,
    }
}

fn touching(entity: &Id, kind: FactKind, value: Option<Value>, target: usize) -> Starting {
    Starting {
        kind,
        target: Some(target),
        ..stated(entity, STATUS, value)
    }
}

/// Every kernel that is no example's: main and test, empty and in use, each
/// with the sets it reads from.
fn others(name: &str, mut one: impl FnMut(&mut Kernel, &str)) {
    let Some(mut package) = package::package() else {
        return;
    };
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content/demo");
    for file in std::fs::read_dir(content).expect("a folder") {
        let path = file.expect("a file").path();
        if path.extension().is_some_and(|x| x == "json") {
            package.push(std::fs::read_to_string(path).expect("a document"));
        }
    }
    let at = package::folder(name);
    let graph = package::store(&at, &package);
    let sets = module_lifecycle::start::sets(&graph);
    let clock = the_clock::set(NINE);
    let founding = Founding {
        name: "PT Nusantara Sejahtera".into(),
        time_zone: "+07:00".into(),
        founder_name: "Sari Wulandari".into(),
        founder_email: None,
        shell: "https://shell.example".into(),
    };
    for (kind, word) in [(Kind::Main, "main"), (Kind::Test, "test")] {
        let at = at.join(word);
        let mut kernel = door_9::birth(&at, kind, "+07:00").expect("a kernel");
        one(&mut kernel, &format!("{word}, empty"));
        assert_eq!(door_13::state(&kernel).last, 0, "{word}");
        let born = match kind {
            Kind::Main => found(&mut kernel, &graph, &sets, &clock, &founding),
            _ => trial(
                &mut kernel,
                &graph,
                &sets,
                &clock,
                &founding,
                "demo/trial@v1",
            ),
        };
        born.expect("born");
        let before = door_13::state(&kernel).last;
        one(&mut kernel, &format!("{word}, in use"));
        assert_eq!(door_13::state(&kernel).last, before, "{word}");
    }
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn starting_facts_enter_the_empty_kernel_of_an_example_alone() {
    with("alone", |graph, set, e, at| {
        let mut of = Started::new(graph, set, e, at).expect("started");
        let last = door_13::state(&of.kernel).last;
        assert_eq!(last, 1, "one recorded time, one action");
        let (facts, _) = of.read(e);
        let sets = Of(set.clone());
        let again = start(&mut of.kernel, graph, &sets, &facts);
        assert_eq!(again, Err(NotStarted::Begun));
        assert_eq!(door_13::state(&of.kernel).last, last);
        others("alone", |kernel, which| {
            let refused = start(kernel, graph, &sets, &facts);
            assert_eq!(refused, Err(NotStarted::NotAnExample), "{which}");
        });
    });
}

/// A value, its replacement, and the correction of that, written in no order
/// and recorded at one time: three actions, what is touched first; what
/// touches nothing is with the first.
#[test]
fn what_is_touched_at_one_recorded_time_is_recorded_before() {
    with("chain", |graph, set, e, at| {
        let mut of = Started::bare(graph, set, e, at);
        let order = of.run.names["o1"].clone();
        let later = |f| Starting {
            valid: time("2026-10-11"),
            ..f
        };
        let facts = [
            later(touching(&order, FactKind::Correction, choice("draft"), 1)),
            later(touching(
                &order,
                FactKind::Replacement,
                choice("submitted"),
                3,
            )),
            Starting {
                recorded: time("2026-10-09"),
                ..stated(&of.run.names["sam"], TYPE, choice("Person"))
            },
            stated(&order, STATUS, choice("draft")),
            stated(&order, TYPE, choice("Order")),
        ];
        let given = start(&mut of.kernel, graph, &Of(set.clone()), &facts);
        let given = given.expect("started");
        let all = door_6::changes(&of.kernel, 1, 100).expect("the journal");
        let place = |id: &Id| given.iter().position(|g| g == id).expect("given");
        let recorded: Vec<(&str, Vec<usize>)> = all
            .iter()
            .map(|(_, a)| {
                let facts = a.facts.iter().map(|f| place(&f.id)).collect();
                (a.recorded.as_str(), facts)
            })
            .collect();
        let expected = [
            // A date is the start of its day in the example's zone.
            ("2026-10-09T00:00:00+07:00", vec![2]),
            (MORNING, vec![3, 4]),
            (MORNING, vec![1]),
            (MORNING, vec![0]),
        ];
        assert_eq!(recorded, expected);
        let names: Vec<&Id> = of.run.names.values().collect();
        for (_, a) in &all {
            assert_eq!(a.source, "example");
            assert!(!names.contains(&&a.actor), "a name for nobody in it");
            let versions = a.facts.iter().all(|f| f.version == "demo/approval@v1");
            assert!(versions, "{:?}", a.facts);
        }
    });
}

#[test]
fn one_that_cannot_be_recorded_records_none() {
    with("none", |graph, set, e, at| {
        let mut of = Started::bare(graph, set, e, at);
        let (order, sam) = (&of.run.names["o1"].clone(), &of.run.names["sam"].clone());
        let (first, submitted) = (stated(order, STATUS, choice("draft")), choice("submitted"));
        let replaces = |target| touching(order, FactKind::Replacement, submitted.clone(), target);
        let earlier = Starting {
            recorded: time("2026-10-09"),
            ..replaces(0)
        };
        let person = stated(order, "demo/approval/position", choice("staff"));
        let unknown = stated(order, "demo/approval/colour", choice("red"));
        let nothing = stated(order, TYPE, choice("Colour"));
        let no_value = stated(order, STATUS, None);
        for (second, rule) in [
            (unknown, "CONCEPT-6"),
            (nothing, "FACT-7"),
            (no_value, "FACT-2"),
            (replaces(7), "FACT-9"),
            (replaces(1), "FACT-9"),
            (earlier, "FACT-9"),
            (touching(sam, FactKind::Ending, None, 0), "FACT-9"),
            (
                Starting {
                    target: Some(0),
                    ..person
                },
                "FACT-9",
            ),
        ] {
            let facts = [first.clone(), second];
            let told = start(&mut of.kernel, graph, &Of(set.clone()), &facts);
            let is = matches!(&told, Err(NotStarted::Fact { which: 1, rule: r, .. }) if *r == rule);
            assert!(is, "{rule}: {told:?}");
            assert_eq!(door_13::state(&of.kernel).last, 0, "none is recorded");
        }
        let told = start(&mut of.kernel, graph, &Of(set.clone()), &[first]);
        assert!(told.is_ok(), "it may still start: {told:?}");
    });
}

/// An order approved, by no kind of action: what a constraint refuses of an
/// action is a starting fact like any other (PROOF-30).
#[test]
fn starting_facts_are_not_checked_and_an_action_is() {
    with("checked", |graph, set, e, at| {
        let mut of = Started::bare(graph, set, e, at);
        let (order, other) = (of.run.names["o1"].clone(), of.run.names["t1"].clone());
        let sets = Of(set.clone());
        let approved = |order: &Id| {
            [
                (order.clone(), TYPE, "Order"),
                (order.clone(), STATUS, "approved"),
            ]
        };
        let facts = approved(&order).map(|(e, p, v)| stated(&e, p, choice(v)));
        start(&mut of.kernel, graph, &sets, &facts).expect("started");
        let facts = approved(&other);
        let facts = facts.map(|(e, p, v)| Given::statement(&e, p, choice(v).expect("one")));
        let sent = sent(&of.run.names["omar"], facts.into());
        let clock = the_clock::set(NINE);
        let of = &mut of.kernel;
        let mut told = submit(of, graph, &sets, &clock, &By::Doors, &[sent], After::Stop);
        let Some(Answer::Rejected(r)) = told.pop() else {
            panic!("{told:?}")
        };
        let by: Vec<&Source> = r.reasons.iter().map(|r| &r.by).collect();
        let rule = "demo/approval/approved_only_through_its_kind";
        let is = |by: &&Source| matches!(by, Source::Constraint { address, .. } if address == rule);
        assert!(by.iter().all(is) && !by.is_empty(), "{by:?}");
    });
}

fn sent(actor: &Id, facts: Vec<Given>) -> Sent {
    Sent {
        actor: actor.clone(),
        task: None,
        approver: None,
        source: "example".into(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Facts(facts),
    }
}
