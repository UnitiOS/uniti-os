//! F-30: a break met while the kernel runs closes writing, and stays known;
//! a group not stored leaves nothing; a redaction destroys its value in
//! every file; the register knows every property a fact names.

use std::fs;
use std::path::{Path, PathBuf};

use kernel_form::{Action, Fact, FactKind, KernelError, TYPE_PROPERTY, Time, Value};
use kernel_journal::Journal;

use crate::tests::{action, born, folder, id};
use crate::{AddError, AsOf, Ask, Closed, Error, Kernel, Match, Property, Search};

/// Five actions in two segments: the first, closed, holds 1 – 4. Opening
/// looks at its first and last records only.
fn two_segments(name: &str) -> (PathBuf, PathBuf) {
    let dir = folder(name);
    let mut k = born(&dir);
    let group: Vec<Action> = (1..=4).map(action).collect();
    k.add(0, &group).unwrap();
    k.add(4, &[action(5)]).unwrap();
    drop(k);
    let journal = dir.join("journal");
    fs::remove_dir_all(&journal).unwrap();
    let mut j = Journal::open_with_limit(&journal, 0, 1).unwrap();
    j.append(&group).unwrap();
    j.append(&[action(5)]).unwrap();
    (dir, journal.join("000000000001.journal"))
}

/// Changes one record, the second, which no opening looks at.
fn change_the_second(segment: &Path) -> Vec<u8> {
    let good = fs::read(segment).unwrap();
    let lines: Vec<&[u8]> = good.split_inclusive(|b| *b == b'\n').collect();
    let second = String::from_utf8(lines[1].to_vec()).unwrap();
    let second = second.replace("\"source\":\"direct\"", "\"source\":\"import\"");
    let bad = [lines[0], second.as_bytes(), lines[2], lines[3]].concat();
    assert_ne!(bad, good);
    fs::write(segment, bad).unwrap();
    good
}

fn chain_broken(k: &Kernel) -> bool {
    matches!(k.state().writing_closed, Some(Closed::Chain(_)))
}

#[test]
fn a_break_met_while_running_closes_writing_until_the_whole_chain_holds() {
    let (dir, segment) = two_segments("met");
    let good = change_the_second(&segment);
    let mut k = Kernel::open(&dir).unwrap();
    assert!(k.closed().is_none(), "opening does not look there");
    // What comes before the break is given; the next reading is refused.
    assert_eq!(k.changes(1, 10).unwrap().len(), 2);
    assert!(chain_broken(&k));
    assert!(matches!(
        k.add(5, &[action(6)]),
        Err(AddError::WritingClosed(Closed::Chain(_)))
    ));
    let more = [Property::new("alex/rental/more", false, false)];
    assert!(matches!(k.register(&more), Err(Error::WritingClosed(_))));
    assert!(matches!(
        k.store_file(&b"scan"[..], &id(1), 0),
        Err(Error::WritingClosed(_))
    ));
    // Reading goes on.
    let t = Time::parse("2026-12-01").unwrap();
    assert!(
        !k.entity(&id(3005), &t, AsOf::Position(5))
            .unwrap()
            .is_empty()
    );
    drop(k);
    // Opened again it is still closed: the whole chain is checked now.
    let k = Kernel::open(&dir).unwrap();
    assert!(chain_broken(&k));
    drop(k);
    fs::write(&segment, good).unwrap();
    for _ in 0..2 {
        let k = Kernel::open(&dir).unwrap();
        assert!(k.closed().is_none());
    }
    let mut k = Kernel::open(&dir).unwrap();
    assert_eq!(k.add(5, &[action(6)]), Ok(6));
}

#[test]
fn the_whole_reading_closes_writing_too() {
    let (dir, segment) = two_segments("scan");
    change_the_second(&segment);
    let k = Kernel::open(&dir).unwrap();
    assert!(matches!(k.scan(|_, _| {}), Err(Error::Broken(_))));
    assert!(chain_broken(&k));
}

/// The journal's first segment cannot be made: nothing is stored, writing
/// stays open, and the same action is taken once the disk answers.
#[test]
fn a_group_not_stored_is_sent_again() {
    let dir = folder("not-stored");
    let mut k = born(&dir);
    let in_the_way = dir.join("journal/000000000001.journal");
    fs::create_dir(&in_the_way).unwrap();
    assert!(matches!(k.add(0, &[action(1)]), Err(AddError::Disk(_))));
    assert!(k.closed().is_none() && k.last() == 0);
    fs::remove_dir(&in_the_way).unwrap();
    assert_eq!(k.add(0, &[action(1)]), Ok(1));
    drop(k);
    let k = Kernel::open(&dir).unwrap();
    assert_eq!(k.changes(1, 9).unwrap(), [(1, action(1))]);
}

const NAME: &str = "alex/rental/customer_name";

fn named(text: &str) -> Action {
    let mut a = action(1);
    a.facts[0].value = Some(Value::Text {
        text: text.into(),
        lang: None,
    });
    a
}

/// Action 2 redacts the name action 1 stated.
fn redaction() -> Action {
    let target = action(1).facts[0].clone();
    Action {
        facts: vec![Fact {
            id: id(9000),
            value: None,
            kind: FactKind::Redaction,
            target: Some(target.id.clone()),
            ..target
        }],
        ..action(2)
    }
}

fn anywhere(dir: &Path, text: &[u8]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(anywhere(&path, text));
        } else if fs::read(&path)
            .unwrap()
            .windows(text.len())
            .any(|w| w.eq_ignore_ascii_case(text))
        {
            found.push(path);
        }
    }
    found
}

fn given_as_redacted(k: &Kernel) {
    let all = k.changes(1, 9).unwrap();
    assert!(all[0].1.facts[0].value.is_none() && all[0].1.facts[1].value.is_some());
    let mut read = Vec::new();
    k.scan(|_, a| read.push(a)).unwrap();
    assert_eq!(read[0], all[0].1);
    let ask = Ask {
        entity: id(3001),
        property: NAME.into(),
        t: Time::parse("2026-12-01").unwrap(),
        // Also as known before the redaction (D-231).
        r: AsOf::Position(1),
    };
    let held = k.holds(&[ask]).unwrap();
    assert!(held[0][0].redacted && held[0][0].fact.value.is_none());
}

#[test]
fn a_value_redacted_is_in_no_file_and_given_by_no_door() {
    let dir = folder("destroyed");
    let mut k = born(&dir);
    k.register(&[Property::new(NAME, false, true)]).unwrap();
    k.add(0, &[named("Siti Rahmawati")]).unwrap();
    assert!(!anywhere(&dir, b"Rahmawati").is_empty());
    k.add(1, &[redaction()]).unwrap();
    // While the kernel is open: the files' own logs are emptied too.
    assert_eq!(anywhere(&dir, b"Rahmawati"), Vec::<PathBuf>::new());
    given_as_redacted(&k);
    drop(k);
    let mut k = Kernel::open(&dir).unwrap();
    given_as_redacted(&k);
    assert_eq!(k.add(2, &[action(3)]), Ok(3));
}

/// A program stopped after the redaction's record and before the value was
/// destroyed: opening again destroys it.
#[test]
fn a_redaction_stopped_half_way_is_finished_on_opening() {
    let dir = folder("half");
    let mut k = born(&dir);
    k.add(0, &[named("Siti Rahmawati")]).unwrap();
    drop(k);
    let mut j = Journal::open(&dir.join("journal"), 1).unwrap();
    j.append(&[Action {
        name: None,
        reason: None,
        ..redaction()
    }])
    .unwrap();
    drop(j);
    assert!(!anywhere(&dir, b"Rahmawati").is_empty());
    let k = Kernel::open(&dir).unwrap();
    assert_eq!(anywhere(&dir, b"Rahmawati"), Vec::<PathBuf>::new());
    given_as_redacted(&k);
}

#[test]
fn a_property_not_in_the_register_is_refused() {
    let dir = folder("unregistered");
    let mut k = born(&dir);
    let mut a = action(1);
    a.facts[1].property = "alex/rental/unknown".into();
    assert!(matches!(
        k.add(0, &[a]),
        Err(AddError::Refused(KernelError::Form { fact: Some(_), .. }))
    ));
    assert_eq!(k.add(0, &[action(1)]), Ok(1));
}

/// The type belongs to no module: the kernel knows it from birth, as a
/// property of many values, and finds an entity under each of its types.
#[test]
fn the_type_is_known_from_birth_and_may_be_two() {
    let dir = folder("types");
    let mut k = born(&dir);
    k.register(&[Property::new(NAME, false, true)]).unwrap();
    let mut a = named("Budi");
    // The second from a later day: it does not take the first one's place.
    for (n, concept, from) in [
        (1, "alex/rental/Customer", "2026-10-06"),
        (2, "alex/rental/Owner", "2026-11-06"),
    ] {
        a.facts.push(Fact {
            id: id(9100 + n),
            property: TYPE_PROPERTY.into(),
            value: Some(Value::Choice(concept.into())),
            valid: Time::parse(from).unwrap(),
            ..a.facts[0].clone()
        });
    }
    k.add(0, &[a]).unwrap();
    for concept in ["alex/rental/Customer", "alex/rental/Owner"] {
        let found = k.search(&Search {
            text: "budi".into(),
            matching: Match::Exact,
            properties: vec![NAME.into()],
            concepts: Some(vec![concept.into()]),
            t: Time::parse("2026-12-01").unwrap(),
            limit: 10,
        });
        assert_eq!(found.unwrap().len(), 1, "{concept}");
    }
}

/// One identifier never stands for two things (F-1, 2): not for an action
/// and one who acts.
#[test]
fn an_action_is_not_one_who_acts() {
    let dir = folder("named");
    let mut k = born(&dir);
    let same = |a: Action, r| matches!(r, Err(AddError::Refused(KernelError::Form { action, .. })) if action == a.id);
    let itself = Action {
        actor: id(1001),
        ..action(1)
    };
    assert!(same(itself.clone(), k.add(0, &[itself])));
    k.add(0, &[action(1)]).unwrap();
    drop(k);
    let mut k = Kernel::open(&dir).unwrap();
    // Known only as the one who acted in action 1.
    let the_actor = Action {
        id: id(1),
        actor: id(2),
        ..action(2)
    };
    assert!(same(the_actor.clone(), k.add(1, &[the_actor])));
    let by_an_action = Action {
        approver: Some(id(1001)),
        ..action(2)
    };
    assert!(same(by_an_action.clone(), k.add(1, &[by_an_action])));
    assert_eq!(k.add(1, &[action(2)]), Ok(2));
}
