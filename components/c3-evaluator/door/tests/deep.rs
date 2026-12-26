//! **A chain of entities is added up to its end** (`form/06` §2.5, level 3):
//! one that uses itself for the next entity, as far as the count goes — and
//! past it an error, never a result, and never the end of the program
//! (F-39).

use evaluator::{Error, Fault, Number, Value, door_4, start};
use kernel::{Action, AsOf, Fact, FactKind, Id, Kernel, Time, Value as Held, door_1, door_9};
use model_store::{door_1::SetFingerprint, door_44};

const OWN: &str = include_str!("own/test.reasons@v1.json");
const UNITS: &str =
    r#"{"content":{},"forms":{"module":"1"},"module":"uniti/unit","uses":{},"version":"v1"}"#;

fn id(n: usize) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).expect("an identifier")
}

/// `long` entities, each with the one after it.
fn chain(kernel: &mut Kernel, long: usize) {
    let fact = |n: usize, property: &str, value: Held| Fact {
        id: id(0x1000000 + n),
        entity: id(n / 2),
        property: property.into(),
        value: Some(value),
        valid: Time::parse("2026-11-01").expect("a date"),
        kind: FactKind::Statement,
        target: None,
        version: "test/reasons@v1".into(),
    };
    let thing = || Held::Choice("test/reasons/Thing".into());
    let facts = (0..long).flat_map(|n| {
        let next = (n + 1 < long).then(|| Held::Reference(id(n + 1)));
        let next = next.map(|v| fact(2 * n + 1, "test/reasons/next", v));
        [Some(fact(2 * n, "standard/type", thing())), next]
    });
    let action = Action {
        id: id(0x9000000),
        recorded: "2026-12-01T07:00:00+07:00".into(),
        actor: id(0),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: "test".into(),
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        task: None,
        request_key: None,
        sent: None,
        kind: None,
        proposed: None,
        attachments: Vec::new(),
        facts: facts.flatten().collect(),
    };
    door_1::add(kernel, 0, &[action]).expect("recorded");
}

fn total(kernel: &Kernel, graph: &model_store::ModelStore, set: &SetFingerprint) -> Option<String> {
    let t = Time::parse("2026-12-01").expect("a date");
    let ask = door_4::Ask {
        rule: "test/reasons/total",
        entity: &id(0),
        t: &t,
        r: AsOf::Position(1),
        reader: None,
        question_time: None,
    };
    match door_4::compute(kernel, graph, set, &[ask]) {
        Ok(found) => match found.as_slice() {
            [door_4::Answer::Value(Value::Number(n))] => Some(Number::to_string(n)),
            other => panic!("{other:?}"),
        },
        Err(Error::Computing(Fault::TooDeep)) => None,
        Err(e) => panic!("{e}"),
    }
}

/// The total asked after that from the middle, in one request: worked out in
/// part already, it goes no deeper and no less deep.
fn after_half(
    kernel: &Kernel,
    graph: &model_store::ModelStore,
    set: &SetFingerprint,
) -> Option<String> {
    let t = Time::parse("2026-12-01").expect("a date");
    let r = AsOf::Position(1);
    let asking = door_4::begin(kernel, graph, set, r, (None, None)).expect("begun");
    let total = |n| match door_4::ask(&asking, "test/reasons/total", &id(n), &t) {
        Ok(door_4::Answer::Value(Value::Number(n))) => Some(Number::to_string(&n)),
        Err(Error::Computing(Fault::TooDeep)) => None,
        other => panic!("{other:?}"),
    };
    assert!(total(8_000).is_some());
    total(0)
}

#[test]
fn a_long_chain_has_a_total() {
    let at = std::env::temp_dir().join(format!("uniti-deep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = model_store::start::open(&at.join("models")).expect("a store");
    let set = door_44::compile(&graph, &[("test/reasons", "v1")], &[OWN, UNITS]).expect("a set");
    for (long, expected) in [(16_600, Some("16600")), (16_700, None)] {
        let folder = at.join(long.to_string());
        let mut kernel = door_9::birth(&folder, door_9::Kind::Test, "+07:00").expect("a kernel");
        let property = |address: &str, many| door_9::Property {
            address: address.into(),
            many,
            searchable: false,
        };
        let known = [
            property("standard/type", true),
            property("test/reasons/next", false),
        ];
        door_9::register(&mut kernel, &known).expect("registered");
        chain(&mut kernel, long);
        // From a thread with a small stack: an error, not the end.
        assert_eq!(total(&kernel, &graph, &set.set), None);
        let (graph, set) = (&graph, &set.set);
        let both = move || (total(&kernel, graph, set), after_half(&kernel, graph, set));
        let (found, after) = start::with_room(both).expect("a thread");
        assert_eq!(found.as_deref(), expected);
        assert_eq!(after.as_deref(), expected);
    }
    let _ = std::fs::remove_dir_all(&at);
}
