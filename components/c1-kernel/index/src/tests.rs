//! The indexes' mechanical tests: what is taken comes back, references
//! follow redaction, the guard's snapshot, another format rebuilt, the
//! search index.

use std::collections::{BTreeSet, HashSet};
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
        sent: None,
        kind: Some("alex/rental/record_rental".into()),
        proposed: None,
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
    assert!(frame.facts.is_empty() && frame.name.as_deref() == Some(""));
    assert_eq!(
        ix.by_request_key(&id(1), "r-1")
            .unwrap()
            .map(|f| (f.0, f.1)),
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

/// Two thousand texts, all but every twelfth redacted: none is left
/// in the file, and the others are found as before.
#[test]
fn a_text_redacted_is_in_no_file() {
    let p = path("redacted");
    let marks: BTreeSet<String> = ["alex/rental/name".to_owned()].into();
    let mut ix = Index::open(&p).unwrap();
    ix.follow(&marks).unwrap();
    let mut x = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut random = || {
        let (a, b) = (next(), next());
        let (a, b) = (format!("{a:016x}"), format!("{b:016x}"));
        let (b, c) = b.split_at(4);
        let text = format!("{}-{}-4{}-8{}-{c}", &a[..8], &a[8..12], &a[13..], &b[1..]);
        Id::parse(&text).unwrap()
    };
    let (mut gone, mut kept, mut redactions) = (HashSet::new(), Vec::new(), Vec::new());
    for position in 1..=20 {
        let mut facts = Vec::new();
        for n in 0..100_usize {
            let mark = random().as_str()[..18].to_owned();
            let text = format!("{mark}{}", "q".repeat(n * 7 % 300));
            let stated = Fact {
                id: random(),
                entity: random(),
                ..named(1, 1, FactKind::Statement, Some(&text), None)
            };
            if n % 12 == 1 {
                kept.push(mark);
            } else {
                redactions.push(Fact {
                    id: random(),
                    kind: FactKind::Redaction,
                    value: None,
                    target: Some(stated.id.clone()),
                    ..stated.clone()
                });
                gone.insert(mark.into_bytes());
            }
            facts.push(stated);
        }
        ix.add(&[(position, &action(position, None, facts))])
            .unwrap();
    }
    let (batches, alone) = redactions.split_at(1500);
    for (position, some) in (21..).zip(batches.chunks(500)) {
        let a = action(position, None, some.to_vec());
        ix.add_batch(&[(position, &a)]).unwrap();
    }
    // Stopped before it wrote them anew: the next opening knows.
    drop(ix);
    let mut ix = Index::open(&p).unwrap();
    ix.finish().unwrap();
    ix.add(&[(24, &action(24, None, alone.to_vec()))]).unwrap();
    for entry in std::fs::read_dir(p.parent().unwrap()).unwrap() {
        let bytes = std::fs::read(entry.unwrap().path()).unwrap();
        let left = bytes.windows(18).filter(|w| gone.contains(*w)).count();
        assert_eq!(left, 0);
    }
    for mark in kept.iter().step_by(3) {
        let found = ix.search(mark, Match::Part, &["alex/rental/name".to_owned()]);
        assert_eq!(found.unwrap().len(), 1);
    }
}

/// Where the tables that hold texts, references, and types begin in the file:
/// one written anew begins elsewhere.
fn roots(ix: &Index) -> [i64; 3] {
    ["indexed_searched", "indexed_reference", "indexed_type"].map(|table| {
        let sql = "SELECT rootpage FROM sqlite_master WHERE name = ?1";
        ix.db.query_row(sql, [table], |row| row.get(0)).unwrap()
    })
}

/// A copy SQLite leaves when it moves a row is rare — 35 in 55,000 —, so the
/// way that leaves none is checked itself: the tables are written anew.
#[test]
fn what_redacts_writes_the_tables_anew() {
    let p = path("anew");
    let mut ix = Index::open(&p).unwrap();
    let (refers, redact) = two();
    let text = action(
        110,
        None,
        vec![named(210, 31, FactKind::Statement, Some("Budi"), None)],
    );
    let gone = action(
        111,
        None,
        vec![named(211, 31, FactKind::Redaction, None, Some(210))],
    );
    ix.add(&[(1, &refers), (2, &text)]).unwrap();
    let before = roots(&ix);
    ix.add(&[(3, &action(112, None, Vec::new()))]).unwrap();
    assert_eq!(roots(&ix), before, "nothing redacted");
    // A text redacted: the references and the types stay where they are.
    ix.add(&[(4, &gone)]).unwrap();
    let texts = roots(&ix);
    assert!(texts[0] != before[0] && texts[1..] == before[1..]);
    // In a batch: with the last of them, also after a crash.
    ix.add_batch(&[(5, &redact)]).unwrap();
    ix.add_batch(&[(6, &action(113, None, Vec::new()))])
        .unwrap();
    assert_eq!(roots(&ix), texts);
    drop(ix);
    let mut ix = Index::open(&p).unwrap();
    ix.finish().unwrap();
    let all = roots(&ix);
    assert!(all.iter().zip(&texts).all(|(a, b)| a != b));
    ix.finish().unwrap();
    assert_eq!(roots(&ix), all, "once");
    assert!(ix.referring(&id(40)).unwrap().is_empty());
}
