//! The kernel of an example, and the answers that are its own alone.

use std::path::{Path, PathBuf};

use kernel::door_9::{self, Kind};
use kernel::{Kernel, Value as Held, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::door_42::{Example, Value, examples};
use model_store::{ModelStore, door_44, start};
use reactions_and_clock::door_1::instant;
use write_gate::Code;

use crate::{Error, Made, Names};

const TEAM: &str = r#"{"module":"u/team","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","example":"1","formula":"1","action_kind":"1"},
    "content":{
      "Team":{"form":"concept"},"Person":{"form":"concept"},
      "share":{"form":"property","type":{"type":"number","direction":"increase"}},
      "members":{"form":"property","type":{"type":"reference","to":"Person","many":true}},
      "join":{"form":"action_kind","entities":{"team":{"concept":"Team","is":"existing"},"person":{"concept":"Person","is":"new"}},
        "fixed":{"team":{"members":{"value":{"entity":"person"},"mode":"add"}}}},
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
    let made = |name: &str| Made::born(&graph, &set, (&at.join(name), "+07:00"), 5).expect("made");
    let (one, other) = (made("one"), made("other"));
    let (own, _, uses) = one.parts();
    for when in [At::Current, At::Known(0), At::Position(0)] {
        assert_eq!(uses.set(own, when).expect("answered"), Some(set.clone()));
    }
    let refused = |kernel: &Kernel| {
        [At::Current, At::Known(0), At::Position(0)]
            .into_iter()
            .all(|when| matches!(uses.set(kernel, when), Err(Error::AnotherKernel)))
    };
    assert!(refused(other.parts().0), "another example's");
    for kind in [Kind::Main, Kind::Test] {
        let name = kind.as_str();
        let kernel = door_9::birth(&at.join(name), kind, "+07:00").expect("born");
        assert!(refused(&kernel), "{name}");
    }
    // Nor for one of another kind that stands where its own stood.
    let was = one.parts().2.clone();
    one.discard().expect("discarded");
    let main = door_9::birth(&at.join("one"), Kind::Main, "+07:00").expect("born");
    assert!(matches!(
        was.set(&main, At::Current),
        Err(Error::AnotherKernel)
    ));
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn it_is_an_examples_empty_and_knows_its_properties() {
    let at = folder("born");
    let (graph, set) = team(&at);
    let place = at.join("kernel");
    let mut made = Made::born(&graph, &set, (&place, "+07:00"), 5).expect("made");
    let (kernel, clock, _) = made.parts();
    let state = door_13::state(kernel);
    assert_eq!(
        (state.kind, state.zone.as_str(), state.last),
        (Kind::Example, "+07:00", 0)
    );
    assert_eq!(instant(clock), 5);
    made.stand(9);
    assert_eq!(instant(made.parts().1), 9);
    // A folder that holds a kernel is never taken over.
    assert!(Made::born(&graph, &set, (&place, "+07:00"), 5).is_err());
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
        Code::NotThere => Code::ReferenceBroken,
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
