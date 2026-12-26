//! F-58: an action rejected is kept whole, with every reason, apart from the
//! facts; found again by its actor and request key; and its chain is guarded
//! as the organisation's own is. F-38: the fingerprint of what was sent goes
//! with a value destroyed.

use std::fs;
use std::path::Path;

use kernel_form::{
    Action, Fact, FactKind, Ground, Id, KernelError, Proposed, Rejected, Time, Value, Why,
};
use kernel_journal::Journal;
use kernel_values::Values;
use shared::json::Json;

use crate::tests::{action, born, folder, id};
use crate::{AddError, Closed, Error, Kernel};

/// Action `n`, tried and refused for each kind of reason.
fn rejected(n: u64) -> Rejected {
    let why = |by| Why {
        by,
        stage: 5,
        entity: None,
        at: None,
        not_computable: None,
    };
    let constraint = Ground::Constraint {
        address: "alex/rental/returned_after".into(),
        module: "alex/rental@1.0.0".into(),
    };
    Rejected {
        tried: Action {
            request_key: Some(format!("k{n}")),
            sent: Some("sha256:5e17".into()),
            ..action(n)
        },
        checked_at: 41,
        stopped: Some(3),
        reasons: vec![
            Why {
                entity: Some(id(3001)),
                at: Time::parse("2026-10-06"),
                not_computable: Some("missing value".into()),
                ..why(constraint)
            },
            why(Ground::Rule("FACT-14".into())),
            why(Ground::Code("no_right_repair".into())),
        ],
        told: Some(Json::List(vec![Json::Text("Budi is late".into())])),
    }
}

fn found(k: &Kernel, n: u64) -> Option<Rejected> {
    let found = k.rejected_by_key(&id(1), &format!("k{n}")).unwrap();
    found.map(|(_, of)| of)
}

#[test]
fn an_action_rejected_is_read_back_whole_and_is_no_fact() {
    let dir = folder("rejected");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    let mut odd = rejected(2);
    // Whatever was tried is kept, right or not: a value of no form, one where
    // its kind has none, and none where its kind has one.
    odd.tried.facts[0].value = Some(Value::Date("tomorrow".into()));
    odd.tried.facts[1].kind = FactKind::Ending;
    odd.tried.facts.push(Fact {
        id: id(9001),
        value: None,
        property: String::new(),
        version: String::new(),
        ..action(2).facts[0].clone()
    });
    odd.stopped = None;
    odd.told = None;
    // What it proposed is kept too (F-61), a kind that is not installed left
    // empty.
    odd.tried.proposed = Some(Box::new(Proposed {
        kind: String::new(),
        name: None,
        reason: Some("Budi asked".into()),
        attachments: Vec::new(),
        facts: vec![Fact {
            id: id(9002),
            value: Some(Value::Date("someday".into())),
            ..action(2).facts[0].clone()
        }],
    }));
    assert_eq!(k.reject(&odd), Ok(1));
    assert_eq!(k.reject(&rejected(3)), Ok(2));
    for _ in 0..2 {
        assert_eq!(found(&k, 2), Some(odd.clone()));
        assert_eq!(found(&k, 3), Some(rejected(3)));
        assert_eq!(found(&k, 4), None);
        assert_eq!(k.rejected_by_key(&id(2), "k3").unwrap(), None);
        // Not in the organisation's order, and none of its identifiers used.
        assert_eq!((k.last(), k.changes(1, 9).unwrap().len()), (1, 1));
        assert_eq!(k.used(&odd.tried.id).unwrap(), None);
        assert_eq!(k.by_request_key(&id(1), "k2").unwrap(), None);
        drop(k);
        k = Kernel::open(&dir).unwrap();
        assert!(k.closed().is_none());
    }
    // No value and no word of it is in the journal of the rejections.
    let text = fs::read_to_string(dir.join("rejections/000000000001.journal")).unwrap();
    for personal in ["Budi", "tomorrow", "Rental 2", "5e17", "2026-10-07"] {
        assert!(!text.contains(personal), "{personal}");
    }
}

#[test]
fn a_request_key_has_one_result() {
    let dir = folder("one-result");
    let mut k = born(&dir);
    let mut first = action(1);
    first.request_key = Some("k1".into());
    k.add(0, &[first]).unwrap();
    k.reject(&rejected(2)).unwrap();
    for used in [1, 2] {
        let mut again = rejected(used);
        again.tried.id = id(7000 + used);
        let refused = k.reject(&again);
        assert!(
            matches!(
                refused,
                Err(AddError::Refused(KernelError::Form { rule: "form", .. }))
            ),
            "{refused:?}"
        );
    }
    // Nor is one rejected recorded later.
    let mut late = action(5);
    late.request_key = Some("k2".into());
    assert!(matches!(k.add(1, &[late]), Err(AddError::Refused(_))));
    // Another's key of the same name is another key; and none needs one.
    let mut other = rejected(2);
    let mut fresh = |n: u64| {
        other.tried.id = id(7100 + n);
        for (i, f) in (0..).zip(&mut other.tried.facts) {
            f.id = id(7200 + 10 * n + i);
        }
        other.clone()
    };
    let another = Rejected {
        tried: Action {
            actor: id(2),
            ..fresh(1).tried
        },
        ..fresh(1)
    };
    assert_eq!(k.reject(&another), Ok(2));
    for n in 2..4 {
        let mut none = fresh(n);
        none.tried.request_key = None;
        assert_eq!(k.reject(&none), Ok(n + 1));
    }
}

#[test]
fn a_record_that_would_hold_free_words_is_refused() {
    let dir = folder("free-words");
    let mut k = born(&dir);
    let base = rejected(1);
    let refused = |change: &dyn Fn(&mut Rejected)| {
        let mut of = base.clone();
        change(&mut of);
        of.check().is_err()
    };
    assert!(refused(&|r| r.tried.kind = Some("the lent bike".into())));
    assert!(refused(&|r| r.tried.source = "for Budi".into()));
    assert!(refused(&|r| r.tried.facts[0].property = "his name".into()));
    assert!(refused(
        &|r| r.reasons[1].by = Ground::Rule("he may not".into())
    ));
    assert!(refused(&|r| r.reasons.clear()));
    let mut none = base.clone();
    none.reasons.clear();
    assert!(matches!(k.reject(&none), Err(AddError::Refused(_))));
    assert_eq!(k.reject(&base), Ok(1));
}

fn closed_by_the_rejections(k: &Kernel) -> bool {
    matches!(k.closed(), Some(Closed::Chain(b)) if b.segment.starts_with("rejections/"))
}

#[test]
fn a_break_in_the_rejections_closes_writing_and_no_reading() {
    let dir = folder("rejections-broken");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    k.reject(&rejected(2)).unwrap();
    k.reject(&rejected(3)).unwrap();
    drop(k);
    let path = dir.join("rejections/000000000001.journal");
    let text = fs::read_to_string(&path).unwrap();
    let lost: String = text.split_inclusive('\n').take(1).collect();
    for wrong in [text.replacen("41", "40", 1), lost] {
        fs::write(&path, wrong).unwrap();
        let mut k = Kernel::open(&dir).unwrap();
        assert!(closed_by_the_rejections(&k), "{:?}", k.closed());
        assert!(matches!(
            k.add(1, &[action(4)]),
            Err(AddError::WritingClosed(_))
        ));
        assert!(matches!(
            k.reject(&rejected(4)),
            Err(AddError::WritingClosed(_))
        ));
        assert_eq!(k.changes(1, 9).unwrap().len(), 1);
    }
    // Put back, everything is open again, and nothing was forgotten.
    fs::write(&path, text).unwrap();
    let mut k = Kernel::open(&dir).unwrap();
    assert!(k.closed().is_none(), "{:?}", k.closed());
    assert_eq!(found(&k, 3), Some(rejected(3)));
    assert_eq!(k.reject(&rejected(4)), Ok(3));
}

#[test]
fn one_never_confirmed_leaves_nothing_and_its_key_is_free() {
    let dir = folder("rejection-crash");
    let mut k = born(&dir);
    k.reject(&rejected(1)).unwrap();
    drop(k);
    // As a crash leaves it, between the values and the record.
    let mut v = Values::open(&dir.join("rejected.sqlite")).unwrap();
    let key = format!("key/{}/k2", id(1));
    v.put(1, &[crate::entry(2, key.clone(), &Json::YesNo(true))])
        .unwrap();
    drop(v);
    let mut k = Kernel::open(&dir).unwrap();
    assert_eq!(found(&k, 2), None);
    assert_eq!(k.reject(&rejected(2)), Ok(2));
}

/// The keys are in the records too: none is free again, and what is lost is
/// told as damaged.
#[test]
fn a_value_store_lost_or_older_frees_no_key() {
    let dir = folder("rejected-lost");
    let mut k = born(&dir);
    k.reject(&rejected(1)).unwrap();
    k.reject(&rejected(2)).unwrap();
    drop(k);
    let store = dir.join("rejected.sqlite");
    let older = fs::read(&store).unwrap();
    let mut k = Kernel::open(&dir).unwrap();
    for n in 3..6 {
        k.reject(&rejected(n)).unwrap();
    }
    drop(k);
    for (put_back, whole) in [(Some(older), 2), (None, 0)] {
        for of in [
            "rejected.sqlite",
            "rejected.sqlite-wal",
            "rejected.sqlite-shm",
        ] {
            let _ = fs::remove_file(dir.join(of));
        }
        if let Some(bytes) = put_back {
            fs::write(&store, bytes).unwrap();
        }
        for _ in 0..2 {
            let mut k = Kernel::open(&dir).unwrap();
            assert!(k.closed().is_none());
            for n in 1..6 {
                let read = k.rejected_by_key(&id(1), &format!("k{n}"));
                match n <= whole {
                    true => assert_eq!(read.unwrap().unwrap().1, rejected(n)),
                    false => assert!(matches!(read, Err(Error::ValueMissing { .. })), "{read:?}"),
                }
                let mut again = rejected(n);
                again.tried.id = id(7300 + n);
                assert!(matches!(k.reject(&again), Err(AddError::Refused(_))));
            }
        }
    }
    let mut k = Kernel::open(&dir).unwrap();
    assert_eq!(k.reject(&rejected(6)), Ok(6));
}

/// A break where opening does not look, met while the keys are taken: it
/// closes writing, is noted, and stops no reading.
#[test]
fn a_break_met_while_the_keys_are_taken_closes_writing_alone() {
    let dir = folder("rejected-lost-broken");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    drop(k);
    let at = dir.join("rejections");
    // Some records to a segment: opening looks at the ends of a closed one.
    let mut j = Journal::<Rejected>::open_with_limit(&at, 0, 4_000).unwrap();
    for n in 2..10 {
        j.append(&[rejected(n)]).unwrap();
    }
    drop(j);
    let first = at.join("000000000001.journal");
    let text = fs::read_to_string(&first).unwrap();
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    assert!(lines.len() > 2 && at.join(format!("{:012}.journal", lines.len() + 1)).exists());
    let middle = lines[1].replacen("\"41\"", "\"40\"", 1);
    assert_ne!(middle, lines[1]);
    let changed = [&[lines[0], &middle], &lines[2..]].concat().concat();
    fs::write(&first, changed).unwrap();
    for _ in 0..2 {
        let k = Kernel::open(&dir).unwrap();
        assert!(closed_by_the_rejections(&k), "{:?}", k.closed());
        assert_eq!(k.changes(1, 9).unwrap().len(), 1);
        drop(k);
        assert!(dir.join("chain-broken").exists());
    }
    fs::write(&first, text).unwrap();
    let mut k = Kernel::open(&dir).unwrap();
    assert!(k.closed().is_none(), "{:?}", k.closed());
    let mut again = rejected(3);
    again.tried.id = id(7400);
    assert!(matches!(k.reject(&again), Err(AddError::Refused(_))));
}

#[test]
fn of_two_records_of_one_key_the_first_is_its_result() {
    let dir = folder("rejected-twice");
    drop(born(&dir));
    let mut second = rejected(1);
    second.tried.id = id(7500);
    let mut j = Journal::<Rejected>::open(&dir.join("rejections"), 0).unwrap();
    for of in [rejected(1), second] {
        j.append(&[of]).unwrap();
    }
    drop(j);
    assert!(Kernel::open(&dir).unwrap().closed().is_none());
    let v = Values::open(&dir.join("rejected.sqlite")).unwrap();
    let key = format!("key/{}/k1", id(1));
    assert_eq!(v.position_of(&key).unwrap(), Some(1));
}

#[test]
fn a_kernel_born_before_rejections_were_kept_opens_and_keeps_them() {
    let dir = folder("older-kernel");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    drop(k);
    fs::remove_dir_all(dir.join("rejections")).unwrap();
    for file in [
        "rejected.sqlite",
        "rejected.sqlite-wal",
        "rejected.sqlite-shm",
    ] {
        let _ = fs::remove_file(dir.join(file));
    }
    let mut k = Kernel::open(&dir).unwrap();
    assert!(k.closed().is_none());
    assert_eq!(k.reject(&rejected(2)), Ok(1));
    assert_eq!(k.add(1, &[action(3)]), Ok(2));
}

fn redaction(n: u64, target: &Fact) -> Action {
    let mut of = action(n);
    of.facts = vec![Fact {
        id: id(9000 + n),
        value: None,
        kind: FactKind::Redaction,
        target: Some(target.id.clone()),
        ..target.clone()
    }];
    of
}

fn kept(dir: &Path, key: &Id) -> String {
    let v = Values::open(&dir.join("values.sqlite")).unwrap();
    format!("{:?}", v.get(&format!("{key}/sent")).unwrap())
}

/// Short content could be guessed from its fingerprint (F-38).
#[test]
fn with_a_value_goes_the_fingerprint_of_what_was_sent() {
    let dir = folder("sent");
    let mut k = born(&dir);
    let sent = |n: u64| Action {
        sent: Some(format!("sha256:{n}")),
        ..action(n)
    };
    k.add(0, &[sent(1), sent(2)]).unwrap();
    assert_eq!(k.sent(&id(1001)).unwrap(), Some("sha256:1".into()));
    k.add(2, &[redaction(3, &action(1).facts[0])]).unwrap();
    for _ in 0..2 {
        assert_eq!(k.sent(&id(1001)).unwrap(), None);
        assert_eq!(k.sent(&id(1002)).unwrap(), Some("sha256:2".into()));
        // The action itself is read as before, without it.
        let first = k.changes(1, 1).unwrap().remove(0).1;
        assert_eq!((first.sent, first.name), (None, action(1).name));
        drop(k);
        k = Kernel::open(&dir).unwrap();
    }
    drop(k);
    assert_eq!(kept(&dir, &id(1001)), "Some(Redacted)");
}

/// F-59: as with the facts, opened again by the program itself.
#[test]
fn a_rejection_found_changed_is_not_given_after_opening_again() {
    let dir = folder("rejected-met");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    for n in 2..4 {
        k.reject(&rejected(n)).unwrap();
    }
    let segment = dir.join("rejections/000000000001.journal");
    let text = fs::read_to_string(&segment).unwrap();
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_owned).collect();
    let changed = lines[1].replacen("\"direct\"", "\"import\"", 1);
    assert_ne!(changed, lines[1]);
    lines[1] = changed;
    fs::write(&segment, lines.concat()).unwrap();
    let last = rejected(3).tried;
    let key = last.request_key.as_deref().unwrap();
    let refused = |k: &Kernel| k.rejected_by_key(&last.actor, key).is_err();
    assert!(refused(&k) && closed_by_the_rejections(&k));
    drop(k);
    for _ in 0..2 {
        let k = Kernel::open_again(&dir).unwrap();
        assert!(refused(&k) && closed_by_the_rejections(&k));
        assert_eq!(k.changes(1, 9).unwrap().len(), 1, "the facts are read");
    }
}
