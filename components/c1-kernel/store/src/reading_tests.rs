//! The doors that read, on a kernel on disk: Budi's name stated, replaced,
//! and corrected; a rental that refers to him; its reference redacted.

use kernel_form::{Action, Fact, FactKind, Id, Time, Value};

use crate::tests::{folder, id};
use crate::{AsOf, Ask, Error, Holding, Kernel, Kind, Match, Property, Scan, Search};

const NAME: &str = "alex/rental/customer_name";
const CUSTOMER: &str = "alex/rental/customer";

fn budi() -> Id {
    id(50)
}

fn rental() -> Id {
    id(60)
}

fn text(t: &str) -> Option<Value> {
    Some(Value::Text {
        text: t.into(),
        lang: None,
    })
}

fn time(t: &str) -> Time {
    Time::parse(t).unwrap()
}

#[allow(clippy::too_many_arguments)]
fn fact(
    n: u64,
    entity: Id,
    property: &str,
    kind: FactKind,
    value: Option<Value>,
    valid: &str,
    target: Option<u64>,
) -> Fact {
    Fact {
        id: id(n),
        entity,
        property: property.into(),
        value,
        valid: time(valid),
        kind,
        target: target.map(id),
        version: "alex/rental@1.0.0".into(),
    }
}

fn action(n: u64, name: &str, facts: Vec<Fact>) -> Action {
    Action {
        id: id(100 + n),
        recorded: format!("2026-12-13T09:00:{n:02}+07:00"),
        actor: id(1),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: "direct".into(),
        name: Some(name.into()),
        reason: None,
        confidence: None,
        authority: None,
        task: None,
        request_key: None,
        sent: None,
        kind: None,
        proposed: None,
        attachments: Vec::new(),
        facts,
    }
}

/// Positions 1 – 4: the name stated, a rental referring to Budi, the name
/// replaced from 10 October, the first name corrected.
fn kernel(name: &str) -> Kernel {
    use FactKind::*;
    let mut k = Kernel::birth(&folder(name), Kind::Main, "+07:00").unwrap();
    k.register(&[
        Property::new(NAME, false, false),
        Property::new(CUSTOMER, false, false),
    ])
    .unwrap();
    let actions = [
        action(
            1,
            "Customer recorded",
            vec![fact(
                201,
                budi(),
                NAME,
                Statement,
                text("Budi"),
                "2026-10-01",
                None,
            )],
        ),
        action(
            2,
            "Rental recorded",
            vec![fact(
                202,
                rental(),
                CUSTOMER,
                Statement,
                Some(Value::Reference(budi())),
                "2026-10-06",
                None,
            )],
        ),
        action(
            3,
            "Name changed",
            vec![fact(
                203,
                budi(),
                NAME,
                Replacement,
                text("Budi Santoso"),
                "2026-10-10",
                Some(201),
            )],
        ),
        action(
            4,
            "Name corrected",
            vec![fact(
                204,
                budi(),
                NAME,
                Correction,
                text("Budi S."),
                "2026-10-01",
                Some(201),
            )],
        ),
    ];
    for (i, a) in actions.iter().enumerate() {
        k.add(i as u64, std::slice::from_ref(a)).unwrap();
    }
    k
}

fn values(h: &[Holding]) -> Vec<String> {
    h.iter()
        .map(|h| match (&h.fact.value, h.redacted) {
            (_, true) => "redacted".to_owned(),
            (Some(Value::Text { text, .. }), _) => text.clone(),
            (Some(Value::Reference(r)), _) => format!("-> {r}"),
            other => format!("{other:?}"),
        })
        .collect()
}

fn ask(entity: Id, property: &str, t: &str, r: AsOf) -> Ask {
    Ask {
        entity,
        property: property.into(),
        t: time(t),
        r,
    }
}

#[test]
fn door_2_reads_at_two_times_with_provenance() {
    let k = kernel("door2");
    let got = k
        .holds(
            &[
                ask(budi(), NAME, "2026-10-05", AsOf::Position(1)),
                ask(budi(), NAME, "2026-10-05", AsOf::Position(4)),
                ask(budi(), NAME, "2026-10-12", AsOf::Position(4)),
                ask(budi(), NAME, "2026-09-30", AsOf::Position(4)),
            ],
            None,
        )
        .unwrap();
    let got: Vec<Vec<String>> = got.iter().map(|h| values(h)).collect();
    assert_eq!(
        got,
        [vec!["Budi"], vec!["Budi S."], vec!["Budi Santoso"], vec![]]
    );
    let h = &k
        .holds(&[ask(budi(), NAME, "2026-10-05", AsOf::Position(4))], None)
        .unwrap()[0][0];
    assert_eq!(h.position, 4);
    assert_eq!(h.action.name.as_deref(), Some("Name corrected"));
    assert!(h.action.facts.is_empty());
    // As known at an instant: before the correction was recorded.
    let before = AsOf::Instant(time("2026-12-13T09:00:03+07:00").seconds(0).unwrap());
    let got = k
        .holds(&[ask(budi(), NAME, "2026-10-05", before)], None)
        .unwrap();
    assert_eq!(values(&got[0]), ["Budi"]);
}

#[test]
fn door_2_needs_the_register() {
    let k = kernel("register");
    let got = k.holds(
        &[ask(
            budi(),
            "alex/rental/phone",
            "2026-10-05",
            AsOf::Position(4),
        )],
        None,
    );
    assert!(matches!(got, Err(Error::Unregistered(p)) if p == "alex/rental/phone"));
}

#[test]
fn door_4_gives_the_periods_across_a_range() {
    let k = kernel("door4");
    let periods = k
        .history(
            &budi(),
            NAME,
            &time("2026-09-25"),
            &time("2026-11-01"),
            AsOf::Position(4),
            None,
        )
        .unwrap();
    let got: Vec<(String, Vec<String>)> = periods
        .iter()
        .map(|p| (p.from.as_str().to_owned(), values(&p.holding)))
        .collect();
    assert_eq!(
        got,
        [
            ("2026-09-25".to_owned(), vec![]),
            ("2026-10-01".to_owned(), vec!["Budi S.".to_owned()]),
            ("2026-10-10".to_owned(), vec!["Budi Santoso".to_owned()]),
        ]
    );
    let none = k
        .history(
            &budi(),
            NAME,
            &time("2026-11-01"),
            &time("2026-10-01"),
            AsOf::Position(4),
            None,
        )
        .unwrap();
    assert!(none.is_empty());
}

#[test]
fn door_5_gives_every_property_in_force() {
    let k = kernel("door5");
    let got = k
        .entity(&budi(), &time("2026-10-12"), AsOf::Position(4), None)
        .unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(
        (got[0].0.as_str(), values(&got[0].1)),
        (NAME, vec!["Budi Santoso".to_owned()])
    );
    assert!(
        k.entity(&budi(), &time("2026-09-01"), AsOf::Position(4), None)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn door_10_reads_references_backward_and_a_redaction_hides_one() {
    let mut k = kernel("door10");
    let found = k
        .referring(
            &[budi(), rental()],
            &time("2026-10-07"),
            AsOf::Position(4),
            None,
            None,
        )
        .unwrap();
    assert_eq!(found[0].len(), 1);
    assert_eq!(found[0][0].fact.entity, rental());
    assert_eq!(found[0][0].action.name.as_deref(), Some("Rental recorded"));
    assert!(found[1].is_empty());
    // Not yet valid on 5 October; not of another property.
    let early = k
        .referring(
            &[budi()],
            &time("2026-10-05"),
            AsOf::Position(4),
            None,
            None,
        )
        .unwrap();
    assert!(early[0].is_empty());
    let other = ["alex/rental/driver".to_owned()];
    let filtered = k
        .referring(
            &[budi()],
            &time("2026-10-07"),
            AsOf::Position(4),
            Some(&other),
            None,
        )
        .unwrap();
    assert!(filtered[0].is_empty());

    let redact = action(
        5,
        "Reference erased",
        vec![fact(
            205,
            rental(),
            CUSTOMER,
            FactKind::Redaction,
            None,
            "2026-10-06",
            Some(202),
        )],
    );
    k.add(4, &[redact]).unwrap();
    let after = k
        .referring(
            &[budi()],
            &time("2026-10-07"),
            AsOf::Position(5),
            None,
            None,
        )
        .unwrap();
    assert!(after[0].is_empty());
    let held = k
        .holds(
            &[ask(rental(), CUSTOMER, "2026-10-07", AsOf::Position(5))],
            None,
        )
        .unwrap();
    assert_eq!(values(&held[0]), ["redacted"]);
    assert_eq!(held[0][0].fact.value, None);
}

#[test]
fn door_6_streams_whole_actions_and_door_13_tells_the_state() {
    let k = kernel("door6");
    let state = k.state();
    assert_eq!((state.last, state.kind), (4, Kind::Main));
    let changes = k.changes(3, 10).unwrap();
    assert_eq!(changes.len(), 2);
    assert_eq!(changes[0].1.facts[0].value, text("Budi Santoso"));
    assert!(k.changes(5, 10).unwrap().is_empty());
}

/// What every door that gives an action says of its own words, at the two
/// positions of [`an_actions_words_at_every_door`].
fn words_at_every_door(k: &Kernel) -> Vec<(&'static str, Action)> {
    let (t, r) = (time("2026-12-01"), AsOf::Position(2));
    let frame = |h: &Holding| h.action.clone();
    let mut out = Vec::new();
    let ask = Ask {
        entity: budi(),
        property: NAME.into(),
        t: t.clone(),
        r,
    };
    out.extend(
        k.holds(&[ask], None).unwrap()[0]
            .iter()
            .map(|h| ("2", frame(h))),
    );
    let scan = Scan {
        property: NAME.into(),
        t: t.clone(),
        r,
        filter: None,
    };
    for (_, hs) in k.with_property(&scan, None).unwrap() {
        out.extend(hs.iter().map(|h| ("3", frame(h))));
    }
    let (from, until) = (time("2020-01-01"), time("2030-01-01"));
    for p in k.history(&budi(), NAME, &from, &until, r, None).unwrap() {
        out.extend(p.holding.iter().map(|h| ("4", frame(h))));
    }
    for (_, hs) in k.entity(&rental(), &t, r, None).unwrap() {
        out.extend(hs.iter().map(|h| ("5", frame(h))));
    }
    for hs in k.referring(&[budi()], &t, r, None, None).unwrap() {
        out.extend(hs.iter().map(|h| ("10", frame(h))));
    }
    let search = Search {
        text: "Budi".into(),
        matching: Match::Exact,
        properties: vec![NAME.into()],
        concepts: None,
        t,
        limit: 9,
    };
    for found in k.search(&search).unwrap() {
        out.extend(found.matched.iter().map(|(_, h)| ("11", frame(h))));
    }
    out
}

/// F-31: an action's own words are given with its provenance at every door,
/// also once the indexes were built again — lost, one group behind, or a
/// property marked searchable.
#[test]
fn an_actions_words_at_every_door() {
    let dir = folder("words-at-doors");
    let mut k = Kernel::birth(&dir, Kind::Main, "+07:00").unwrap();
    let marks = |searchable| {
        [
            Property::new(NAME, false, searchable),
            Property::new(CUSTOMER, false, false),
        ]
    };
    k.register(&marks(true)).unwrap();
    let said = |a: Action, n: u64| Action {
        reason: Some(format!("reason {n}")),
        confidence: Some(format!("confidence {n}")),
        authority: Some(format!("authority {n}")),
        ..a
    };
    let stated = FactKind::Statement;
    let name = fact(201, budi(), NAME, stated, text("Budi"), "2026-10-06", None);
    let refers = Some(Value::Reference(budi()));
    let refers = fact(202, rental(), CUSTOMER, stated, refers, "2026-10-06", None);
    let first = said(action(1, "Customer recorded", vec![name]), 1);
    let second = said(action(2, "Rental recorded", vec![refers]), 2);
    k.add(0, std::slice::from_ref(&first)).unwrap();
    drop(k);
    let one = std::fs::read(dir.join("index.sqlite")).unwrap();
    let mut k = Kernel::open(&dir).unwrap();
    k.add(1, std::slice::from_ref(&second)).unwrap();
    let same = |k: &Kernel, doors: &[&str]| {
        let found = words_at_every_door(k);
        let given: Vec<&str> = found.iter().map(|(door, _)| *door).collect();
        assert_eq!(given, doors);
        for (door, a) in found {
            let of = if a.id == first.id { &first } else { &second };
            assert_eq!(a.words(), of.words(), "door {door}");
        }
    };
    let doors = ["2", "3", "4", "5", "10", "11"];
    same(&k, &doors);
    drop(k);
    let lose = || {
        for f in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
            let _ = std::fs::remove_file(dir.join(f));
        }
    };
    lose();
    let k = Kernel::open(&dir).unwrap();
    same(&k, &doors);
    drop(k);
    // One group behind, as a power cut may leave them.
    lose();
    std::fs::write(dir.join("index.sqlite"), one).unwrap();
    let mut k = Kernel::open(&dir).unwrap();
    same(&k, &doors);
    // Marked searchable: the indexes are built again.
    k.register(&marks(false)).unwrap();
    k.register(&marks(true)).unwrap();
    same(&k, &doors);
}

/// "Plus this action" (D-104): every door that reads answers as if the
/// action were recorded — and then, once it is, the same; before its place,
/// as without it. Nothing is kept of one only asked about.
#[test]
fn an_action_not_recorded_is_read_as_if_it_were() {
    use FactKind::*;
    let mut k = kernel("plus");
    let name = |n, kind, value, valid, target| fact(n, budi(), NAME, kind, value, valid, target);
    let other = id(61);
    let added = action(
        5,
        "Put right",
        vec![
            name(210, Retraction, None, "2026-10-20", Some(203)),
            name(211, Statement, text("Budi S."), "2026-10-25", None),
            fact(
                212,
                other.clone(),
                CUSTOMER,
                Statement,
                Some(Value::Reference(budi())),
                "2026-10-06",
                None,
            ),
        ],
    );
    let t = time("2026-10-26");
    let asked = |k: &Kernel, plus: Option<&Action>, r: AsOf| {
        let asks = [ask(budi(), NAME, "2026-10-26", r)];
        let scan = Scan {
            property: NAME.into(),
            t: t.clone(),
            r,
            filter: Some(crate::Filter::Equal(text("Budi S.").unwrap())),
        };
        (
            k.holds(&asks, plus).unwrap(),
            k.with_property(&scan, plus).unwrap(),
            k.history(&budi(), NAME, &time("2026-10-01"), &t, r, plus)
                .unwrap(),
            k.entity(&other, &t, r, plus).unwrap(),
            k.referring(&[budi()], &t, r, None, plus).unwrap(),
        )
    };
    let (before, after) = (AsOf::Position(4), AsOf::Position(5));
    let without = asked(&k, None, before);
    let with = asked(&k, Some(&added), after);
    assert_eq!(with.1.len(), 1);
    assert_eq!((with.3.len(), with.4[0].len()), (1, 2));
    assert_eq!(asked(&k, Some(&added), before), without);
    assert_eq!(asked(&k, None, after), without);
    k.add(4, std::slice::from_ref(&added)).unwrap();
    assert_eq!(asked(&k, None, after), with);
}

/// Door 2 by identifier, and the times of door 4: what the judge of an
/// action needs to know of the facts it touches, and of what comes after.
#[test]
fn a_fact_by_its_identifier_and_the_times_that_follow() {
    let k = kernel("named");
    let found = k.facts(&[id(203), id(999)]).unwrap();
    let one = &found[0].as_ref().unwrap().fact;
    assert_eq!((&one.entity, one.property.as_str()), (&budi(), NAME));
    assert!(one.value.is_some() && found[1].is_none());
    let written = |after: &str, plus: Option<&Action>| -> Vec<String> {
        let found = k.later(&time(after), plus).unwrap();
        found.iter().map(|t| t.as_str().to_owned()).collect()
    };
    let all = written("2000-01-01", None);
    assert!(all.len() > 1);
    let seconds = |t: &String| time(t).seconds(7 * 3600);
    assert!(all.windows(2).all(|w| seconds(&w[0]) <= seconds(&w[1])));
    // Later than, never at; and what the action itself says.
    assert_eq!(written(&all[0], None), all[1..]);
    let far = "2040-01-01T00:00:00+07:00";
    let added = action(
        5,
        "Later",
        vec![fact(
            220,
            budi(),
            NAME,
            FactKind::Statement,
            text("B"),
            far,
            None,
        )],
    );
    assert_eq!(written("2039-12-31", Some(&added)), [far]);
    assert!(written("2040-01-01", Some(&added)).is_empty());
}
