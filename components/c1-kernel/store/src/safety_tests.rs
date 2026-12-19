//! F-21: a kernel is open once at a time, so that no opening takes a group
//! being stored for one a crash left; and a value that cannot be read is
//! never passed over, also once the indexes are built again without it —
//! and closes nothing but the answers that rest on it.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use kernel_form::{Action, Fact, FactKind, Id, Time, Value};
use kernel_values::{Entry, Kept, Values};

use crate::tests::{action, born, folder, id};
use crate::{AsOf, Error, Kernel, Kind, Match, Property, Search};

const NAME: &str = "alex/rental/customer_name";
const CUSTOMER: &str = "alex/rental/customer";

#[test]
fn a_kernel_is_open_once_at_a_time() {
    let dir = folder("once");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    assert!(matches!(Kernel::open(&dir), Err(Error::InUse)));
    assert!(matches!(
        Kernel::birth(&dir, Kind::Main, "+07:00"),
        Err(Error::InUse)
    ));
    assert_eq!(k.add(1, &[action(2)]), Ok(2));
    drop(k);
    assert_eq!(Kernel::open(&dir).unwrap().last(), 2);
}

/// Before the lock, every run of this lost values already confirmed.
#[test]
fn opening_again_and_again_loses_nothing_being_written() {
    let dir = folder("again");
    let mut k = born(&dir);
    let done = AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                assert!(matches!(Kernel::open(&dir), Err(Error::InUse)));
            }
        });
        for n in 1..=50 {
            assert_eq!(k.add(n - 1, &[action(n)]), Ok(n));
        }
        done.store(true, Ordering::Relaxed);
    });
    drop(k);
    let k = Kernel::open(&dir).unwrap();
    let mut held = 0;
    k.scan(|_, _| held += 1).unwrap();
    assert!(k.closed().is_none());
    assert_eq!(held, 50);
}

fn text_of(v: &Values, key: &str) -> String {
    match v.get(key).unwrap() {
        Some(Kept::Value(text)) => text,
        other => panic!("{key}: {other:?}"),
    }
}

fn lose_the_indexes(dir: &Path) {
    for file in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
        let _ = fs::remove_file(dir.join(file));
    }
}

fn referring(k: &Kernel, properties: Option<&[String]>) -> Result<usize, Error> {
    let t = Time::parse("2026-12-01").unwrap();
    k.referring(&[id(777)], &t, AsOf::Position(9), properties, None)
        .map(|found| found[0].len())
}

fn missing(r: Result<usize, Error>, fact: &Id) -> bool {
    matches!(r, Err(Error::ValueMissing { position: 2, key }) if key == fact.as_str())
}

/// Two rentals: the second refers to customer 777, and its name is
/// searchable; then the values of the second are taken by `change`, and the
/// indexes are built again.
fn second_without_values(
    name: &str,
    change: impl Fn(&str) -> Option<String>,
) -> (std::path::PathBuf, Kernel, Fact) {
    let dir = folder(name);
    let mut k = born(&dir);
    k.register(&[
        Property::new(CUSTOMER, false, false),
        Property::new("alex/rental/title", false, true),
    ])
    .unwrap();
    k.add(0, &[action(1)]).unwrap();
    let mut second = action(2);
    second.facts[0].property = "alex/rental/title".into();
    second.facts[1].property = CUSTOMER.into();
    second.facts[1].value = Some(Value::Reference(id(777)));
    k.add(1, &[second.clone()]).unwrap();
    assert_eq!(referring(&k, None).unwrap(), 1);
    drop(k);
    let mut v = Values::open(&dir.join("values.sqlite")).unwrap();
    let kept: Vec<Entry> = second
        .facts
        .iter()
        .filter_map(|f| {
            let value = change(&text_of(&v, f.id.as_str()))?;
            Some(Entry {
                key: f.id.to_string(),
                position: 2,
                value,
            })
        })
        .collect();
    v.forget_after(1).unwrap();
    v.put(1, &kept).unwrap();
    drop(v);
    lose_the_indexes(&dir);
    let k = Kernel::open(&dir).unwrap();
    (dir, k, second.facts[1].clone())
}

fn search(k: &Kernel, property: &str) -> Result<usize, Error> {
    k.search(&Search {
        text: "budi".into(),
        matching: Match::Part,
        properties: vec![property.into()],
        concepts: None,
        t: Time::parse("2026-12-01").unwrap(),
        limit: 10,
    })
    .map(|found| found.len())
}

#[test]
fn a_value_missing_or_damaged_is_never_passed_over() {
    for (name, change) in [
        ("gone", (|_| None) as fn(&str) -> Option<String>),
        ("damaged", |v| Some(v[..v.len() - 2].to_owned())),
    ] {
        let (_, mut k, customer) = second_without_values(name, change);
        // Who refers to 777? Not "no one".
        let title = k.index.unread().unwrap()[0].fact.clone();
        assert!(missing(referring(&k, None), &title), "{name}");
        let only = [CUSTOMER.to_owned()];
        assert!(missing(referring(&k, Some(&only)), &customer.id), "{name}");
        assert!(missing(search(&k, "alex/rental/title"), &title), "{name}");
        // What does not rest on it is answered, and writing goes on.
        assert_eq!(referring(&k, Some(&[NAME.to_owned()])).unwrap(), 0);
        k.register(&[Property::new(NAME, false, true)]).unwrap();
        assert_eq!(search(&k, NAME).unwrap(), 1);
        assert!(k.closed().is_none());
        assert_eq!(k.add(2, &[action(3)]), Ok(3));
    }
}

#[test]
fn a_value_put_back_is_found_again() {
    let (dir, k, customer) = second_without_values("back", |_| None);
    let title = k.index.unread().unwrap()[0].fact.clone();
    drop(k);
    let mut v = Values::open(&dir.join("values.sqlite")).unwrap();
    let entry = |key: &Id, value: &str| Entry {
        key: key.to_string(),
        position: 2,
        value: value.into(),
    };
    let words = |which: &str| Entry {
        key: format!("{}/{which}", action(2).id),
        position: 2,
        value: r#""Rental 2""#.into(),
    };
    let referred = format!(r#"{{"reference":"{}"}}"#, id(777));
    v.put(
        1,
        &[
            entry(&customer.id, &referred),
            entry(&title, r#"{"text":"Budi"}"#),
            // Its action's name and reason went too.
            words("name"),
            words("reason"),
        ],
    )
    .unwrap();
    drop(v);
    let k = Kernel::open(&dir).unwrap();
    assert!(k.index.unread().unwrap().is_empty());
    assert_eq!(referring(&k, None).unwrap(), 1);
    assert_eq!(search(&k, "alex/rental/title").unwrap(), 1);
}

/// A redaction destroys its target's value on purpose: nothing is missing.
#[test]
fn a_redacted_value_is_not_missing() {
    let dir = folder("redacted");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    let mut redaction = action(2);
    let target = action(1).facts[0].clone();
    redaction.facts = vec![Fact {
        id: id(9000),
        value: None,
        kind: FactKind::Redaction,
        target: Some(target.id.clone()),
        ..target
    }];
    k.add(1, &[redaction]).unwrap();
    drop(k);
    // As the redaction will do: the value destroyed, here with the words of
    // the actions, which this question does not read.
    let mut v = Values::open(&dir.join("values.sqlite")).unwrap();
    let date = action(1).facts[1].id.clone();
    let kept = text_of(&v, date.as_str());
    v.forget_after(0).unwrap();
    let entry = Entry {
        key: date.to_string(),
        position: 1,
        value: kept,
    };
    v.put(1, &[entry]).unwrap();
    drop(v);
    lose_the_indexes(&dir);
    let k = Kernel::open(&dir).unwrap();
    assert!(k.index.unread().unwrap().is_empty());
    assert_eq!(referring(&k, None).unwrap(), 0);
}

/// Every place of `old` in the value store's file written over, as a disk
/// that lost some bytes leaves it.
fn write_over(dir: &Path, old: &[u8], new: &[u8]) {
    assert_eq!(old.len(), new.len());
    let path = dir.join("values.sqlite");
    let mut bytes = fs::read(&path).unwrap();
    let places: Vec<usize> = (0..bytes.len() - old.len())
        .filter(|&i| bytes[i..].starts_with(old))
        .collect();
    assert!(!places.is_empty());
    for i in places {
        bytes[i..i + old.len()].copy_from_slice(new);
    }
    fs::write(&path, bytes).unwrap();
}

/// Action `n`, renting to customer `customer`.
fn rented(n: u64, customer: u64) -> Action {
    let mut a = action(n);
    a.facts[1].property = CUSTOMER.into();
    a.facts[1].value = Some(Value::Reference(id(customer)));
    a
}

fn renting(name: &str) -> (std::path::PathBuf, Kernel) {
    let dir = folder(name);
    let mut k = born(&dir);
    k.register(&[Property::new(CUSTOMER, false, false)])
        .unwrap();
    k.add(0, &[action(1)]).unwrap();
    k.add(1, &[rented(2, 777)]).unwrap();
    (dir, k)
}

/// Bytes that are no text are one damaged value, not a store that fails:
/// the kernel opens, writes, and follows a new mark.
#[test]
fn bytes_that_are_no_text_close_no_kernel() {
    let (dir, k) = renting("bytes");
    drop(k);
    write_over(&dir, id(777).as_str().as_bytes(), &[0xff; 36]);
    lose_the_indexes(&dir);
    let mut k = Kernel::open(&dir).unwrap();
    let customer = rented(2, 777).facts[1].id.clone();
    assert!(missing(referring(&k, None), &customer));
    k.register(&[Property::new(NAME, false, true)]).unwrap();
    assert_eq!(search(&k, NAME).unwrap(), 2);
    assert_eq!(k.add(2, &[action(3)]), Ok(3));
    drop(k);
    assert!(Kernel::open(&dir).unwrap().closed().is_none());
}

/// Touches the customer of rental 2: a correction, a retraction, or a
/// redaction, in action 3.
fn touched(kind: FactKind, value: Option<Value>) -> Action {
    let target = rented(2, 777).facts[1].clone();
    Action {
        facts: vec![Fact {
            id: id(9000),
            value,
            kind,
            target: Some(target.id.clone()),
            ..target
        }],
        ..action(3)
    }
}

/// A value lost for good refuses only the times at which its fact holds.
#[test]
fn a_fact_that_no_longer_holds_refuses_nothing() {
    for (name, touch, before) in [
        ("retracted", touched(FactKind::Retraction, None), true),
        (
            "corrected",
            touched(FactKind::Correction, Some(Value::Reference(id(778)))),
            true,
        ),
        // Redacted at every time it was known (D-231).
        ("redacted", touched(FactKind::Redaction, None), false),
    ] {
        let (dir, k) = renting(name);
        drop(k);
        write_over(&dir, id(777).as_str().as_bytes(), &[0xff; 36]);
        lose_the_indexes(&dir);
        let mut k = Kernel::open(&dir).unwrap();
        let ask = |k: &Kernel, t: &str, r: u64| {
            k.referring(
                &[id(777)],
                &Time::parse(t).unwrap(),
                AsOf::Position(r),
                None,
                None,
            )
            .map(|found| found[0].len())
        };
        let lost = rented(2, 777).facts[1].id.clone();
        assert!(missing(ask(&k, "2026-12-01", 2), &lost), "{name}");
        // Before it was valid, and before it was known, it answers nothing.
        assert_eq!(ask(&k, "2026-10-05", 2).unwrap(), 0, "{name}");
        assert_eq!(ask(&k, "2026-12-01", 1).unwrap(), 0, "{name}");
        k.add(2, &[touch]).unwrap();
        for _ in 0..2 {
            assert_eq!(ask(&k, "2026-12-01", 3).unwrap(), 0, "{name}");
            assert_eq!(missing(ask(&k, "2026-12-01", 2), &lost), before, "{name}");
            drop(k);
            k = Kernel::open(&dir).unwrap();
        }
    }
}

/// A search is at the latest *R*: a lost text that was retracted is out.
#[test]
fn a_lost_text_refuses_the_search_until_it_is_retracted() {
    let (_, mut k, _) = second_without_values("lost-text", |_| None);
    let lost = k.index.unread().unwrap()[0].clone();
    assert!(missing(search(&k, "alex/rental/title"), &lost.fact));
    let mut retraction = touched(FactKind::Retraction, None);
    retraction.facts[0].entity = lost.entity;
    retraction.facts[0].property = lost.property;
    retraction.facts[0].target = Some(lost.fact);
    k.add(2, &[retraction]).unwrap();
    assert_eq!(search(&k, "alex/rental/title").unwrap(), 0);
}

/// Damage that leaves another valid value: the indexes took the true one.
#[test]
fn a_value_that_is_not_what_the_indexes_took_is_damaged() {
    let (dir, mut k) = renting("changed");
    k.register(&[Property::new(NAME, false, true)]).unwrap();
    drop(k);
    write_over(
        &dir,
        id(777).as_str().as_bytes(),
        id(778).as_str().as_bytes(),
    );
    write_over(&dir, b"Budi Santoso", b"Budi Santosa");
    let k = Kernel::open(&dir).unwrap();
    let customer = rented(2, 777).facts[1].id.clone();
    assert!(missing(referring(&k, None), &customer));
    assert!(matches!(search(&k, NAME), Err(Error::ValueMissing { .. })));
}

/// Opening checks only the links of a closed segment (D-243), so the
/// damage inside one is met while the indexes are built again: writing
/// closes, and reading goes on from the indexes as they were (F-4, 12).
#[test]
fn indexes_that_cannot_be_built_again_are_kept() {
    let (dir, mut k) = renting("kept");
    k.add(2, &[action(3)]).unwrap();
    k.add(3, &[action(4)]).unwrap();
    drop(k);
    let held = |k: &Kernel| {
        let ask = crate::Ask {
            entity: id(3003),
            property: NAME.into(),
            t: Time::parse("2026-12-01").unwrap(),
            r: AsOf::Position(4),
        };
        k.holds(&[ask], None).unwrap()[0].len()
    };
    // The value damaged, the indexes built without it, the value put back.
    let (good, bad) = (id(777), [0xff; 36]);
    write_over(&dir, good.as_str().as_bytes(), &bad);
    lose_the_indexes(&dir);
    drop(Kernel::open(&dir).unwrap());
    write_over(&dir, &bad, good.as_str().as_bytes());
    // The first three records in a segment closed, the second damaged.
    let first = dir.join("journal/000000000001.journal");
    let text = fs::read_to_string(&first).unwrap();
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let second = lines[1].replacen("\"direct\"", "\"import\"", 1);
    assert_ne!(second, lines[1]);
    fs::write(&first, [lines[0], &second, lines[2]].concat()).unwrap();
    fs::write(dir.join("journal/000000000004.journal"), lines[3]).unwrap();
    for _ in 0..2 {
        let mut k = Kernel::open(&dir).unwrap();
        assert!(k.closed().is_some());
        assert_eq!(held(&k), 1);
        // A new mark is refused, as every write; nothing read is lost.
        let marked = k.register(&[Property::new(NAME, false, true)]);
        assert!(matches!(marked, Err(Error::WritingClosed(_))));
        assert!(matches!(search(&k, NAME), Err(Error::NotSearchable(_))));
        assert_eq!(held(&k), 1);
    }
    // The journal put back, all of it is taken.
    fs::write(&first, lines[..3].concat()).unwrap();
    let mut k = Kernel::open(&dir).unwrap();
    assert!(k.closed().is_none());
    assert_eq!(referring(&k, None).unwrap(), 1);
    k.register(&[Property::new(NAME, false, true)]).unwrap();
    assert_eq!(search(&k, NAME).unwrap(), 4);
}

/// A mark taken away removes its texts at once, also when the mark added
/// with it needs a rebuild that meets a broken chain (F-6, 2).
#[test]
fn a_mark_taken_away_is_gone_though_the_rebuild_fails() {
    let (dir, mut k) = renting("unmarked");
    let title = "alex/rental/title";
    k.register(&[
        Property::new(NAME, false, true),
        Property::new(title, false, false),
    ])
    .unwrap();
    let mut third = action(3);
    third.facts[0].property = title.into();
    k.add(2, &[third]).unwrap();
    assert_eq!(search(&k, NAME).unwrap(), 2);
    // The second record damaged while the kernel is open.
    let journal = dir.join("journal/000000000001.journal");
    let text = fs::read_to_string(&journal).unwrap();
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let second = lines[1].replacen("\"direct\"", "\"import\"", 1);
    fs::write(&journal, [lines[0], &second, lines[2]].concat()).unwrap();
    k.register(&[
        Property::new(NAME, false, false),
        Property::new(title, false, true),
    ])
    .unwrap();
    assert!(k.closed().is_some());
    for _ in 0..2 {
        for property in [NAME, title] {
            assert!(matches!(search(&k, property), Err(Error::NotSearchable(_))));
        }
        drop(k);
        k = Kernel::open(&dir).unwrap();
    }
}
