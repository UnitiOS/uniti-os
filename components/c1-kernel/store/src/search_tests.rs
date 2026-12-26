//! Door 11 on a kernel on disk: three customers and a supplier found by
//! their names, at two valid times, by concept, within a limit; a mark
//! added after the facts.

use kernel_form::{Action, Fact, FactKind, Id, TYPE_PROPERTY, Time, Value};

use crate::tests::{folder, id};
use crate::{Error, Found, Kernel, Kind, Match, Property, Search};

const NAME: &str = "alex/rental/name";
const NOTE: &str = "alex/rental/note";
const CUSTOMER: &str = "alex/rental/Customer";
const SUPPLIER: &str = "alex/rental/Supplier";

fn fact(n: u64, entity: u64, property: &str, value: Value, valid: &str) -> Fact {
    Fact {
        id: id(n),
        entity: id(entity),
        property: property.into(),
        value: Some(value),
        valid: Time::parse(valid).unwrap(),
        kind: FactKind::Statement,
        target: None,
        version: "alex/rental@1.0.0".into(),
    }
}

fn text(t: &str) -> Value {
    Value::Text {
        text: t.into(),
        lang: None,
    }
}

fn action(n: u64, facts: Vec<Fact>) -> Action {
    Action {
        id: id(100 + n),
        recorded: format!("2026-12-13T09:00:{n:02}+07:00"),
        actor: id(1),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: "direct".into(),
        name: None,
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

/// Entity 50 named "Budi Santoso", renamed "Pak Budi Santoso" from
/// 1 November; 51 "Budiman"; both customers. 52 "Toko Budi Jaya", a
/// supplier, with a note that is not searchable yet.
fn kernel(dir: &std::path::Path) -> Kernel {
    let mut k = Kernel::birth(dir, Kind::Main, "+07:00").unwrap();
    k.register(&[
        Property::new(NAME, false, true),
        Property::new(NOTE, false, false),
    ])
    .unwrap();
    let typed = |n, e, concept: &str| {
        fact(
            n,
            e,
            TYPE_PROPERTY,
            Value::Choice(concept.into()),
            "2026-10-01",
        )
    };
    let first = action(
        1,
        vec![
            typed(200, 50, CUSTOMER),
            fact(201, 50, NAME, text("Budi Santoso"), "2026-10-01"),
            typed(202, 51, CUSTOMER),
            fact(203, 51, NAME, text("Budiman"), "2026-10-01"),
            typed(204, 52, SUPPLIER),
            fact(205, 52, NAME, text("Toko Budi Jaya"), "2026-10-01"),
            fact(
                206,
                52,
                NOTE,
                text("Budi delivers on Mondays"),
                "2026-10-01",
            ),
        ],
    );
    let renamed = action(
        2,
        vec![Fact {
            kind: FactKind::Replacement,
            target: Some(id(201)),
            ..fact(207, 50, NAME, text("Pak Budi Santoso"), "2026-11-01")
        }],
    );
    k.add(0, &[first, renamed]).unwrap();
    k
}

fn search(text: &str, t: &str) -> Search {
    Search {
        text: text.into(),
        matching: Match::Part,
        properties: vec![NAME.into()],
        concepts: None,
        t: Time::parse(t).unwrap(),
        limit: 10,
    }
}

/// Each entity found, with the names it matched by.
fn names(found: &[Found]) -> Vec<(Id, Vec<String>)> {
    found
        .iter()
        .map(|f| {
            let written = f
                .matched
                .iter()
                .map(|(_, h)| match &h.fact.value {
                    Some(Value::Text { text, .. }) => text.clone(),
                    other => panic!("{other:?}"),
                })
                .collect();
            (f.entity.clone(), written)
        })
        .collect()
}

#[test]
fn names_are_found_as_they_hold_at_the_time_asked() {
    let k = kernel(&folder("search-time"));
    let now = k.search(&search("BUDI", "2026-12-01")).unwrap();
    assert_eq!(
        names(&now),
        [
            (id(51), vec!["Budiman".to_owned()]),
            (id(50), vec!["Pak Budi Santoso".to_owned()]),
            (id(52), vec!["Toko Budi Jaya".to_owned()]),
        ]
    );
    let before = k.search(&search("budi", "2026-10-15")).unwrap();
    assert_eq!(names(&before)[0], (id(50), vec!["Budi Santoso".to_owned()]));
    assert_eq!(now[0].matched[0].1.position, 1, "with its provenance");
}

#[test]
fn concepts_and_the_limit_narrow_before_counting() {
    let k = kernel(&folder("search-narrow"));
    let customers = Search {
        concepts: Some(vec![CUSTOMER.into()]),
        limit: 1,
        ..search("budi", "2026-12-01")
    };
    let found = k.search(&customers).unwrap();
    assert_eq!(names(&found), [(id(51), vec!["Budiman".to_owned()])]);
    let exact = Search {
        matching: Match::Exact,
        ..search("budiman", "2026-12-01")
    };
    assert_eq!(k.search(&exact).unwrap().len(), 1);
    let note = Search {
        properties: vec![NOTE.into()],
        ..search("budi", "2026-12-01")
    };
    assert!(matches!(k.search(&note), Err(Error::NotSearchable(p)) if p == NOTE));
}

#[test]
fn a_mark_added_later_takes_the_values_of_the_past() {
    let dir = folder("search-mark");
    let mut k = kernel(&dir);
    k.register(&[Property::new(NOTE, false, true)]).unwrap();
    let note = Search {
        properties: vec![NOTE.into()],
        ..search("mon", "2026-12-01")
    };
    assert_eq!(k.search(&note).unwrap()[0].entity, id(52));
    drop(k);
    let mut k = Kernel::open(&dir).unwrap();
    assert_eq!(k.search(&note).unwrap().len(), 1, "kept on opening");
    k.register(&[Property::new(NOTE, false, false)]).unwrap();
    assert!(matches!(k.search(&note), Err(Error::NotSearchable(_))));
}
