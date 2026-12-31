//! **The entities of a concept, asked of those alone** (F-97): the answer is
//! the one that reading every entity gives, which is worked out here beside
//! it. A concept that changed in time, one below another, corrected and
//! retracted, asked of the past, as known earlier, with an action not yet
//! recorded, and past a broken chain.

use std::collections::BTreeSet;
use std::path::Path;

use evaluator::{Value, door_1, door_3, door_4};
use kernel::{Action, AsOf, Fact, FactKind, Id, Kernel, Time, Value as Held};
use model_store::{ModelStore, door_1::SetFingerprint, door_44};

const HIRE: &str = r#"{"module":"u/hire","version":"v1",
    "forms":{"module":"1","concept":"1","computed":"1","constraint":"1","formula":"1","action_parts":"1"},
    "content":{
      "Craft":{"form":"concept"},
      "Boat":{"form":"concept","parent":"Craft"},
      "SailBoat":{"form":"concept","parent":"Boat"},
      "House":{"form":"concept"},
      "Harbour":{"form":"concept"},
      "boats":{"form":"computed","concept":"Harbour","open":false,
        "result":{"type":"reference","to":"Boat","many":true},
        "formula":{"op":"call","name":"all","args":[{"op":"name","name":"Boat"},
          {"bind":["b"],"body":{"op":"value","value":{"yes_no":true}}}]}},
      "by_a_kind":{"form":"constraint","concept":"Boat","message":{"en":"By a kind of action."},
        "formula":{"op":"call","name":"exists","args":[
          {"op":"get","name":"kind","from":{"op":"this_action"}}]}},
      "one_boat":{"form":"constraint","concept":"Boat","message":{"en":"One boat."},
        "formula":{"op":"at_most",
          "a":{"op":"call","name":"count","args":[{"op":"call","name":"all","args":[
            {"op":"name","name":"Boat"},
            {"bind":["b"],"body":{"op":"value","value":{"yes_no":true}}}]}]},
          "b":{"op":"value","value":{"number":"1"}}}}}}"#;

const HARBOUR: u64 = 40;
const BOATS: [&str; 2] = ["u/hire/Boat", "u/hire/SailBoat"];
/// 1 December 2026, noon: after the first action, before the second.
const BETWEEN: i64 = 1_796_101_200;
const TIMES: [&str; 5] = [
    "2026-09-30",
    "2026-10-15",
    "2026-10-31",
    "2026-11-01",
    "2026-12-01",
];

fn id(n: u64) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).expect("an identifier")
}

fn time(t: &str) -> Time {
    Time::parse(t).expect("a time")
}

fn is(n: u64, entity: u64, concept: &str, from: &str) -> Fact {
    Fact {
        id: id(n),
        entity: id(entity),
        property: "standard/type".into(),
        value: Some(Held::Choice(format!("u/hire/{concept}"))),
        valid: time(from),
        kind: FactKind::Statement,
        target: None,
        version: "u/hire@v1".into(),
    }
}

fn touching(kind: FactKind, target: u64, of: Fact) -> Fact {
    let value = of.value.clone().filter(|_| kind.has_value());
    Fact {
        kind,
        target: Some(id(target)),
        value,
        ..of
    }
}

fn action(n: u64, facts: Vec<Fact>) -> Action {
    Action {
        id: id(1000 + n),
        recorded: format!("2026-12-0{n}T09:00:00+07:00"),
        actor: id(99),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: "test".into(),
        name: None,
        reason: Some("a test".into()),
        confidence: None,
        authority: None,
        task: None,
        request_key: None,
        sent: None,
        kind: None,
        proposed: None,
        attachments: Vec::new(),
        facts,
    }
}

/// 50 a boat and from November a sailing boat; 51 a house, corrected to a
/// boat; 52 a boat, retracted; 53 a house and from November a boat too; 54 a
/// boat and from November a house; 55 a craft; 56 a sailing boat.
fn recorded(kernel: &mut Kernel) {
    let (first, later) = ("2026-10-01", "2026-11-01");
    let stated = vec![
        is(300, HARBOUR, "Harbour", "2026-01-01"),
        is(301, 50, "Boat", first),
        is(302, 51, "House", first),
        is(303, 52, "Boat", first),
        is(304, 53, "House", first),
        is(305, 54, "Boat", first),
        is(306, 55, "Craft", first),
        is(307, 56, "SailBoat", first),
    ];
    let changed = vec![
        touching(FactKind::Replacement, 301, is(311, 50, "SailBoat", later)),
        touching(FactKind::Correction, 302, is(312, 51, "Boat", first)),
        touching(FactKind::Retraction, 303, is(313, 52, "Boat", first)),
        is(314, 53, "Boat", later),
        touching(FactKind::Replacement, 305, is(315, 54, "House", later)),
    ];
    for (n, facts) in [(0, stated), (1, changed)] {
        kernel::door_1::add(kernel, n, &[action(n + 1, facts)]).expect("recorded");
    }
}

/// Reading the types of every entity there is.
fn by_all(kernel: &Kernel, t: &str, r: AsOf, plus: Option<&Action>) -> BTreeSet<Id> {
    let scan = kernel::door_3::Scan {
        property: "standard/type".into(),
        t: time(t),
        r,
        filter: None,
    };
    let all = kernel::door_3::scan(kernel, &scan, plus).expect("read");
    let is_one = |c: &Option<Held>| matches!(c, Some(Held::Choice(c)) if BOATS.contains(&&**c));
    let all = all.into_iter();
    all.filter(|(_, held)| held.iter().any(|h| is_one(&h.fact.value)))
        .map(|(entity, _)| entity)
        .collect()
}

/// How many boats were found, asked by a rule, and by door 1.
fn the_same(kernel: &Kernel, graph: &ModelStore, set: &SetFingerprint) -> usize {
    let mut found = 0;
    for r in [AsOf::Position(1), AsOf::Instant(BETWEEN), AsOf::Position(2)] {
        for t in TIMES {
            let wanted = by_all(kernel, t, r, None);
            let t = time(t);
            let ask = door_4::Ask {
                rule: "u/hire/boats",
                entity: &id(HARBOUR),
                t: &t,
                r,
                reader: None,
                question_time: None,
            };
            let answer = door_4::compute(kernel, graph, set, &[ask]).expect("computed");
            let [door_4::Answer::Value(Value::Collection(of))] = &answer[..] else {
                panic!("{answer:?}");
            };
            let of = of.of.iter().map(|v| match v {
                Value::Entity(e) => e.clone(),
                other => panic!("{other:?}"),
            });
            assert_eq!(of.collect::<BTreeSet<_>>(), wanted, "a rule, at {t:?}");
            let boats = BOATS.map(str::to_owned);
            let told = door_1::entities(kernel, &t, r, &boats).expect("told");
            assert_eq!(told.keys().cloned().collect::<BTreeSet<_>>(), wanted);
            for (entity, concepts) in told {
                let alone = door_1::concepts(kernel, &entity, &t, r).expect("told");
                assert_eq!(concepts, alone, "each with every concept it is of");
            }
            found += wanted.len();
        }
    }
    found
}

struct There {
    at: std::path::PathBuf,
    graph: ModelStore,
    set: SetFingerprint,
    kernel: Kernel,
}

fn there(name: &str) -> There {
    let at = std::env::temp_dir().join(format!("uniti-concepts-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = model_store::start::open(&at.join("models")).expect("a store");
    let set = door_44::compile(&graph, &[("u/hire", "v1")], &[HIRE]).expect("compiled");
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    let kind = kernel::door_9::Kind::Main;
    let mut kernel = kernel::door_9::birth(&at.join("kernel"), kind, "+07:00").expect("born");
    recorded(&mut kernel);
    There {
        at,
        graph,
        set: set.set,
        kernel,
    }
}

#[test]
fn a_rule_finds_the_entities_that_reading_all_of_them_finds() {
    let There {
        at,
        graph,
        set,
        kernel,
    } = there("same");
    let found = the_same(&kernel, &graph, &set);
    assert_eq!(
        by_all(&kernel, "2026-10-15", AsOf::Position(2), None).len(),
        4
    );
    assert_eq!(
        by_all(&kernel, "2026-12-01", AsOf::Position(2), None).len(),
        4
    );
    // Past a chain that is broken, what the indexes hold is read as before.
    drop(kernel);
    break_the_chain(&at.join("kernel"));
    let kernel = kernel::start::open(&at.join("kernel")).expect("opened");
    assert!(kernel::door_13::state(&kernel).writing_closed.is_some());
    assert_eq!(the_same(&kernel, &graph, &set), found);
    drop(kernel);
    let _ = std::fs::remove_dir_all(&at);
}

/// One letter of the first record is another.
fn break_the_chain(kernel: &Path) {
    let folder = std::fs::read_dir(kernel.join("journal")).expect("a journal");
    let mut segments: Vec<_> = folder.map(|f| f.expect("a file").path()).collect();
    segments.retain(|p| p.extension().is_some_and(|e| e == "journal"));
    segments.sort();
    let last = segments.last().expect("a segment");
    let mut bytes = std::fs::read(last).expect("read");
    let source = b"\"test\"";
    let at = bytes.windows(source.len()).position(|w| w == source);
    bytes[at.expect("the source") + 1] = b'T';
    std::fs::write(last, bytes).expect("written");
}

/// What an action not yet recorded is refused by, against the entities there
/// are with it and without it: a rule that reads the action asks only of what
/// it touches, in the order of the tie-breaker, and any other of every one.
#[test]
fn an_action_is_checked_for_the_entities_that_reading_all_of_them_finds() {
    let There {
        at,
        graph,
        set,
        kernel,
    } = there("check");
    let (first, between, later) = ("2026-10-01", "2026-10-05", "2026-11-01");
    let new = action(
        3,
        vec![
            is(321, 58, "SailBoat", first),
            is(322, 57, "Boat", between),
            is(323, 55, "Boat", later),
            is(324, 59, "House", first),
            touching(FactKind::Correction, 312, is(325, 51, "House", first)),
        ],
    );
    let checked = door_3::check(&kernel, &graph, &set, &new).expect("checked");
    let touched: BTreeSet<Id> = new.facts.iter().map(|f| f.entity.clone()).collect();
    let of = |all: &[door_3::NotMet], rule: &str, t: &str| -> Vec<Id> {
        let all = all
            .iter()
            .filter(|n| n.constraint == format!("u/hire/{rule}"));
        let all = all.filter(|n| n.at.to_string() == t);
        all.map(|n| n.entity.clone()).collect()
    };
    for t in [first, between, later] {
        let with = by_all(&kernel, t, AsOf::Position(3), Some(&new));
        let without = by_all(&kernel, t, AsOf::Position(2), None);
        let mut wanted: Vec<Id> = with.intersection(&touched).cloned().collect();
        // The tie-breaker: what it is from the earliest day comes first,
        // whatever its identifier; 57 is a boat only from the fifth.
        wanted.sort_by_key(|e| (*e == id(57), e.clone()));
        assert!(
            t == first || wanted.ends_with(&[id(58), id(57)]),
            "{wanted:?}"
        );
        assert_eq!(of(&checked.refused, "by_a_kind", t), wanted, "at {t}");
        assert!(of(&checked.old, "by_a_kind", t).is_empty());
        let set = |of: Vec<Id>| of.into_iter().collect::<BTreeSet<_>>();
        let (refused, old) = (
            set(of(&checked.refused, "one_boat", t)),
            set(of(&checked.old, "one_boat", t)),
        );
        assert_eq!(refused, with.difference(&without).cloned().collect());
        assert_eq!(old, with.intersection(&without).cloned().collect());
        assert!(!refused.is_empty() && !old.is_empty());
    }
    let _ = std::fs::remove_dir_all(&at);
}
