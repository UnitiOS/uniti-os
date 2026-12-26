//! The standard's examples of reading facts (`form/01` §4;
//! `conformance/19-reading-facts.md`), written as the kernel holds them, and
//! the kernel's own cases beyond them (D-45). Every action passes the
//! kernel's guard first, as it would on its way in.
//!
//! A fact is written as the standard's examples write one:
//! `label: entity property value valid TIME kind target`, the label, the
//! value, and the kind left out where there is none.

use std::collections::HashMap;

use kernel_form::{Action, Fact, FactKind, Guard, Held, Id, KernelError, Time, Use, Value};

use super::{AsOf, Entry, Question, holds};

const WIB: i64 = 7 * 3600;

fn id(n: u64) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).unwrap()
}

/// A time as the examples write it, a date or `date hh:mm`, as an instant
/// in WIB.
fn at(s: &str) -> String {
    match s.split_once(' ') {
        Some((d, hm)) => format!("{d}T{hm}:00+07:00"),
        None => format!("{s}T00:00:00+07:00"),
    }
}

#[derive(Default)]
struct Book {
    actions: Vec<(u64, Action)>,
    names: HashMap<String, Id>,
    next: u64,
}

impl Book {
    fn name(&mut self, label: &str) -> Id {
        if let Some(id) = self.names.get(label) {
            return id.clone();
        }
        let new = self.fresh();
        self.names.insert(label.to_owned(), new.clone());
        new
    }

    fn fresh(&mut self) -> Id {
        self.next += 1;
        id(self.next)
    }

    fn fact(&mut self, line: &str) -> Fact {
        let mut words: Vec<&str> = line.split_whitespace().collect();
        let fact_id = match words[0].strip_suffix(':') {
            Some(label) => {
                words.remove(0);
                self.name(label)
            }
            None => self.fresh(),
        };
        let (entity, property) = (words[0], words[1]);
        let (value, rest) = match words[2] {
            "valid" => (None, &words[3..]),
            v => (Some(v), &words[4..]),
        };
        let kind = match rest.get(1).copied() {
            None => FactKind::Statement,
            Some("replaces") => FactKind::Replacement,
            Some("ends") => FactKind::Ending,
            Some("corrects") => FactKind::Correction,
            Some("retracts") => FactKind::Retraction,
            Some("redacts") => FactKind::Redaction,
            Some(other) => panic!("no kind {other}"),
        };
        Fact {
            id: fact_id,
            entity: self.name(entity),
            property: format!("example/reading/{property}"),
            value: value.map(|v| Value::Text {
                text: v.to_owned(),
                lang: None,
            }),
            valid: Time::parse(rest[0]).unwrap(),
            kind,
            target: rest.get(2).map(|t| self.name(t)),
            version: "example/reading@v1".into(),
        }
    }

    fn action(&mut self, recorded: &str, lines: &[&str]) -> Result<u64, KernelError> {
        let facts = lines.iter().map(|l| self.fact(l)).collect();
        let action = Action {
            id: self.fresh(),
            recorded: at(recorded),
            actor: self.name("example actor"),
            on_behalf_of: None,
            approver: None,
            approval: None,
            source: "example".into(),
            name: None,
            reason: None,
            confidence: None,
            authority: None,
            task: None,
            request_key: None,
            sent: None,
            kind: None,
            proposed: None,
            attachments: vec![],
            facts,
        };
        let follows = self.actions.last().map_or(0, |(p, _)| *p);
        let position = Guard::check(self, follows, std::slice::from_ref(&action))?;
        self.actions.push((position, action));
        Ok(position)
    }

    /// The values in force, `redacted` for a redacted one.
    fn read(&self, entity_property: &str, t: &str, r: AsOf, many: bool) -> Vec<String> {
        let (entity, property) = entity_property.split_once('.').unwrap();
        let entity = &self.names[entity];
        let property = format!("example/reading/{property}");
        let entries: Vec<Entry<'_>> = self
            .actions
            .iter()
            .flat_map(|(position, a)| {
                let recorded = Time::parse(&a.recorded).unwrap().seconds(WIB).unwrap();
                a.facts.iter().enumerate().map(move |(index, fact)| Entry {
                    fact,
                    position: *position,
                    recorded,
                    index,
                })
            })
            .filter(|e| &e.fact.entity == entity && e.fact.property == property)
            .collect();
        let t = Time::parse(t).unwrap();
        let q = Question {
            t: &t,
            r,
            many,
            zone: WIB,
        };
        holds(&entries, &q)
            .iter()
            .map(|h| match (&h.entry.fact.value, h.redacted) {
                (_, true) => "redacted".to_owned(),
                (Some(Value::Text { text, .. }), false) => text.clone(),
                _ => unreachable!("every value here is text"),
            })
            .collect()
    }

    /// A property with one value, at T as known at R.
    fn one(&self, ep: &str, t: &str, r: &str) -> Vec<String> {
        self.read(ep, t, as_of(r), false)
    }

    /// A property with many values.
    fn many(&self, ep: &str, t: &str, r: &str) -> Vec<String> {
        self.read(ep, t, as_of(r), true)
    }
}

impl Held for Book {
    fn last(&self) -> Option<(u64, i64)> {
        let (p, a) = self.actions.last()?;
        Some((*p, Time::parse(&a.recorded)?.seconds(0)?))
    }

    fn fact(&self, id: &Id) -> Option<(Id, String)> {
        self.actions
            .iter()
            .flat_map(|(_, a)| &a.facts)
            .find(|f| &f.id == id)
            .map(|f| (f.entity.clone(), f.property.clone()))
    }

    fn use_of(&self, id: &Id) -> Option<Use> {
        self.actions.iter().find_map(|(_, a)| {
            if &a.id == id {
                return Some(Use::Action);
            }
            a.facts.iter().find_map(|f| {
                (&f.id == id)
                    .then_some(Use::Fact)
                    .or((&f.entity == id).then_some(Use::Entity))
            })
        })
    }

    fn request_key_used(&self, _: &Id, _: &str) -> bool {
        false
    }
}

fn as_of(s: &str) -> AsOf {
    AsOf::Instant(Time::parse(&at(s)).unwrap().seconds(WIB).unwrap())
}

const NONE: [&str; 0] = [];

/// Builds a book of actions, each `(recorded, [lines])`.
fn book(actions: &[(&str, &[&str])]) -> Book {
    let mut b = Book::default();
    for (recorded, lines) in actions {
        b.action(recorded, lines).unwrap();
    }
    b
}

// --- The standard's examples -----------------------------------------------

#[test]
fn rental_customer_mistyped() {
    // form/01 §4, equipment rental.
    let b = book(&[
        (
            "2026-10-06 10:02",
            &[
                "f1: R1 type Rental valid 2026-10-06",
                "f2: R1 customer Saam valid 2026-10-06",
            ],
        ),
        (
            "2026-10-07 08:15",
            &["f3: R1 customer Sam valid 2026-10-06 corrects f2"],
        ),
    ]);
    assert_eq!(
        b.one("R1.customer", "2026-10-06", "2026-10-06 12:00"),
        ["Saam"]
    );
    assert_eq!(
        b.one("R1.customer", "2026-10-06", "2026-10-07 12:00"),
        ["Sam"]
    );
}

#[test]
fn clinic_price_and_subscription() {
    // form/01 §4, clinic.
    let b = book(&[
        (
            "2026-01-01",
            &[
                "f10: general price 150000 valid 2026-01-01",
                "f20: maria subscription yes valid 2026-03-01",
            ],
        ),
        (
            "2026-10-01",
            &[
                "f11: general price 175000 valid 2026-11-01 replaces f10",
                "f21: maria subscription valid 2026-10-01 ends f20",
            ],
        ),
    ]);
    assert_eq!(
        b.one("general.price", "2026-10-15", "2026-12-01"),
        ["150000"]
    );
    assert_eq!(
        b.one("maria.subscription", "2026-10-15", "2026-12-01"),
        NONE
    );
    assert_eq!(
        b.one("maria.subscription", "2026-09-15", "2026-12-01"),
        ["yes"]
    );
}

#[test]
fn typo_in_new_rate_and_the_old_rate_stays() {
    // conformance 19: typo_in_new_rate, typo_does_not_touch_old_rate.
    let b = book(&[
        (
            "2026-01-01",
            &[
                "b type Item valid 2026-01-01",
                "f10: b rate 150 valid 2026-01-01",
            ],
        ),
        (
            "2026-11-01",
            &["f11: b rate 175 valid 2026-11-01 replaces f10"],
        ),
        (
            "2026-11-02",
            &["f12: b rate 180 valid 2026-11-01 corrects f11"],
        ),
    ]);
    assert_eq!(b.one("b.rate", "2026-12-15", "2026-12-20"), ["180"]);
    assert_eq!(b.one("b.rate", "2026-10-15", "2026-12-20"), ["150"]);
}

#[test]
fn rate_change_moved_earlier() {
    let b = book(&[
        ("2025-07-01", &["f20: b rate 90 valid 2025-07-01"]),
        (
            "2026-02-01",
            &["f21: b rate 100 valid 2026-02-01 replaces f20"],
        ),
        (
            "2026-02-05",
            &["f22: b rate 100 valid 2026-01-01 corrects f21"],
        ),
    ]);
    assert_eq!(b.one("b.rate", "2026-01-15", "2026-03-01"), ["100"]);
}

#[test]
fn june_change_learned_late() {
    // conformance 19: june_change_learned_late, _does_not_overwrite_november,
    // _before_it_was_known.
    let b = book(&[
        ("2026-01-01", &["f1: b rate 100 valid 2026-01-01"]),
        (
            "2026-11-01",
            &["f2: b rate 150 valid 2026-11-01 replaces f1"],
        ),
        (
            "2026-11-02",
            &["f3: b rate 120 valid 2026-06-01 replaces f1"],
        ),
    ]);
    assert_eq!(b.one("b.rate", "2026-07-15", "2026-12-20"), ["120"]);
    assert_eq!(b.one("b.rate", "2026-12-15", "2026-12-20"), ["150"]);
    assert_eq!(b.one("b.rate", "2026-07-15", "2026-11-01 12:00"), ["100"]);
}

#[test]
fn correction_of_old_rate() {
    let b = book(&[
        ("2026-10-01", &["f1: b rate 100 valid 2026-10-01"]),
        (
            "2026-10-02",
            &["f2: b rate 150 valid 2026-11-01 replaces f1"],
        ),
        (
            "2026-10-05",
            &["f3: b rate 120 valid 2026-10-01 corrects f1"],
        ),
    ]);
    assert_eq!(b.one("b.rate", "2026-11-15", "2026-11-06"), ["150"]);
    assert_eq!(b.one("b.rate", "2026-10-15", "2026-11-06"), ["120"]);
}

#[test]
fn subscription_ended() {
    let b = book(&[
        ("2026-03-01", &["f1: b subscription yes valid 2026-03-01"]),
        ("2026-10-01", &["b subscription valid 2026-10-01 ends f1"]),
    ]);
    assert_eq!(b.one("b.subscription", "2026-10-15", "2026-10-20"), NONE);
}

#[test]
fn typo_in_new_number() {
    // conformance 19, a property with many values.
    let b = book(&[
        (
            "2026-01-01",
            &[
                "f1: a phone 0811 valid 2026-01-01",
                "a phone 0855 valid 2026-01-01",
            ],
        ),
        (
            "2026-11-01",
            &["f2: a phone 0812 valid 2026-11-01 replaces f1"],
        ),
        ("2026-11-02", &["a phone 0821 valid 2026-11-01 corrects f2"]),
    ]);
    assert_eq!(
        b.many("a.phone", "2026-12-15", "2026-12-20"),
        ["0855", "0821"]
    );
    assert_eq!(
        b.many("a.phone", "2026-10-15", "2026-12-20"),
        ["0811", "0855"]
    );
}

// --- The kernel's own cases (D-45) -------------------------------------------

#[test]
fn correction_of_a_correction() {
    let b = book(&[
        ("2026-01-01", &["f1: b rate 100 valid 2026-01-01"]),
        (
            "2026-01-02",
            &["f2: b rate 120 valid 2026-01-01 corrects f1"],
        ),
        (
            "2026-01-03",
            &["f3: b rate 130 valid 2026-01-01 corrects f2"],
        ),
    ]);
    assert_eq!(b.one("b.rate", "2026-02-01", "2026-02-01"), ["130"]);
    assert_eq!(b.one("b.rate", "2026-02-01", "2026-01-02 12:00"), ["120"]);
    assert_eq!(b.many("b.rate", "2026-02-01", "2026-02-01"), ["130"]);
}

#[test]
fn retraction_of_a_correction_leaves_no_value() {
    // D-76, reading A: the correction and its target both discarded.
    let b = book(&[
        ("2026-01-01", &["f1: b rate 100 valid 2026-01-01"]),
        (
            "2026-01-02",
            &["f2: b rate 120 valid 2026-01-01 corrects f1"],
        ),
        ("2026-01-03", &["b rate valid 2026-01-01 retracts f2"]),
    ]);
    assert_eq!(b.one("b.rate", "2026-02-01", "2026-02-01"), NONE);
    assert_eq!(b.many("b.rate", "2026-02-01", "2026-02-01"), NONE);
    assert_eq!(b.one("b.rate", "2026-02-01", "2026-01-02 12:00"), ["120"]);
}

#[test]
fn replacement_of_a_fact_that_was_corrected() {
    // The replacement names the old target; it replaces its correction too.
    let b = book(&[
        ("2026-01-01", &["f1: b phone 0811 valid 2026-01-01"]),
        (
            "2026-01-02",
            &["f2: b phone 0812 valid 2026-01-01 corrects f1"],
        ),
        (
            "2026-11-01",
            &["f3: b phone 0821 valid 2026-11-01 replaces f1"],
        ),
    ]);
    for read in [Book::one, Book::many] {
        assert_eq!(read(&b, "b.phone", "2026-12-01", "2026-12-01"), ["0821"]);
        assert_eq!(read(&b, "b.phone", "2026-06-01", "2026-12-01"), ["0812"]);
    }
}

#[test]
fn two_actions_at_the_same_recorded_time() {
    // The one recorded last is the later in the order, not by the clock.
    let b = book(&[
        ("2026-01-01 09:00", &["f1: b rate 100 valid 2026-01-01"]),
        (
            "2026-01-01 09:00",
            &["b rate 120 valid 2026-03-01 replaces f1"],
        ),
        (
            "2026-01-01 09:00",
            &["b rate 110 valid 2026-03-01 replaces f1"],
        ),
    ]);
    assert_eq!(b.one("b.rate", "2026-04-01", "2026-01-01 09:00"), ["110"]);
    assert_eq!(
        b.read("b.rate", "2026-04-01", AsOf::Position(2), false),
        ["120"]
    );
    assert_eq!(
        b.read("b.rate", "2026-04-01", AsOf::Position(1), false),
        ["100"]
    );
}

#[test]
fn a_date_and_an_instant_read_each_other() {
    let b = book(&[(
        "2026-10-01",
        &[
            "b arrived yes valid 2026-10-06T09:00:00+07:00",
            "b due yes valid 2026-10-06",
        ],
    )]);
    // Valid from an instant, read at a date: the day starts at 00:00 WIB.
    assert_eq!(b.one("b.arrived", "2026-10-06", "2026-12-01"), NONE);
    assert_eq!(b.one("b.arrived", "2026-10-07", "2026-12-01"), ["yes"]);
    // Valid from a date, read at an instant in another offset.
    assert_eq!(
        b.one("b.due", "2026-10-05T16:59:59+00:00", "2026-12-01"),
        NONE
    );
    assert_eq!(
        b.one("b.due", "2026-10-05T17:00:00+00:00", "2026-12-01"),
        ["yes"]
    );
}

#[test]
fn a_redacted_value_at_every_r() {
    // D-231: also as known before the redaction.
    let b = book(&[
        ("2026-01-01", &["f1: p phone 0811 valid 2026-01-01"]),
        ("2026-06-01", &["p phone valid 2026-01-01 redacts f1"]),
    ]);
    assert_eq!(b.one("p.phone", "2026-07-01", "2026-07-01"), ["redacted"]);
    assert_eq!(b.one("p.phone", "2026-07-01", "2026-02-01"), ["redacted"]);
}

// --- The kernel's guard ------------------------------------------------------

fn rule(e: KernelError) -> &'static str {
    match e {
        KernelError::Form { rule, .. } => rule,
        KernelError::OrderGuard { .. } => "order",
    }
}

#[test]
fn the_guard_keeps_the_record_whole() {
    let mut b = book(&[(
        "2026-10-01",
        &[
            "f1: c1 phone 0811 valid 2026-10-01",
            "f9: c9 phone 0899 valid 2026-10-01",
        ],
    )]);
    let cases: [(&[&str], &str); 7] = [
        // conformance 22: ending_with_a_value, correction_without_a_value.
        (&["c1 phone x valid 2026-11-01 ends f1"], "FACT-2"),
        (&["c1 phone valid 2026-10-01 corrects f1"], "FACT-2"),
        // target_of_another_customer; another property; never recorded.
        (&["c1 phone x valid 2026-11-01 replaces f9"], "FACT-9"),
        (&["c1 email valid 2026-10-01 retracts f1"], "FACT-9"),
        (&["c1 phone valid 2026-10-01 retracts nowhere"], "FACT-9"),
        // target_in_the_same_action.
        (
            &[
                "f5: c1 phone 0812 valid 2026-10-01",
                "c1 phone 0813 valid 2026-11-01 replaces f5",
            ],
            "FACT-9",
        ),
        // Only ever added: a fact's identifier used again.
        (&["f1: c1 phone x valid 2026-10-01"], "FACT-3"),
    ];
    for (lines, expected) in cases {
        let refused = b.action("2026-11-02", lines).unwrap_err();
        assert_eq!(rule(refused), expected, "{lines:?}");
    }
    // An action refused is never held, and the order goes on.
    let ending = b.action("2026-11-02", &["c1 phone valid 2026-11-01 ends f1"]);
    assert_eq!(ending, Ok(2));
}

#[test]
fn the_order_guard() {
    let mut b = book(&[("2026-10-02", &["c1 phone 0811 valid 2026-10-01"])]);
    // Recorded earlier than the action before it.
    let earlier = b.action("2026-10-01", &["c1 email a valid 2026-10-01"]);
    assert_eq!(rule(earlier.unwrap_err()), "FACT-15");
    // Another action slipped in: the gate must check again.
    let empty = Action {
        id: b.fresh(),
        facts: vec![],
        ..b.actions[0].1.clone()
    };
    let slipped = Guard::check(&b, 0, std::slice::from_ref(&empty));
    assert_eq!(
        slipped,
        Err(KernelError::OrderGuard {
            follows: 0,
            last: 1
        })
    );
    // A group: all or nothing, its actions following one another.
    let twice = [empty.clone(), empty.clone()];
    assert_eq!(rule(Guard::check(&b, 1, &twice).unwrap_err()), "FACT-3");
    let next = Action {
        id: b.fresh(),
        ..empty.clone()
    };
    assert_eq!(Guard::check(&b, 1, &[empty, next]), Ok(2));
}

#[test]
fn an_entity_is_never_an_action_or_a_fact() {
    let mut b = book(&[("2026-10-01", &["f1: c1 phone 0811 valid 2026-10-01"])]);
    let refused = b.action("2026-10-02", &["f1 phone 0811 valid 2026-10-01"]);
    assert_eq!(rule(refused.unwrap_err()), "FACT-5");
}
