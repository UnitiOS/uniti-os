//! Door 3 on a kernel on disk: rentals with a price, a date, and tags,
//! scanned with each filter, at two valid times, at a past *R*, and with a
//! value redacted.

use std::ops::Bound::{Excluded, Included, Unbounded};

use kernel_form::{Action, Fact, FactKind, Time, Value};

use crate::tests::{action as whole, folder, id};
use crate::{AsOf, Error, Filter, Kernel, Kind, Match, Property, Scan};

const PRICE: &str = "alex/rental/price";
const START: &str = "alex/rental/start";
const TAGS: &str = "alex/rental/tags";
const PICKED_UP: &str = "alex/rental/picked_up";

fn price(n: &str, unit: &str) -> Value {
    Value::Number {
        number: n.into(),
        unit: Some(unit.into()),
    }
}

fn text(t: &str) -> Value {
    Value::Text {
        text: t.into(),
        lang: None,
    }
}

fn fact(n: u64, entity: u64, property: &str, value: Value) -> Fact {
    Fact {
        id: id(n),
        entity: id(entity),
        property: property.into(),
        value: Some(value),
        valid: Time::parse("2026-10-01").unwrap(),
        kind: FactKind::Statement,
        target: None,
        version: "alex/rental@1.0.0".into(),
    }
}

fn action(n: u64, facts: Vec<Fact>) -> Action {
    Action { facts, ..whole(n) }
}

/// Rentals 50 – 53. Position 1 states them; position 2 raises 50's price
/// from 1 November; position 3 redacts 53's price.
fn kernel(name: &str) -> Kernel {
    let mut k = Kernel::birth(&folder(name), Kind::Main, "+07:00").unwrap();
    k.register(&[
        Property::new(PRICE, false, false),
        Property::new(START, false, false),
        Property::new(TAGS, true, false),
        Property::new(PICKED_UP, false, false),
    ])
    .unwrap();
    let stated = vec![
        fact(301, 50, PRICE, price("50000", "IDR")),
        fact(302, 51, PRICE, price("150000", "IDR")),
        fact(303, 52, PRICE, price("99.5", "USD")),
        fact(304, 53, PRICE, price("75000", "IDR")),
        fact(305, 50, START, Value::Date("2026-10-06".into())),
        fact(306, 51, START, Value::Date("2026-10-07".into())),
        fact(307, 50, TAGS, text("Weekend tent")),
        fact(308, 50, TAGS, text("Budi's own")),
        fact(309, 51, TAGS, text("weekend")),
        fact(
            310,
            50,
            PICKED_UP,
            Value::Instant("2026-10-06T09:00:00+07:00".into()),
        ),
    ];
    let raised = Fact {
        kind: FactKind::Replacement,
        target: Some(id(301)),
        valid: Time::parse("2026-11-01").unwrap(),
        ..fact(311, 50, PRICE, price("160000", "IDR"))
    };
    let redacted = Fact {
        kind: FactKind::Redaction,
        target: Some(id(304)),
        value: None,
        ..fact(312, 53, PRICE, price("0", "IDR"))
    };
    for (i, facts) in [stated, vec![raised], vec![redacted]]
        .into_iter()
        .enumerate()
    {
        k.add(i as u64, &[action(i as u64 + 1, facts)]).unwrap();
    }
    k
}

fn scan(property: &str, t: &str, filter: Option<Filter>) -> Scan {
    Scan {
        property: property.into(),
        t: Time::parse(t).unwrap(),
        r: AsOf::Position(3),
        filter,
    }
}

/// The last two digits of each fact given.
fn given(k: &Kernel, s: &Scan) -> Vec<String> {
    k.with_property(s, None)
        .unwrap()
        .iter()
        .flat_map(|(e, hs)| {
            assert!(hs.iter().all(|h| h.fact.entity == *e));
            hs.iter().map(|h| {
                let n = u64::from_str_radix(&h.fact.id.as_str()[24..], 16).unwrap();
                format!("{n}{}", if h.redacted { " redacted" } else { "" })
            })
        })
        .collect()
}

#[test]
fn with_no_filter_every_entity_comes_with_what_holds() {
    let k = kernel("every");
    let prices = scan(PRICE, "2026-10-15", None);
    assert_eq!(given(&k, &prices), ["301", "302", "303", "304 redacted"]);
    let later = scan(PRICE, "2026-11-15", None);
    assert_eq!(given(&k, &later), ["311", "302", "303", "304 redacted"]);
    // As known before the price was raised.
    let before = Scan {
        r: AsOf::Position(1),
        ..later
    };
    assert_eq!(given(&k, &before), ["301", "302", "303", "304 redacted"]);
    assert!(given(&k, &scan(PRICE, "2026-09-30", None)).is_empty());
    // With its provenance.
    let found = k.with_property(&prices, None).unwrap();
    assert_eq!(
        found[0].1[0].action.name.as_deref(),
        Some("Rental 1 recorded")
    );
}

#[test]
fn numbers_are_compared_exactly_and_only_in_one_unit() {
    let k = kernel("numbers");
    let of = |t, f| given(&k, &scan(PRICE, t, Some(f)));
    let idr = |n: &str| price(n, "IDR");
    let t = "2026-10-15";
    assert_eq!(of(t, Filter::Equal(idr("150000"))), ["302"]);
    assert_eq!(
        of(t, Filter::OneOf(vec![idr("50000"), price("99.5", "USD")])),
        ["301", "303"]
    );
    // 150,000 is more than 50,000, though "1" is written before "5"; the
    // redacted price is let through by none.
    let range = |a, b| of(t, Filter::Range(a, b));
    assert_eq!(range(Included(idr("50000")), Unbounded), ["301", "302"]);
    assert_eq!(range(Excluded(idr("50000")), Unbounded), ["302"]);
    assert_eq!(range(Included(idr("0")), Excluded(idr("150000"))), ["301"]);
    assert_eq!(
        range(Included(idr("0")), Included(idr("150000"))),
        ["301", "302"]
    );
    assert_eq!(of(t, Filter::Present), ["301", "302", "303"]);
    assert!(of("2026-11-15", Filter::Equal(idr("50000"))).is_empty());
}

#[test]
fn dates_instants_and_texts_have_their_filters() {
    let k = kernel("others");
    let t = "2026-10-15";
    let day = |d: &str| Value::Date(d.into());
    let from = Filter::Range(Included(day("2026-10-07")), Unbounded);
    assert_eq!(given(&k, &scan(START, t, Some(from))), ["306"]);
    // The same moment, written in another zone.
    let moment = Filter::Equal(Value::Instant("2026-10-06T02:00:00+00:00".into()));
    assert_eq!(given(&k, &scan(PICKED_UP, t, Some(moment))), ["310"]);
    let tags = |asked: &str, m| given(&k, &scan(TAGS, t, Some(Filter::Text(asked.into(), m))));
    assert_eq!(tags("weekend", Match::Exact), ["309"]);
    assert_eq!(tags("weekend", Match::WordStart), ["307", "309"]);
    assert_eq!(tags("eeken", Match::WordStart), Vec::<String>::new());
    assert_eq!(tags("eeken", Match::Part), ["307", "309"]);
}

#[test]
fn a_range_with_no_order_is_refused() {
    let k = kernel("refused");
    let refused = |a, b| {
        let s = scan(PRICE, "2026-10-15", Some(Filter::Range(a, b)));
        matches!(k.with_property(&s, None), Err(Error::NotARange))
    };
    assert!(refused(Unbounded, Unbounded));
    assert!(refused(Included(text("a")), Unbounded));
    assert!(refused(
        Included(price("1", "IDR")),
        Included(price("2", "USD"))
    ));
    let unknown = scan("alex/rental/none", "2026-10-15", None);
    assert!(matches!(
        k.with_property(&unknown, None),
        Err(Error::Unregistered(_))
    ));
}
