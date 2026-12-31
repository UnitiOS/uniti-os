//! The entities of a concept (F-97), asked both ways: by the index of types,
//! and by a scan of every type that leaves out those of another concept. **The
//! answer is the same in every case**: a type that changed in time, corrected,
//! retracted, one of two, of an action not yet recorded, redacted, and lost; as
//! known earlier; after the indexes are built again; and past a broken chain.

use std::path::Path;

use kernel_form::{Action, Fact, FactKind, Id, TYPE_PROPERTY, Time, Value};

use crate::tests::{action as whole, folder, id};
use crate::{AsOf, Error, Holding, Kernel, Kind, Scan};

const BOAT: &str = "alex/hire/Boat";
const SAIL: &str = "alex/hire/SailBoat";
const HOUSE: &str = "alex/hire/House";

type Found = Result<Vec<(Id, Vec<Holding>)>, Error>;

fn types(n: u64, entity: u64, concept: &str, from: &str) -> Fact {
    Fact {
        id: id(n),
        entity: id(entity),
        property: TYPE_PROPERTY.into(),
        value: Some(Value::Choice(concept.into())),
        valid: Time::parse(from).unwrap(),
        kind: FactKind::Statement,
        target: None,
        version: "alex/hire@1.0.0".into(),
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
    Action { facts, ..whole(n) }
}

/// 50 a boat, 51 a house, 52 a boat and a house, 53 a boat; then 50 a sailing
/// boat from November and a boat no more, 51 corrected to a boat, 53
/// retracted, and 54 a house.
fn kernel(dir: &Path) -> Kernel {
    let mut k = Kernel::birth(dir, Kind::Main, "+07:00").unwrap();
    let (first, later) = ("2026-10-01", "2026-11-01");
    let stated = vec![
        types(301, 50, BOAT, first),
        types(302, 51, HOUSE, first),
        types(303, 52, BOAT, first),
        types(304, 52, HOUSE, later),
        types(305, 53, BOAT, first),
    ];
    let changed = vec![
        touching(FactKind::Replacement, 301, types(311, 50, SAIL, later)),
        touching(FactKind::Correction, 302, types(312, 51, BOAT, first)),
        touching(FactKind::Retraction, 305, types(313, 53, BOAT, first)),
        types(314, 54, HOUSE, first),
    ];
    k.add(0, &[action(1, stated)]).unwrap();
    k.add(1, &[action(2, changed)]).unwrap();
    k
}

/// By the scan of every type, as the evaluator asked before.
fn by_all(k: &Kernel, of: &[String], t: &Time, r: AsOf, plus: Option<&Action>) -> Found {
    let scan = Scan {
        property: TYPE_PROPERTY.into(),
        t: t.clone(),
        r,
        filter: None,
    };
    let mut all = k.with_property(&scan, plus)?;
    all.retain(|(_, held)| {
        held.iter().any(|h| match &h.fact.value {
            Some(Value::Choice(c)) => of.contains(c),
            _ => true,
        })
    });
    Ok(all)
}

/// How many entities were found, asked in every way both ways.
fn the_same(k: &Kernel, plus: Option<&Action>) -> usize {
    let mut found = 0;
    for t in ["2026-09-30", "2026-10-15", "2026-11-01", "2026-12-01"] {
        let t = Time::parse(t).unwrap();
        let earlier = [
            AsOf::Position(0),
            AsOf::Position(1),
            AsOf::Instant(i64::MAX),
        ];
        for r in earlier.into_iter().chain((2..5).map(AsOf::Position)) {
            for of in [
                &[][..],
                &[BOAT],
                &[SAIL],
                &[HOUSE],
                &[BOAT, SAIL],
                &["x/y/Z"],
            ] {
                let of: Vec<String> = of.iter().map(|c| (*c).to_owned()).collect();
                let one = k.of_concepts(&of, &t, r, plus);
                let other = by_all(k, &of, &t, r, plus);
                let (one, other) = (one.unwrap(), other.unwrap());
                assert_eq!(one, other, "{of:?} at {t:?} as of {r:?}");
                found += one.len();
            }
        }
    }
    found
}

fn lose_the_indexes(dir: &Path) {
    for file in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
        let _ = std::fs::remove_file(dir.join(file));
    }
}

#[test]
fn the_entities_of_a_concept_are_the_same_asked_both_ways() {
    let dir = folder("concepts");
    let k = kernel(&dir);
    assert!(the_same(&k, None) > 0);
    // One not yet recorded: a new entity, a second type of one that is
    // there, and a boat that becomes a house.
    let new = action(
        3,
        vec![
            types(321, 55, SAIL, "2026-10-01"),
            types(322, 54, BOAT, "2026-11-01"),
            touching(
                FactKind::Correction,
                312,
                types(323, 51, HOUSE, "2026-10-01"),
            ),
        ],
    );
    assert!(the_same(&k, Some(&new)) > the_same(&k, None));
    let found = the_same(&k, None);
    drop(k);
    lose_the_indexes(&dir);
    assert_eq!(the_same(&Kernel::open(&dir).unwrap(), None), found);
}

/// A type redacted is of no concept that is known, and never passed over: its
/// entity is given for every one, as redacted.
#[test]
fn an_entity_whose_type_is_not_known_is_given_for_every_concept() {
    let dir = folder("concepts-redacted");
    let mut k = kernel(&dir);
    let before = the_same(&k, None);
    let gone = touching(
        FactKind::Redaction,
        314,
        types(331, 54, HOUSE, "2026-10-01"),
    );
    k.add(2, &[action(3, vec![gone])]).unwrap();
    assert!(the_same(&k, None) > before);
    let held = rusqlite::Connection::open(dir.join("index.sqlite")).unwrap();
    let of = "SELECT concept FROM indexed_type WHERE fact = ?1";
    let of = held.query_row(of, [id(314).as_str()], |row| row.get::<_, String>(0));
    assert_eq!(of.unwrap(), "", "the indexes say no more what it was");
    let t = Time::parse("2026-10-15").unwrap();
    let found = k.of_concepts(&[SAIL.to_owned()], &t, AsOf::Position(3), None);
    let found = found.unwrap();
    assert!(found.len() == 1 && found[0].0 == id(54) && found[0].1[0].redacted);
    drop(k);
    lose_the_indexes(&dir);
    let mut k = Kernel::open(&dir).unwrap();
    assert!(the_same(&k, None) > before);
    // Withheld past a break, whatever the indexes still say of it.
    k.withheld.insert(kernel_journal::value_key(&id(303)));
    let at = AsOf::Position(3);
    let found = k.of_concepts(&[SAIL.to_owned()], &t, at, None).unwrap();
    assert_eq!(found.len(), 2);
    assert_eq!(found, by_all(&k, &[SAIL.to_owned()], &t, at, None).unwrap());
}

/// One lost from the value store refuses whoever asks for what it may be; the
/// indexes know what it was, so no one else.
#[test]
fn a_type_that_was_lost_is_never_passed_over() {
    let dir = folder("concepts-lost");
    let k = kernel(&dir);
    let other = rusqlite::Connection::open(dir.join("values.sqlite")).unwrap();
    let key = kernel_journal::value_key(&id(314));
    let lost = "DELETE FROM held_key WHERE key = ?1";
    assert_eq!(other.execute(lost, [&key]).unwrap(), 1);
    drop(other);
    let t = Time::parse("2026-10-15").unwrap();
    let ask = |k: &Kernel, of: &str| k.of_concepts(&[of.to_owned()], &t, AsOf::Position(2), None);
    assert!(matches!(ask(&k, HOUSE), Err(Error::ValueMissing { .. })));
    assert_eq!(ask(&k, BOAT).unwrap().len(), 3);
    // Built again without it, they do not.
    drop(k);
    lose_the_indexes(&dir);
    let k = Kernel::open(&dir).unwrap();
    for of in [HOUSE, BOAT, SAIL] {
        assert!(
            matches!(ask(&k, of), Err(Error::ValueMissing { .. })),
            "{of}"
        );
    }
}

/// One changed in the value store is not what the indexes took from it: who
/// asks for what it was is refused, never told of one less (F-21, 3).
#[test]
fn a_type_that_was_changed_is_never_passed_over() {
    let dir = folder("concepts-changed");
    let k = kernel(&dir);
    let t = Time::parse("2026-10-15").unwrap();
    let ask = |k: &Kernel, of: &str, plus: Option<&Action>| {
        k.of_concepts(&[of.to_owned()], &t, AsOf::Position(9), plus)
    };
    assert_eq!(ask(&k, HOUSE, None).unwrap().len(), 1);
    // A house, 54: now a sailing boat, then a value of another kind.
    let house = kernel_journal::value_key(&id(314));
    let missing =
        |found: Found| matches!(found, Err(Error::ValueMissing { key, .. }) if key == house);
    let stored = rusqlite::Connection::open(dir.join("values.sqlite")).unwrap();
    let change = "UPDATE held_value SET value = ?1
                  WHERE row = (SELECT row FROM held_key WHERE key = ?2)";
    for value in [
        format!(r#"{{"choice":"{SAIL}"}}"#),
        r#"{"text":"x"}"#.into(),
    ] {
        assert_eq!(stored.execute(change, [&value, &house]).unwrap(), 1);
        assert!(missing(ask(&k, HOUSE, None)));
        // And where an action names it, whatever is asked for.
        let more = action(3, vec![types(341, 54, BOAT, "2026-11-01")]);
        assert!(missing(ask(&k, BOAT, Some(&more))));
        // Who does not ask for it is answered.
        assert_eq!(ask(&k, BOAT, None).unwrap().len(), 3);
    }
}

/// What is asked does not grow with what is recorded of other concepts, for
/// an action that adds entities too: counted in the steps of SQLite.
#[test]
fn what_is_of_another_concept_is_not_read() {
    let dir = folder("concepts-steps");
    let mut k = kernel(&dir);
    let t = Time::parse("2026-12-01").unwrap();
    let new = action(9, vec![types(351, 60, BOAT, "2026-10-01")]);
    let steps = |k: &Kernel, plus: Option<&Action>| {
        let before = k.index.steps();
        let of = [BOAT.to_owned()];
        let found = k.of_concepts(&of, &t, AsOf::Position(9), plus).unwrap();
        (found.len(), k.index.steps() - before)
    };
    let few = [None, Some(&new)].map(|plus| steps(&k, plus));
    assert!(few.iter().all(|(_, n)| *n > 0), "{few:?}");
    let houses = (0..1000).map(|n| types(10_000 + n, 50_000 + n, HOUSE, "2026-10-01"));
    k.add(2, &[action(3, houses.collect())]).unwrap();
    assert_eq!([None, Some(&new)].map(|plus| steps(&k, plus)), few);
}

/// More new entities at once than SQLite takes parts of a question.
#[test]
fn an_action_may_add_any_number_of_entities() {
    let k = kernel(&folder("concepts-many"));
    let many = (0..33_000).map(|n| types(100_000 + n, 200_000 + n, BOAT, "2026-10-01"));
    let many = action(9, many.collect());
    let t = Time::parse("2026-12-01").unwrap();
    let of = [BOAT.to_owned()];
    let found = |plus| {
        k.of_concepts(&of, &t, AsOf::Position(9), plus)
            .unwrap()
            .len()
    };
    assert_eq!(found(Some(&many)), found(None) + 33_000);
}

/// The last fact of a property up to a position, of whichever entity: one
/// that only takes away is none, and nothing after it is looked at.
#[test]
fn the_last_of_a_property_is_found_from_where_it_is_asked() {
    let k = kernel(&folder("last-of"));
    let last = |r| {
        let found = k.last_of(TYPE_PROPERTY, r).unwrap();
        found.map(|h| h.fact.id)
    };
    assert_eq!(last(AsOf::Position(0)), None);
    assert_eq!(last(AsOf::Position(1)), Some(id(305)));
    assert_eq!(last(AsOf::Position(2)), Some(id(314)));
    assert_eq!(last(AsOf::Instant(i64::MAX)), Some(id(314)));
    assert_eq!(last(AsOf::Instant(0)), None);
}
