//! The doors that read, on a kernel on disk: Budi's name stated, replaced,
//! and corrected; a rental that refers to him; its reference redacted.

use kernel_form::{Action, Fact, FactKind, Id, Time, Value};

use crate::tests::{folder, id};
use crate::{AsOf, Ask, Error, Holding, Kernel, Kind, Property};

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
        kind: None,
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
        .holds(&[
            ask(budi(), NAME, "2026-10-05", AsOf::Position(1)),
            ask(budi(), NAME, "2026-10-05", AsOf::Position(4)),
            ask(budi(), NAME, "2026-10-12", AsOf::Position(4)),
            ask(budi(), NAME, "2026-09-30", AsOf::Position(4)),
        ])
        .unwrap();
    let got: Vec<Vec<String>> = got.iter().map(|h| values(h)).collect();
    assert_eq!(
        got,
        [vec!["Budi"], vec!["Budi S."], vec!["Budi Santoso"], vec![]]
    );
    let h = &k
        .holds(&[ask(budi(), NAME, "2026-10-05", AsOf::Position(4))])
        .unwrap()[0][0];
    assert_eq!(h.position, 4);
    assert_eq!(h.action.name.as_deref(), Some("Name corrected"));
    assert!(h.action.facts.is_empty());
    // As known at an instant: before the correction was recorded.
    let before = AsOf::Instant(time("2026-12-13T09:00:03+07:00").seconds(0).unwrap());
    let got = k.holds(&[ask(budi(), NAME, "2026-10-05", before)]).unwrap();
    assert_eq!(values(&got[0]), ["Budi"]);
}

#[test]
fn door_2_needs_the_register() {
    let k = kernel("register");
    let got = k.holds(&[ask(
        budi(),
        "alex/rental/phone",
        "2026-10-05",
        AsOf::Position(4),
    )]);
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
        )
        .unwrap();
    assert!(none.is_empty());
}

#[test]
fn door_5_gives_every_property_in_force() {
    let k = kernel("door5");
    let got = k
        .entity(&budi(), &time("2026-10-12"), AsOf::Position(4))
        .unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(
        (got[0].0.as_str(), values(&got[0].1)),
        (NAME, vec!["Budi Santoso".to_owned()])
    );
    assert!(
        k.entity(&budi(), &time("2026-09-01"), AsOf::Position(4))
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
        )
        .unwrap();
    assert_eq!(found[0].len(), 1);
    assert_eq!(found[0][0].fact.entity, rental());
    assert_eq!(found[0][0].action.name.as_deref(), Some("Rental recorded"));
    assert!(found[1].is_empty());
    // Not yet valid on 5 October; not of another property.
    let early = k
        .referring(&[budi()], &time("2026-10-05"), AsOf::Position(4), None)
        .unwrap();
    assert!(early[0].is_empty());
    let other = ["alex/rental/driver".to_owned()];
    let filtered = k
        .referring(
            &[budi()],
            &time("2026-10-07"),
            AsOf::Position(4),
            Some(&other),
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
        .referring(&[budi()], &time("2026-10-07"), AsOf::Position(5), None)
        .unwrap();
    assert!(after[0].is_empty());
    let held = k
        .holds(&[ask(rental(), CUSTOMER, "2026-10-07", AsOf::Position(5))])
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
