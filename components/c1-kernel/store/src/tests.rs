//! The kernel on disk: its birth, door 1 under the order guard, all or
//! nothing, read back whole, and what opening does after a crash or a broken
//! chain. The doors that read: `reading_tests.rs`.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use kernel_form::{Action, Fact, FactKind, Id, KernelError, Time, Value};
use kernel_values::{Entry, Values};

use crate::{AddError, Closed, Error, Kernel, Kind, Property, Refused};

pub(crate) fn folder(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("uniti-kernel-{}-{name}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// A main kernel born in `dir`, in WIB, its two properties registered.
pub(crate) fn born(dir: &std::path::Path) -> Kernel {
    let mut k = Kernel::birth(dir, Kind::Main, "+07:00").unwrap();
    k.register(&[
        Property::new("alex/rental/customer_name", false, false),
        Property::new("alex/rental/rental_date", false, false),
    ])
    .unwrap();
    k
}

pub(crate) fn id(n: u64) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).unwrap()
}

/// Action `n`: Budi's name stated, and his rental's date.
pub(crate) fn action(n: u64) -> Action {
    let fact = |k: u64, entity: u64, property: &str, value: Value| Fact {
        id: id(2000 + 10 * n + k),
        entity: id(entity),
        property: property.into(),
        value: Some(value),
        valid: Time::parse("2026-10-06").unwrap(),
        kind: FactKind::Statement,
        target: None,
        version: "alex/rental@1.0.0".into(),
    };
    Action {
        id: id(1000 + n),
        recorded: format!("2026-12-13T09:00:{n:02}+07:00"),
        actor: id(1),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: "direct".into(),
        name: Some(format!("Rental {n} recorded")),
        reason: n.is_multiple_of(2).then(|| "Budi asked by phone".into()),
        confidence: None,
        authority: None,
        task: None,
        request_key: None,
        sent: None,
        kind: Some("alex/rental/record_rental".into()),
        proposed: None,
        attachments: Vec::new(),
        facts: vec![
            fact(
                1,
                3000 + n,
                "alex/rental/customer_name",
                Value::Text {
                    text: "Budi Santoso".into(),
                    lang: None,
                },
            ),
            fact(
                2,
                3000 + n,
                "alex/rental/rental_date",
                Value::Date("2026-10-06".into()),
            ),
        ],
    }
}

fn all(k: &Kernel) -> Vec<(u64, Action)> {
    let mut out = Vec::new();
    k.scan(|p, a| out.push((p, a))).unwrap();
    out
}

#[test]
fn an_action_added_is_read_back_whole_after_opening_again() {
    let dir = folder("whole");
    let mut k = born(&dir);
    assert_eq!(k.add(0, &[action(1)]), Ok(1));
    assert_eq!(k.add(1, &[action(2), action(3)]), Ok(2));
    drop(k);
    let k = Kernel::open(&dir).unwrap();
    assert_eq!(k.last(), 3);
    assert!(k.closed().is_none());
    let got = all(&k);
    assert_eq!(got.len(), 3);
    assert_eq!(got[1], (2, action(2)));
    // The journal holds no value and no word of an action.
    let journal = fs::read_to_string(dir.join("journal/000000000001.journal")).unwrap();
    assert!(!journal.contains("Budi") && !journal.contains("Rental 2"));
}

#[test]
fn the_order_guard_refuses_an_action_that_does_not_follow_the_last() {
    let dir = folder("order");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    assert_eq!(
        k.add(0, &[action(2)]),
        Err(AddError::Refused(KernelError::OrderGuard {
            follows: 0,
            last: 1
        }))
    );
    assert_eq!(k.last(), 1);
}

#[test]
fn a_group_refused_stores_nothing() {
    let dir = folder("nothing");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    let mut again = action(3);
    again.facts[0].id = action(1).facts[0].id.clone();
    let refused = k.add(1, &[action(2), again]);
    assert!(
        matches!(
            refused,
            Err(AddError::Refused(KernelError::Form { rule: "FACT-3", .. }))
        ),
        "{refused:?}"
    );
    drop(k);
    let mut k = Kernel::open(&dir).unwrap();
    assert_eq!(all(&k).len(), 1);
    // Action 2's values were never kept: it can still be added.
    assert_eq!(k.add(1, &[action(2)]), Ok(2));
}

#[test]
fn what_the_guard_knows_survives_opening_again() {
    let dir = folder("survives");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    drop(k);
    let mut k = Kernel::open(&dir).unwrap();
    let mut again = action(2);
    again.id = action(1).id;
    assert!(matches!(
        k.add(1, &[again]),
        Err(AddError::Refused(KernelError::Form { rule: "FACT-3", .. }))
    ));
}

#[test]
fn values_of_a_group_the_journal_never_took_are_forgotten() {
    let dir = folder("crash");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    drop(k);
    // A crash after the values of position 2 were kept, before its record.
    let mut v = Values::open(&dir.join("values.sqlite")).unwrap();
    let key = action(2).facts[0].id.to_string();
    v.put(
        1,
        &[Entry {
            key: key.clone(),
            position: 2,
            value: r#"{"text":"half"}"#.into(),
        }],
    )
    .unwrap();
    drop(v);
    let mut k = Kernel::open(&dir).unwrap();
    assert_eq!(k.last(), 1);
    assert_eq!(k.add(1, &[action(2)]), Ok(2));
    assert_eq!(all(&k)[1], (2, action(2)));
}

#[test]
fn a_broken_chain_closes_writing_and_reading_goes_on() {
    let dir = folder("broken");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    k.add(1, &[action(2)]).unwrap();
    drop(k);
    let path = dir.join("journal/000000000001.journal");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        text.replacen("\"source\":\"direct\"", "\"source\":\"import\"", 1),
    )
    .unwrap();
    let mut k = Kernel::open(&dir).unwrap();
    assert!(matches!(k.closed(), Some(Closed::Chain(_))));
    assert!(matches!(
        k.add(2, &[action(3)]),
        Err(AddError::WritingClosed(Closed::Chain(_)))
    ));
    // Reading goes on, from the indexes as they were.
    let ask = crate::Ask {
        entity: id(3002),
        property: "alex/rental/customer_name".into(),
        t: Time::parse("2026-10-07").unwrap(),
        r: crate::AsOf::Position(2),
    };
    assert_eq!(k.holds(&[ask], None).unwrap()[0].len(), 1);
    assert!(k.state().writing_closed.is_some());
    drop(k);
    // Its values are all still there: nothing was forgotten.
    let v = Values::open(&dir.join("values.sqlite")).unwrap();
    assert!(v.get(action(2).facts[0].id.as_str()).unwrap().is_some());
}

/// The kernel in `dir` opens closed for writing, and forgets nothing.
fn closed_with_nothing_forgotten(dir: &std::path::Path) {
    let mut k = Kernel::open(dir).unwrap();
    assert!(
        matches!(k.closed(), Some(Closed::Chain(b)) if b.why.contains("was confirmed")),
        "{:?}",
        k.closed()
    );
    let last = k.last();
    assert!(matches!(
        k.add(last, &[action(9)]),
        Err(AddError::WritingClosed(_))
    ));
    drop(k);
    let v = Values::open(&dir.join("values.sqlite")).unwrap();
    for n in 1..=3 {
        let key = action(n).facts[0].id.clone();
        assert!(v.get(key.as_str()).unwrap().is_some(), "value of {n}");
    }
}

fn three_actions(name: &str) -> PathBuf {
    let dir = folder(name);
    let mut k = born(&dir);
    for n in 1..=3 {
        k.add(n - 1, &[action(n)]).unwrap();
    }
    dir
}

#[test]
fn a_journal_lost_closes_writing_and_forgets_nothing() {
    let dir = three_actions("lost");
    fs::remove_file(dir.join("journal/000000000001.journal")).unwrap();
    closed_with_nothing_forgotten(&dir);
    // The indexes lost too: the value store knows.
    for file in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
        let _ = fs::remove_file(dir.join(file));
    }
    closed_with_nothing_forgotten(&dir);
}

#[test]
fn an_older_journal_put_back_closes_writing() {
    let dir = three_actions("older");
    let path = dir.join("journal/000000000001.journal");
    let text = fs::read_to_string(&path).unwrap();
    let two: String = text.split_inclusive('\n').take(2).collect();
    fs::write(&path, two).unwrap();
    closed_with_nothing_forgotten(&dir);
    // The whole journal put back, the kernel opens and writes again.
    fs::write(&path, text).unwrap();
    let mut k = Kernel::open(&dir).unwrap();
    assert!(k.closed().is_none());
    assert_eq!(k.add(3, &[action(4)]), Ok(4));
}

#[test]
fn a_kernel_is_born_once_and_opened_only_once_born() {
    let dir = folder("birth");
    assert!(matches!(Kernel::open(&dir), Err(Error::NotBorn)));
    assert!(matches!(
        Kernel::birth(&dir, Kind::Example, "WIB"),
        Err(Error::NotAnOffset(_))
    ));
    let k = Kernel::birth(&dir, Kind::Example, "+07:00").unwrap();
    let state = k.state();
    assert_eq!(
        (state.kind, state.zone.as_str(), state.last),
        (Kind::Example, "+07:00", 0)
    );
    assert!(state.writing_closed.is_none());
    drop(k);
    assert!(matches!(
        Kernel::birth(&dir, Kind::Main, "+07:00"),
        Err(Error::Register(Refused::Born))
    ));
    assert_eq!(Kernel::open(&dir).unwrap().state().kind, Kind::Example);
}

#[test]
fn the_zone_is_fixed_once_a_fact_is_valid_from_a_date() {
    let dir = folder("zone");
    let mut k = born(&dir);
    k.correct_zone("+08:00").unwrap();
    k.add(0, &[action(1)]).unwrap();
    assert!(matches!(k.correct_zone("+09:00"), Err(Error::ZoneFixed)));
    drop(k);
    assert_eq!(Kernel::open(&dir).unwrap().state().zone, "+08:00");
}

#[test]
fn a_request_key_is_used_once_per_actor_and_finds_its_action() {
    let dir = folder("request");
    let mut k = born(&dir);
    let mut first = action(1);
    first.request_key = Some("sale-17".into());
    k.add(0, &[first.clone()]).unwrap();
    let mut again = action(2);
    again.request_key = Some("sale-17".into());
    assert!(matches!(
        k.add(1, &[again.clone()]),
        Err(AddError::Refused(KernelError::Form { rule: "form", .. }))
    ));
    again.actor = id(2);
    assert_eq!(k.add(1, &[again]), Ok(2));
    assert_eq!(
        k.by_request_key(&id(1), "sale-17")
            .unwrap()
            .map(|f| (f.0, f.1)),
        Some((1, first.id))
    );
}

#[test]
fn the_indexes_are_built_again_when_lost() {
    let dir = folder("rebuilt");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    k.add(1, &[action(2), action(3)]).unwrap();
    drop(k);
    for file in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
        let _ = fs::remove_file(dir.join(file));
    }
    let mut k = Kernel::open(&dir).unwrap();
    // The guard knows what was held: action 1's identifier is used.
    let mut again = action(4);
    again.id = action(1).id;
    assert!(matches!(
        k.add(3, &[again]),
        Err(AddError::Refused(KernelError::Form { rule: "FACT-3", .. }))
    ));
    assert_eq!(
        k.changes(2, 10).unwrap(),
        vec![(2, action(2)), (3, action(3))]
    );
    assert_eq!(k.changes(1, 1).unwrap(), vec![(1, action(1))]);
}

/// What its writer said of an action in their own words may name a person:
/// given back whole with it, and nowhere in the journal (F-2, 3; F-31).
#[test]
fn an_actions_own_words_are_not_in_the_journal() {
    let dir = folder("words");
    let mut k = born(&dir);
    let said = Action {
        name: Some("Rental for Siti".into()),
        reason: Some("Siti asked".into()),
        confidence: Some("sure, says Siti".into()),
        authority: Some("by leave of Siti".into()),
        ..action(1)
    };
    k.add(0, std::slice::from_ref(&said)).unwrap();
    assert_eq!(all(&k), [(1, said.clone())]);
    let ask = crate::Ask {
        entity: id(3001),
        property: "alex/rental/customer_name".into(),
        t: Time::parse("2026-12-01").unwrap(),
        r: crate::AsOf::Position(1),
    };
    let provenance = k.holds(&[ask], None).unwrap().remove(0).remove(0).action;
    assert_eq!(provenance.words(), said.words());
    drop(k);
    for file in std::fs::read_dir(dir.join("journal")).unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        assert!(!text.contains("Siti"));
    }
}
