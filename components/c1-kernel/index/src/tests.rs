//! The indexes' mechanical tests: what is taken comes back, references
//! follow redaction, the guard's snapshot, another format rebuilt.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use kernel_form::{Action, Fact, FactKind, Held, Id, Time, Use, Value};

use crate::Index;

fn path(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("uniti-index-{}-{name}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("index.sqlite")
}

fn id(n: u64) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).unwrap()
}

fn fact(n: u64, entity: u64, kind: FactKind, value: Option<Value>, target: Option<u64>) -> Fact {
    Fact {
        id: id(n),
        entity: id(entity),
        property: "alex/rental/customer".into(),
        value,
        valid: Time::parse("2026-10-06").unwrap(),
        kind,
        target: target.map(id),
        version: "alex/rental@1.0.0".into(),
    }
}

fn action(n: u64, key: Option<&str>, facts: Vec<Fact>) -> Action {
    Action {
        id: id(n),
        recorded: "2026-12-13T09:00:00+07:00".into(),
        actor: id(1),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: "direct".into(),
        name: Some("Rental recorded".into()),
        reason: None,
        confidence: None,
        authority: None,
        task: None,
        request_key: key.map(str::to_owned),
        kind: Some("alex/rental/record_rental".into()),
        attachments: Vec::new(),
        facts,
    }
}

/// Rental 30 refers to customer 40; then the reference is redacted.
fn two() -> (Action, Action) {
    let budi = Some(Value::Reference(id(40)));
    let first = action(
        100,
        Some("r-1"),
        vec![fact(200, 30, FactKind::Statement, budi, None)],
    );
    let redact = action(
        101,
        None,
        vec![fact(201, 30, FactKind::Redaction, None, Some(200))],
    );
    (first, redact)
}

#[test]
fn facts_come_back_by_entity_and_property() {
    let (first, redact) = two();
    let mut ix = Index::open(&path("facts")).unwrap();
    ix.add(&[(1, &first), (2, &redact)]).unwrap();
    let rows = ix.facts(&id(30), "alex/rental/customer").unwrap();
    assert_eq!(rows.len(), 2);
    let mut stated = first.facts[0].clone();
    stated.value = None;
    assert_eq!(rows[0].fact, stated);
    assert_eq!((rows[1].position, rows[1].place), (2, 0));
    assert_eq!(ix.properties(&id(30)).unwrap(), ["alex/rental/customer"]);
    assert_eq!(ix.last().unwrap().map(|l| l.0), Some(2));
    let frame = ix.frame(1).unwrap().unwrap();
    assert!(frame.has_name && frame.action.facts.is_empty() && frame.action.name.is_none());
    assert_eq!(
        ix.by_request_key(&id(1), "r-1").unwrap(),
        Some((1, id(100)))
    );
    assert_eq!(ix.by_request_key(&id(2), "r-1").unwrap(), None);
    assert!(ix.any_date().unwrap());
}

#[test]
fn a_redaction_takes_its_reference_away() {
    let (first, redact) = two();
    let mut ix = Index::open(&path("refers")).unwrap();
    ix.add(&[(1, &first)]).unwrap();
    assert_eq!(
        ix.referring(&id(40)).unwrap(),
        [(id(30), "alex/rental/customer".to_owned())]
    );
    ix.add(&[(2, &redact)]).unwrap();
    assert!(ix.referring(&id(40)).unwrap().is_empty());
}

#[test]
fn the_guard_asks_only_what_the_group_names() {
    let (first, redact) = two();
    let mut ix = Index::open(&path("snapshot")).unwrap();
    ix.add(&[(1, &first)]).unwrap();
    let s = ix.snapshot(std::slice::from_ref(&redact)).unwrap();
    assert_eq!(s.last().map(|l| l.0), Some(1));
    assert_eq!(s.use_of(&id(200)), Some(Use::Fact));
    assert_eq!(s.use_of(&id(30)), Some(Use::Entity));
    assert_eq!(s.use_of(&id(101)), None);
    assert_eq!(s.fact(&id(200)).map(|f| f.0), Some(id(30)));
    let again = action(102, Some("r-1"), Vec::new());
    let s = ix.snapshot(&[again]).unwrap();
    assert!(s.request_key_used(&id(1), "r-1"));
}

#[test]
fn another_format_is_dropped_and_built_again() {
    let p = path("format");
    let (first, _) = two();
    let mut ix = Index::open(&p).unwrap();
    ix.add(&[(1, &first)]).unwrap();
    ix.db
        .execute(
            "UPDATE indexed_mark SET value = '0' WHERE name = 'format'",
            [],
        )
        .unwrap();
    drop(ix);
    let ix = Index::open(&p).unwrap();
    assert_eq!(ix.last().unwrap(), None);
}

#[test]
fn the_actions_that_name_a_file_are_its_holders() {
    let scan = kernel_form::Fingerprint::parse(&shared::canonical::sha256(b"scan")).unwrap();
    let (mut first, mut redact) = two();
    first.attachments = vec![scan.clone()];
    redact.attachments = vec![scan.clone()];
    let mut ix = Index::open(&path("holders")).unwrap();
    ix.add(&[(1, &first), (2, &redact)]).unwrap();
    assert_eq!(ix.holders(&scan).unwrap(), [1, 2]);
    let other = kernel_form::Fingerprint::parse(&shared::canonical::sha256(b"other")).unwrap();
    assert!(ix.holders(&other).unwrap().is_empty());
}
