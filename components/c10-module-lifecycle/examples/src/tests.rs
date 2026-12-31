//! The kernel of an example, and the answers that are its own alone.

use std::path::{Path, PathBuf};

use kernel::door_9::{self, Kind};
use kernel::{Kernel, Value as Held, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::door_42::{Example, ExampleAction, NotRun, Value, examples};
use model_store::{ModelStore, door_44, start};
use write_gate::{Cause, Code, Fault};

use crate::run::{faulted, one};
use crate::{Differs, Error, Made, Names, Outcome};

const TEAM: &str = r#"{"module":"u/team","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","example":"1","formula":"1","action_kind":"1"},
    "content":{
      "Team":{"form":"concept"},"Person":{"form":"concept"},
      "share":{"form":"property","type":{"type":"number","direction":"increase"}},
      "members":{"form":"property","type":{"type":"reference","to":"Person","many":true}},
      "join":{"form":"action_kind","entities":{"team":{"concept":"Team","is":"existing"},"person":{"concept":"Person","is":"new"}},
        "fixed":{"team":{"members":{"value":{"entity":"person"},"mode":"add"}}}},
      "merge":{"form":"action_kind","as_written":true},
      "e":{"form":"example","kind":"call","facts":{"recorded":"2026-01-01","rows":[
          {"label":"t","entity":"support","property":"type","value":{"concept":"Team"},"valid":"2026-01-01"},
          {"label":"m","entity":"support","property":"members","value":{"entity":"budi"},"valid":"2026-01-01"}]},
        "call":{"action_kind":"join","recorded":"2026-01-02","actor":"eva","approver":"sari","task":"chat",
          "entities":{"team":[{"id":"support"}],"person":[{"id":"ana"}]},
          "result":{"recorded":[{"entity":"ana","property":"type","value":{"concept":"Person"}},
            {"entity":"support","property":"members","value":{"entity":"ana"},"added":true}]}}}},
    "applies_to":{"Team":{"share":{},"members":{}}}}"#;

fn folder(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("uniti-made-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    at
}

fn team(at: &Path) -> (ModelStore, SetFingerprint) {
    let graph = start::open(&at.join("models")).expect("a store");
    let compiled = door_44::compile(&graph, &[("u/team", "v1")], &[TEAM]).expect("compiled");
    assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
    (graph, compiled.set)
}

fn example(graph: &ModelStore, set: &SetFingerprint) -> Example {
    let mut found = examples(graph, set, "u/team").expect("the examples");
    found.remove("u/team/e").expect("there").expect("to run")
}

/// F-68: for its own kernel, at every time; for a main, a test, or another
/// example's, an error — never "no set", nor its own.
#[test]
fn its_set_is_for_its_own_kernel_alone() {
    let at = folder("set");
    let (graph, set) = team(&at);
    let made = |name: &str| Made::born(&graph, &set, (&at.join(name), "+07:00")).expect("made");
    let (one, other) = (made("one"), made("other"));
    let (own, uses) = (one.kernel(), one.uses());
    for when in [At::Current, At::Known(0), At::Position(0)] {
        assert_eq!(uses.set(own, when).expect("answered"), Some(set.clone()));
    }
    let refused = |kernel: &Kernel| {
        [At::Current, At::Known(0), At::Position(0)]
            .into_iter()
            .all(|when| matches!(uses.set(kernel, when), Err(Error::AnotherKernel)))
    };
    assert!(refused(other.kernel()), "another example's");
    for kind in [Kind::Main, Kind::Test] {
        let name = kind.as_str();
        let kernel = door_9::birth(&at.join(name), kind, "+07:00").expect("born");
        assert!(refused(&kernel), "{name}");
    }
    // Nor for one of another kind that stands where its own stood.
    let there = at.join("one");
    std::fs::rename(&there, at.join("away")).expect("moved");
    let main = door_9::birth(&there, Kind::Main, "+07:00").expect("born");
    assert!(refused(&main), "a main kernel in its place");
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn it_is_an_examples_empty_and_knows_its_properties() {
    let at = folder("born");
    let (graph, set) = team(&at);
    let place = at.join("kernel");
    let made = Made::born(&graph, &set, (&place, "+07:00")).expect("made");
    let state = door_13::state(made.kernel());
    assert_eq!(
        (state.kind, state.zone.as_str(), state.last),
        (Kind::Example, "+07:00", 0)
    );
    // A folder that holds a kernel is never taken over.
    assert!(Made::born(&graph, &set, (&place, "+07:00")).is_err());
    made.discard().expect("discarded");
    assert!(!place.exists());
    let _ = std::fs::remove_dir_all(&at);
}

/// PROOF-31; and every name has one, also who acts and what a call creates.
#[test]
fn identifiers_are_in_the_order_of_the_names() {
    let at = folder("names");
    let (graph, set) = team(&at);
    let names = Names::of(&example(&graph, &set)).expect("named");
    let written: Vec<&str> = names.all().keys().map(String::as_str).collect();
    assert_eq!(written, ["ana", "budi", "chat", "eva", "sari", "support"]);
    let ids: Vec<_> = names.all().values().collect();
    assert!(ids.windows(2).all(|two| two[0] < two[1]), "{ids:?}");

    let ana = names.id("ana").expect("ana").clone();
    let held = |v: Value| names.held(&v);
    assert_eq!(
        held(Value::Entity("ana".into())),
        Some(Held::Reference(ana))
    );
    assert_eq!(held(Value::Entity("nobody".into())), None);
    let team = "u/team/Team".to_owned();
    assert_eq!(held(Value::Concept(team.clone())), Some(Held::Choice(team)));
    let percent = Held::Number {
        number: "0.125".into(),
        unit: None,
    };
    assert_eq!(held(Value::Percent("12.5".into())), Some(percent));
    let _ = std::fs::remove_dir_all(&at);
}

/// Every check of the write gate's own; one added there fails to compile here.
fn next(code: Code) -> Option<Code> {
    Some(match code {
        Code::UnknownActionKind => Code::ActionNotFittingKind,
        Code::ActionNotFittingKind => Code::FileNotUploaded,
        Code::FileNotUploaded => Code::NoRightAddFacts,
        Code::NoRightAddFacts => Code::NoRightRepair,
        Code::NoRightRepair => Code::NotConfirmed,
        Code::NotConfirmed => Code::BeforeItsConcept,
        Code::BeforeItsConcept => Code::ProposalOnly,
        Code::ProposalOnly => Code::ApprovalThroughAgentDoor,
        Code::ApprovalThroughAgentDoor => Code::TaskLife,
        Code::TaskLife => Code::NotThere,
        Code::NotThere => Code::Closed,
        Code::Closed => Code::ReferenceBroken,
        Code::ReferenceBroken => Code::TypeStillUsed,
        Code::TypeStillUsed => Code::ApprovalMissing,
        Code::ApprovalMissing => Code::RedactionNotPresent,
        Code::RedactionNotPresent => return None,
    })
}

#[test]
fn an_example_may_name_every_check_of_the_write_gate() {
    let at = folder("codes");
    let graph = start::open(&at.join("models")).expect("a store");
    let mut code = Some(Code::UnknownActionKind);
    while let Some(one) = code {
        let result = format!(r#""result":{{"rejected_by":"{}"}}}}}}"#, one.word());
        let from = TEAM.find(r#""result":"#).expect("the result");
        let to = TEAM.find(r#""applies_to":{"Team"#).expect("the rest");
        let text = format!("{}{result}}},\n    {}", &TEAM[..from], &TEAM[to..]);
        let compiled = door_44::compile(&graph, &[("u/team", "v1")], &[&text]).expect("compiled");
        assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
        let found = examples(&graph, &compiled.set, "u/team").expect("the examples");
        assert!(found["u/team/e"].is_ok(), "{}: {found:?}", one.word());
        code = next(one);
    }
    let _ = std::fs::remove_dir_all(&at);
}

/// Door 42 tells it before; what the write gate answers is told the same,
/// never as a failure, a pass, or a fault (F-69, point 3; F-70).
#[test]
fn a_kind_given_as_written_is_not_run() {
    let at = folder("written");
    let (graph, set) = team(&at);
    let mut e = example(&graph, &set);
    let call = e.call.take().expect("a call");
    e.action = Some(ExampleAction {
        recorded: call.recorded,
        actor: call.actor,
        approver: None,
        reason: None,
        task: None,
        on_behalf_of: None,
        kind: Some("u/team/merge".into()),
        facts: Vec::new(),
        rejected_by: None,
    });
    let kernels = at.join("kernels");
    let told = one(&graph, &set, &e, &kernels).expect("told");
    assert!(
        matches!(&told, Outcome::NotRun(NotRun::Later(what)) if what.contains("`u/team/merge`")),
        "{told:?}"
    );
    assert_eq!(std::fs::read_dir(&kernels).expect("there").count(), 0);
    let _ = std::fs::remove_dir_all(&at);
}

/// Only a fault in the values is the example's own, with each starting fact
/// that is not of its card; a limit, or a fault of the kernel, is told as it
/// is, though such a fact be there (F-67).
#[test]
fn only_a_fault_in_the_values_is_of_the_example() {
    let at = folder("faults");
    let (graph, set) = team(&at);
    let mut e = example(&graph, &set);
    let mut share = e.facts[1].clone();
    share.label = "s".into();
    share.property = "u/team/share".into();
    share.value = Some(Value::Text {
        text: "half".into(),
        lang: None,
    });
    e.facts.push(share);
    let names = Names::of(&e).expect("its names");
    let told = |e: &Example, fault| faulted((&graph, &set), e, &names, fault);
    let in_the_values = || {
        Fault::System(Cause {
            why: "add takes a number".into(),
            in_the_values: true,
        })
    };
    let of = |e: &Example| match told(e, in_the_values()) {
        Ok(Differs::Values { why, starting }) => {
            assert_eq!(why, "add takes a number");
            starting.into_keys().collect::<Vec<_>>()
        }
        other => panic!("{other:?}"),
    };
    assert_eq!(of(&e), ["s"]);
    let system = Fault::System("a number too large to compute with".into());
    for fault in [system, Fault::WritingClosed, Fault::RecordingUnknown] {
        let told = told(&e, fault.clone());
        assert!(
            matches!(&told, Err(Error::Gate(f)) if *f == fault),
            "{told:?}"
        );
    }
    e.facts.pop();
    assert!(of(&e).is_empty());
    let _ = std::fs::remove_dir_all(&at);
}
