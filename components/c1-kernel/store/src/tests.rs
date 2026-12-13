//! The kernel on disk: door 1 under the order guard, all or nothing, read
//! back whole, and what opening does after a crash or a broken chain.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use kernel_form::{Action, Fact, FactKind, Id, KernelError, Time, Value};
use kernel_values::{Entry, Values};

use crate::{AddError, Closed, Kernel};

fn folder(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("uniti-kernel-{}-{name}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn id(n: u64) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).unwrap()
}

/// Action `n`: Budi's name stated, and his rental's date.
fn action(n: u64) -> Action {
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
        kind: Some("alex/rental/record_rental".into()),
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
    let mut k = Kernel::open(&dir).unwrap();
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
    let mut k = Kernel::open(&dir).unwrap();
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
    let mut k = Kernel::open(&dir).unwrap();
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
    let mut k = Kernel::open(&dir).unwrap();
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
    let mut k = Kernel::open(&dir).unwrap();
    k.add(0, &[action(1)]).unwrap();
    drop(k);
    // A crash after the values of position 2 were kept, before its record.
    let mut v = Values::open(&dir.join("values.sqlite")).unwrap();
    let key = action(2).facts[0].id.to_string();
    v.put(&[Entry {
        key: key.clone(),
        position: 2,
        value: r#"{"text":"half"}"#.into(),
    }])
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
    let mut k = Kernel::open(&dir).unwrap();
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
    // Its values are all still there: nothing was forgotten.
    let v = Values::open(&dir.join("values.sqlite")).unwrap();
    assert!(v.get(action(2).facts[0].id.as_str()).unwrap().is_some());
}
