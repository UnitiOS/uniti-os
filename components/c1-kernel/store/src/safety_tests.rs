//! F-21: a kernel is open once at a time, so that no opening takes a group
//! being stored for one a crash left; and a value that cannot be read is
//! never passed over, also once the indexes are built again without it.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use kernel_form::{Fact, FactKind, Id, Time, Value};
use kernel_values::{Entry, Values};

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

fn lose_the_indexes(dir: &Path) {
    for file in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
        let _ = fs::remove_file(dir.join(file));
    }
}

fn referring(k: &Kernel, properties: Option<&[String]>) -> Result<usize, Error> {
    let t = Time::parse("2026-12-01").unwrap();
    k.referring(&[id(777)], &t, AsOf::Position(9), properties)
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
            let value = change(&v.get(f.id.as_str()).unwrap().unwrap())?;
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
    let kept = v.get(date.as_str()).unwrap().unwrap();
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
