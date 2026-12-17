//! The indexes' mechanical tests: what is taken comes back, references
//! follow redaction, the guard's snapshot, another format rebuilt, the
//! search index.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use kernel_form::{Action, Fact, FactKind, Held, Id, Time, Use, Value};

use crate::{Index, Match};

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
        [(id(30), "alex/rental/customer".to_owned(), vec![id(200)])]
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

fn named(n: u64, entity: u64, kind: FactKind, name: Option<&str>, target: Option<u64>) -> Fact {
    Fact {
        property: "alex/rental/name".into(),
        ..fact(
            n,
            entity,
            kind,
            name.map(|t| Value::Text {
                text: t.into(),
                lang: None,
            }),
            target,
        )
    }
}

fn found(ix: &Index, text: &str, matching: Match) -> Vec<(u64, String)> {
    ix.search(text, matching, &["alex/rental/name".to_owned()])
        .unwrap()
        .into_iter()
        .map(|c| {
            let n = u64::from_str_radix(&c.fact.as_str()[24..], 16).unwrap();
            (n, c.written)
        })
        .collect()
}

#[test]
fn searchable_text_is_found_by_exact_word_start_and_part() {
    let mut ix = Index::open(&path("search")).unwrap();
    let marks: BTreeSet<String> = ["alex/rental/name".to_owned()].into();
    assert!(
        !ix.follow(&marks).unwrap(),
        "no facts yet: nothing to rebuild"
    );
    let stated = action(
        100,
        None,
        vec![
            named(200, 30, FactKind::Statement, Some("Budiman"), None),
            named(201, 31, FactKind::Statement, Some("Pak Budi"), None),
            named(202, 32, FactKind::Statement, Some("budi"), None),
            named(203, 33, FactKind::Statement, Some("Abudi"), None),
        ],
    );
    ix.add(&[(1, &stated)]).unwrap();
    let all = found(&ix, "BUDI", Match::Part);
    let order: Vec<u64> = all.iter().map(|f| f.0).collect();
    assert_eq!(order, [202, 200, 201, 203], "exact, word starts, part");
    assert_eq!(found(&ix, "budi", Match::Exact).len(), 1);
    assert_eq!(found(&ix, "budi", Match::WordStart).len(), 3);
    assert_eq!(found(&ix, "iman", Match::Part)[0].0, 200);
    assert_eq!(found(&ix, "bu", Match::WordStart).len(), 3, "short: read");
    assert!(
        found(&ix, "bdui", Match::Part).is_empty(),
        "no typing errors"
    );

    let odd = action(
        110,
        None,
        vec![
            named(210, 34, FactKind::Statement, Some("İx"), None),
            named(211, 35, FactKind::Statement, Some("Kota İstanbul"), None),
        ],
    );
    ix.add(&[(3, &odd)]).unwrap();
    assert_eq!(found(&ix, "İx", Match::Exact)[0].0, 210);
    assert_eq!(found(&ix, "istan", Match::WordStart)[0].0, 211);
    assert_eq!(found(&ix, "İSTANBUL", Match::Part)[0].0, 211);

    // A correction takes its target out; a redaction its own.
    let touched = action(
        101,
        None,
        vec![
            named(204, 30, FactKind::Correction, Some("Budi Man"), Some(200)),
            named(205, 31, FactKind::Redaction, None, Some(201)),
        ],
    );
    ix.add(&[(4, &touched)]).unwrap();
    let now: Vec<u64> = found(&ix, "budi", Match::Part)
        .iter()
        .map(|f| f.0)
        .collect();
    assert_eq!(now, [202, 204, 203]);

    // A mark taken away removes its values; added back, it asks for a rebuild.
    assert!(!ix.follow(&BTreeSet::new()).unwrap());
    assert!(found(&ix, "budi", Match::Part).is_empty());
    assert!(ix.follow(&marks).unwrap());
    // A rebuild not finished leaves the old, following the marks they hold.
    let half = ix.build_again(&marks, |b| {
        b.take(1, &stated).unwrap();
        false
    });
    assert!(!half.unwrap());
    assert_eq!(ix.last().unwrap().unwrap().0, 4);
    assert!(ix.searchable().is_empty() && found(&ix, "budi", Match::Part).is_empty());
    // Finished, it takes their place.
    let whole = ix.build_again(&marks, |b| {
        b.take(1, &stated).unwrap();
        b.take(2, &touched).unwrap();
        true
    });
    assert!(whole.unwrap());
    assert_eq!(ix.searchable(), &marks);
    assert_eq!(found(&ix, "budi", Match::Part).len(), 3);
}
