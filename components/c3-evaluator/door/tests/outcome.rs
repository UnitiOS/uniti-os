//! Door 6, what came of an action: a call's facts compared exactly, and a
//! rejection by the rule named and no other (D-365, PROOF-32).

use std::collections::BTreeMap;
use std::path::PathBuf;

use evaluator::door_6::{Differs, Refusal, recorded, rejected};
use kernel::{Action, Fact, FactKind, Id, Kernel, Time, Value as Held, door_1, door_9};
use model_store::door_1::SetFingerprint;
use model_store::door_14::Value;
use model_store::door_16::{Mark, RecordedFact, RejectedBy};
use model_store::{ModelStore, door_44, start};

const TEAM: &str = r#"{"module":"u/team","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1"},
    "content":{
      "Team":{"form":"concept"},"Person":{"form":"concept"},
      "lead":{"form":"property","type":{"type":"reference","to":"Person"}},
      "limit":{"form":"property","type":{"type":"number","quantity":{"money":"1"},"direction":"increase"}},
      "members":{"form":"property","type":{"type":"reference","to":"Person","many":true}}},
    "applies_to":{"Team":{"lead":{},"limit":{},"members":{}}}}"#;

fn id(n: u64) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).expect("an identifier")
}

const TEAM_ID: u64 = 1;
const ANA: u64 = 2;
const BUDI: u64 = 3;

fn names() -> BTreeMap<String, Id> {
    let of = |(name, n): (&str, u64)| (name.to_owned(), id(n));
    [("support", TEAM_ID), ("ana", ANA), ("budi", BUDI)]
        .map(of)
        .into()
}

fn fact(n: u64, property: &str, value: Option<Held>, kind: FactKind, target: Option<u64>) -> Fact {
    Fact {
        id: id(n),
        entity: id(TEAM_ID),
        property: match property {
            "type" => "standard/type".into(),
            p => format!("u/team/{p}"),
        },
        value,
        valid: Time::parse(if n < 200 { "2026-01-01" } else { "2026-02-01" }).expect("a time"),
        kind,
        target: target.map(id),
        version: "u/team@v1".into(),
    }
}

fn person(n: u64) -> Option<Held> {
    Some(Held::Reference(id(n)))
}

fn action(n: u64, facts: Vec<Fact>) -> Action {
    Action {
        id: id(n),
        recorded: format!("2026-0{}-01T09:00:00+00:00", n - 1000),
        actor: id(99),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: "example".into(),
        name: None,
        reason: Some("an example".into()),
        confidence: None,
        authority: None,
        task: None,
        request_key: None,
        sent: None,
        kind: None,
        attachments: Vec::new(),
        facts,
        proposed: None,
    }
}

struct There {
    at: PathBuf,
    graph: ModelStore,
    set: SetFingerprint,
    kernel: Kernel,
}

/// A team led by Ana, its one member; then an action with these facts.
fn there(name: &str, facts: Vec<Fact>) -> There {
    let at = std::env::temp_dir().join(format!("uniti-outcome-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = start::open(&at.join("models")).expect("a store");
    let set = door_44::compile(&graph, &[("u/team", "v1")], &[TEAM]).expect("compiled");
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    let mut kernel =
        door_9::birth(&at.join("kernel"), door_9::Kind::Example, "+00:00").expect("a kernel");
    let register = ["lead", "limit", "members"].map(|p| door_9::Property {
        address: format!("u/team/{p}"),
        many: p == "members",
        searchable: false,
    });
    door_9::register(&mut kernel, &register).expect("registered");
    let team = Some(Held::Choice("u/team/Team".into()));
    let start = vec![
        fact(100, "type", team, FactKind::Statement, None),
        fact(101, "lead", person(ANA), FactKind::Statement, None),
        fact(102, "members", person(ANA), FactKind::Statement, None),
    ];
    door_1::add(&mut kernel, 0, &[action(1001, start), action(1002, facts)]).expect("recorded");
    There {
        at,
        graph,
        set: set.set,
        kernel,
    }
}

fn wanted(property: &str, value: Option<Value>, mark: Option<Mark>) -> RecordedFact {
    RecordedFact {
        entity: "support".into(),
        property: format!("u/team/{property}"),
        value,
        mark,
    }
}

fn who(name: &str) -> Option<Value> {
    Some(Value::Entity(name.into()))
}

fn compare(name: &str, facts: Vec<Fact>, expected: &[RecordedFact]) -> Differs {
    let t = there(name, facts);
    let differs = recorded(&t.kernel, &t.graph, &t.set, (2, expected), &names());
    let _ = std::fs::remove_dir_all(&t.at);
    differs.expect("compared")
}

#[test]
fn each_kind_of_fact_has_its_meaning() {
    use FactKind as K;
    let budi = || person(BUDI);
    let one = [
        (
            "stated",
            fact(
                200,
                "limit",
                Some(Held::Number {
                    number: "5000000".into(),
                    unit: Some("IDR".into()),
                }),
                K::Statement,
                None,
            ),
            wanted(
                "limit",
                Some(Value::Number {
                    number: "5000000".into(),
                    unit: Some([("IDR".to_owned(), 1)].into()),
                }),
                None,
            ),
        ),
        (
            "replaced",
            fact(200, "lead", budi(), K::Replacement, Some(101)),
            wanted("lead", who("budi"), None),
        ),
        (
            "ended",
            fact(200, "lead", None, K::Ending, Some(101)),
            wanted("lead", None, Some(Mark::Ended)),
        ),
        (
            "corrected",
            fact(150, "lead", budi(), K::Correction, Some(101)),
            wanted("lead", who("budi"), Some(Mark::Corrected)),
        ),
        (
            "retracted",
            fact(150, "lead", None, K::Retraction, Some(101)),
            wanted("lead", None, Some(Mark::Retracted)),
        ),
        (
            "added",
            fact(200, "members", budi(), K::Statement, None),
            wanted("members", who("budi"), Some(Mark::Added)),
        ),
        (
            "one ended",
            fact(200, "members", None, K::Ending, Some(102)),
            wanted("members", who("ana"), Some(Mark::Ended)),
        ),
        (
            "one retracted",
            fact(150, "members", None, K::Retraction, Some(102)),
            wanted("members", who("ana"), Some(Mark::Retracted)),
        ),
    ];
    for (n, (what, fact, expected)) in one.into_iter().enumerate() {
        let found = compare(&format!("each-{n}"), vec![fact], &[expected]);
        assert!(found.nothing(), "{what}: {found:?}");
    }
}

#[test]
fn a_type_stated_is_a_plain_value() {
    let person = Some(Held::Choice("u/team/Person".into()));
    let mut stated = fact(200, "type", person, FactKind::Statement, None);
    stated.entity = id(BUDI);
    let expected = RecordedFact {
        entity: "budi".into(),
        property: "standard/type".into(),
        value: Some(Value::Concept("u/team/Person".into())),
        mark: None,
    };
    let found = compare("type", vec![stated], &[expected]);
    assert!(found.nothing(), "{found:?}");
}

/// Budi joins, and leads from February.
fn two() -> Vec<Fact> {
    vec![
        fact(200, "members", person(BUDI), FactKind::Statement, None),
        fact(201, "lead", person(BUDI), FactKind::Replacement, Some(101)),
    ]
}

#[test]
fn exactly_those_whatever_their_order() {
    let joins = wanted("members", who("budi"), Some(Mark::Added));
    let leads = wanted("lead", who("budi"), None);
    let both = [leads.clone(), joins.clone()];
    assert!(compare("order", two(), &both).nothing());

    let fewer = compare("fewer", two(), std::slice::from_ref(&joins));
    assert_eq!((fewer.missing.len(), fewer.beyond.len()), (0, 1));
    assert_eq!(fewer.beyond[0].property, "u/team/lead");

    let twice = [joins.clone(), leads.clone(), joins.clone()];
    let more = compare("more", two(), &twice);
    assert_eq!((more.missing, more.beyond.len()), (vec![joins.clone()], 0));

    let wrong = [
        ("another mark", wanted("members", who("budi"), None)),
        (
            "another value",
            wanted("members", who("ana"), Some(Mark::Added)),
        ),
        ("no value", wanted("members", None, Some(Mark::Added))),
        (
            "another entity",
            RecordedFact {
                entity: "ana".into(),
                ..joins.clone()
            },
        ),
        (
            "a name of none",
            RecordedFact {
                entity: "citra".into(),
                ..joins
            },
        ),
    ];
    for (n, (what, one)) in wrong.into_iter().enumerate() {
        let found = compare(&format!("wrong-{n}"), two(), &[one, leads.clone()]);
        assert_eq!((found.missing.len(), found.beyond.len()), (1, 1), "{what}");
    }
}

/// The value in force is the one that ends: written, it is not exactly that.
#[test]
fn the_end_of_the_one_value_carries_none() {
    let ended = vec![fact(200, "lead", None, FactKind::Ending, Some(101))];
    let found = compare(
        "carries",
        ended,
        &[wanted("lead", who("ana"), Some(Mark::Ended))],
    );
    assert_eq!((found.missing.len(), found.beyond.len()), (1, 1));
}

#[test]
fn an_action_that_is_not_there_is_no_answer() {
    let t = there("nowhere", two());
    assert!(recorded(&t.kernel, &t.graph, &t.set, (3, &[]), &names()).is_err());
    let _ = std::fs::remove_dir_all(&t.at);
}

#[test]
fn rejected_by_what_is_named_and_nothing_else() {
    let t = there("rejected", two());
    let (support, ana) = (id(TEAM_ID), id(ANA));
    let day = |s: &str| Time::parse(s).expect("a time");
    let (then, later) = (day("2026-02-01"), day("2026-03-01"));
    let of = |by, entity, at| Refusal {
        by,
        entity: Some(entity),
        at: Some(at),
    };
    let one = of("u/team/led", &support, &then);
    let named = |entity: Option<&str>, at: Option<&str>| {
        (
            "u/team/led".to_owned(),
            entity.map(str::to_owned),
            at.map(str::to_owned),
        )
    };
    let whole = named(Some("support"), Some("2026-02-01"));
    let is = |wanted: &RejectedBy, refusals: &[Refusal<'_>]| {
        rejected(&t.kernel, wanted, refusals, &names()).expect("compared")
    };
    assert!(is(&whole, &[one]));
    assert!(is(&named(None, None), &[of("u/team/led", &ana, &later)]));
    assert!(
        is(&whole, &[of("u/team/led", &ana, &later), one]),
        "one of them is there"
    );
    // Not rejected at all, by another too, elsewhere, or at another time.
    assert!(!is(&whole, &[]));
    assert!(!is(&whole, &[one, of("FACT-10", &support, &then)]));
    assert!(!is(&whole, &[of("o/other/led", &support, &then)]));
    assert!(!is(&whole, &[of("u/team/led", &ana, &then)]));
    assert!(!is(&whole, &[of("u/team/led", &support, &later)]));
    // The entity of one and the time of another are not one there.
    let apart = [
        of("u/team/led", &support, &later),
        of("u/team/led", &ana, &then),
    ];
    assert!(!is(&whole, &apart));
    let nameless = Refusal {
        by: "u/team/led",
        entity: None,
        at: Some(&then),
    };
    assert!(
        !is(&named(Some("citra"), None), &[nameless]),
        "a name of none is nowhere"
    );
    let _ = std::fs::remove_dir_all(&t.at);
}
