//! F-61: what an action proposes is kept whole, apart from its own facts, and
//! **no door that reads what holds says anything of it** — an action waiting
//! for a person is not true (F-11, form A).

use std::fs;

use kernel_form::{Action, Fact, FactKind, Id, KernelError, Proposed, Time, Use, Value};

use crate::tests::{action, born, folder, id};
use crate::{AddError, AsOf, Ask, Error, Kernel, Match, Property, Scan, Search};

const NAME: &str = "alex/rental/customer_name";
const CUSTOMER: &str = "alex/rental/customer";
const NOW: AsOf = AsOf::Position(u64::MAX);

/// A customer of their own, 7000, and a rental, 7001, that refers to 3001.
fn proposed() -> Proposed {
    let fact = |n: u64, entity: u64, property: &str, value: Value| Fact {
        id: id(8000 + n),
        entity: id(entity),
        property: property.into(),
        value: Some(value),
        valid: Time::parse("2026-10-07").unwrap(),
        kind: FactKind::Statement,
        target: None,
        version: "alex/rental@1.0.0".into(),
    };
    let rina = Value::Text {
        text: "Rina Kusuma".into(),
        lang: None,
    };
    Proposed {
        kind: "alex/rental/record_rental".into(),
        name: Some("Rental for Rina".into()),
        reason: Some("Rina asked in the chat".into()),
        attachments: Vec::new(),
        facts: vec![
            fact(1, 7000, NAME, rina),
            fact(2, 7001, CUSTOMER, Value::Reference(id(3001))),
        ],
    }
}

/// Action `n`, which proposes `of` beside its own facts.
fn proposing(n: u64, of: Proposed) -> Action {
    Action {
        proposed: Some(Box::new(of)),
        ..action(n)
    }
}

fn kernel(dir: &std::path::Path) -> Kernel {
    let mut k = born(dir);
    k.register(&[
        Property::new(NAME, false, true),
        Property::new(CUSTOMER, false, false),
    ])
    .unwrap();
    k
}

fn refused(k: &mut Kernel, a: Action) -> &'static str {
    match k.add(k.last(), &[a]) {
        Err(AddError::Refused(KernelError::Form { rule, .. })) => rule,
        other => panic!("not refused by the guard: {other:?}"),
    }
}

/// Every door that reads what holds, asked for what is only proposed.
fn nothing_holds(k: &Kernel) {
    let t = Time::parse("2026-12-31").unwrap();
    for (entity, property) in [(7000, NAME), (7001, CUSTOMER)] {
        let ask = Ask {
            entity: id(entity),
            property: property.into(),
            t: t.clone(),
            r: NOW,
        };
        assert!(k.holds(&[ask], None).unwrap()[0].is_empty());
        assert!(k.entity(&id(entity), &t, NOW, None).unwrap().is_empty());
        assert_eq!(k.used(&id(entity)).unwrap(), None);
        let from = Time::parse("2026-01-01").unwrap();
        let history = k.history(&id(entity), property, &from, &t, NOW, None);
        assert!(history.unwrap().iter().all(|p| p.holding.is_empty()));
    }
    assert_eq!(k.facts(&[id(8001)]).unwrap(), [None]);
    let scan = |property: &str| Scan {
        property: property.into(),
        t: t.clone(),
        r: NOW,
        filter: None,
    };
    assert_eq!(k.with_property(&scan(NAME), None).unwrap().len(), 1);
    assert!(k.with_property(&scan(CUSTOMER), None).unwrap().is_empty());
    let referring = k.referring(&[id(3001)], &t, NOW, None, None).unwrap();
    assert!(referring[0].is_empty());
    let after = Time::parse("2026-10-06").unwrap();
    assert!(k.later(&after, None).unwrap().is_empty());
    assert!(k.last_of(CUSTOMER, NOW).unwrap().is_none());
    let found = |text: &str| {
        let search = Search {
            text: text.into(),
            matching: Match::Part,
            properties: vec![NAME.into()],
            concepts: None,
            t: t.clone(),
            limit: 9,
        };
        k.search(&search).unwrap().len()
    };
    assert_eq!((found("Budi"), found("Rina")), (1, 0));
}

#[test]
fn what_is_proposed_is_kept_whole_and_holds_nowhere() {
    let dir = folder("proposed");
    let mut k = kernel(&dir);
    let a = proposing(1, proposed());
    // Being checked, it is no more true than once recorded.
    let plus = k.holds(
        &[Ask {
            entity: id(7000),
            property: NAME.into(),
            t: Time::parse("2026-12-31").unwrap(),
            r: NOW,
        }],
        Some(&a),
    );
    assert!(plus.unwrap()[0].is_empty());
    assert_eq!(k.add(0, std::slice::from_ref(&a)), Ok(1));
    // Read at once, after opening again, and with the indexes built anew.
    for round in 0..3 {
        nothing_holds(&k);
        assert_eq!(k.proposed(&a.id).unwrap(), Some(proposed()));
        assert_eq!(k.changes(1, 9).unwrap(), [(1, a.clone())]);
        assert_eq!(k.proposed(&id(999)).unwrap(), None);
        drop(k);
        if round == 1 {
            for file in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
                let _ = fs::remove_file(dir.join(file));
            }
        }
        k = Kernel::open(&dir).unwrap();
        assert!(k.closed().is_none());
    }
    // An action that proposes nothing says so.
    k.add(1, &[action(2)]).unwrap();
    assert_eq!(k.proposed(&action(2).id).unwrap(), None);
    let journal = fs::read_to_string(dir.join("journal/000000000001.journal")).unwrap();
    assert!(!journal.contains("Rina") && journal.contains("\"proposed\""));
}

#[test]
fn an_identifier_proposed_is_one_things_and_no_target() {
    let mut k = kernel(&folder("proposed-ids"));
    k.add(0, &[proposing(1, proposed())]).unwrap();
    assert_eq!(k.used(&id(8001)).unwrap(), Some(Use::Fact));
    let with = |change: &dyn Fn(&mut Fact)| {
        let mut a = action(2);
        change(&mut a.facts[0]);
        a
    };
    // Its value would be written over that of the fact proposed.
    let again = with(&|f| f.id = id(8001));
    assert_eq!(refused(&mut k, again), "FACT-3");
    let entity = with(&|f| f.entity = id(8001));
    assert_eq!(refused(&mut k, entity), "FACT-5");
    let ends = with(&|f| {
        f.entity = id(7000);
        f.kind = FactKind::Ending;
        f.value = None;
        f.target = Some(id(8001));
    });
    assert_eq!(refused(&mut k, ends), "FACT-9");
    // The same facts proposed again, a fact recorded proposed, two alike.
    assert_eq!(refused(&mut k, proposing(2, proposed())), "FACT-3");
    let one = |id: Id| {
        let mut p = proposed();
        p.facts.truncate(1);
        p.facts[0].id = id;
        p
    };
    assert_eq!(refused(&mut k, proposing(2, one(id(2011)))), "FACT-3");
    assert_eq!(refused(&mut k, proposing(2, one(id(2021)))), "FACT-3");
    let mut own = one(id(8101));
    own.facts[0].entity = id(8101);
    assert_eq!(refused(&mut k, proposing(2, own)), "FACT-5");
    // In one group too, the first of them not stored yet.
    let group = [proposing(2, one(id(8201))), proposing(3, one(id(8201)))];
    assert!(k.add(1, &group).is_err());
    assert_eq!(k.last(), 1);
    // The entity it speaks of is free until it is recorded.
    let recorded = with(&|f| f.entity = id(7000));
    assert_eq!(k.add(1, &[recorded]), Ok(2));
}

/// F-11: a proposed fact is never the target of a correction or a retraction;
/// what is proposed touches what is recorded, as the action approved will.
#[test]
fn what_is_proposed_touches_only_what_is_recorded() {
    let mut k = kernel(&folder("proposed-target"));
    k.add(0, &[proposing(1, proposed())]).unwrap();
    let corrects = |n: u64, entity: u64, target: Id| {
        let mut p = proposed();
        p.facts.truncate(1);
        p.facts[0].id = id(8400 + n);
        let more = Fact {
            id: id(8500 + n),
            entity: id(entity),
            kind: FactKind::Correction,
            target: Some(target),
            ..p.facts[0].clone()
        };
        p.facts.push(more);
        proposing(n, p)
    };
    // One proposed before, beside it, itself; the action's own identifier,
    // and a fact it records.
    for target in [8001, 8402, 8502, 1002, 2021] {
        let a = corrects(2, 7000, id(target));
        assert_eq!(refused(&mut k, a), "FACT-9", "{target}");
    }
    // The name of 3001, recorded; of another entity it is refused.
    assert_eq!(refused(&mut k, corrects(2, 7000, id(2011))), "FACT-9");
    assert_eq!(k.add(1, &[corrects(2, 3001, id(2011))]), Ok(2));
}

#[test]
fn what_is_proposed_has_the_shape_of_an_action() {
    let mut k = kernel(&folder("proposed-shape"));
    let with = |change: &dyn Fn(&mut Proposed)| {
        let mut p = proposed();
        change(&mut p);
        proposing(1, p)
    };
    let form = [
        with(&|p| p.kind = "record a rental".into()),
        with(&|p| p.facts[0].property = "a name".into()),
        with(&|p| p.facts[0].property = "alex/rental/unknown".into()),
        with(&|p| p.facts[0].value = Some(Value::Date("tomorrow".into()))),
    ];
    for a in form {
        assert_eq!(refused(&mut k, a), "form");
    }
    let no_value = with(&|p| p.facts[0].value = None);
    assert_eq!(refused(&mut k, no_value), "FACT-2");
    let no_target = with(&|p| p.facts[0].kind = FactKind::Replacement);
    assert_eq!(refused(&mut k, no_target), "FACT-9");
    assert_eq!(k.last(), 0);
}

#[test]
fn a_file_proposed_is_kept_as_one_named() {
    let mut k = kernel(&folder("proposed-file"));
    let contract = k.store_file(&b"the contract"[..], &id(1), 0).unwrap();
    let mut p = proposed();
    p.attachments = vec![contract.clone()];
    let a = proposing(1, p);
    k.add(0, std::slice::from_ref(&a)).unwrap();
    assert!(k.remove_orphans(1_000_000).unwrap().is_empty());
    assert_eq!(k.file_holders(&contract).unwrap(), [(1, a)]);
    let mut p = proposed();
    for f in &mut p.facts {
        f.id = id(if f.id == id(8001) { 8301 } else { 8302 });
    }
    let nothing = shared::canonical::sha256(b"nothing");
    p.attachments = vec![kernel_form::Fingerprint::parse(&nothing).unwrap()];
    assert_eq!(refused(&mut k, proposing(2, p)), "form");
}

/// A value of what is proposed that is lost is told, never passed over (F-21);
/// what is recorded reads on, for the value is of no fact.
#[test]
fn a_value_proposed_and_lost_is_told_where_it_is_asked() {
    let dir = folder("proposed-lost");
    let mut k = kernel(&dir);
    k.add(0, &[proposing(1, proposed())]).unwrap();
    drop(k);
    let db = rusqlite::Connection::open(dir.join("values.sqlite")).unwrap();
    let lost = "DELETE FROM held_key WHERE key = ?1";
    assert_eq!(db.execute(lost, [id(8001).as_str()]), Ok(1));
    drop(db);
    let k = Kernel::open(&dir).unwrap();
    assert!(matches!(
        k.proposed(&action(1).id),
        Err(Error::ValueMissing { position: 1, .. })
    ));
    nothing_holds(&k);
}
