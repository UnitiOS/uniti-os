//! F-30: a break met while the kernel runs closes writing, and stays known;
//! a group not stored leaves nothing; a redaction destroys its value in
//! every file; the register knows every property a fact names.

use std::fs;
use std::path::{Path, PathBuf};

use kernel_form::{Action, Fact, FactKind, KernelError, TYPE_PROPERTY, Time, Value};
use kernel_journal::Journal;

use crate::tests::{action, born, folder, id};
use crate::{AddError, AsOf, Ask, Closed, DoneFor, Error, Kernel, Match, Property, Scan, Search};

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
    change(segment, 1)
}

fn change(segment: &Path, line: usize) -> Vec<u8> {
    write_into(
        segment,
        line,
        "\"source\":\"direct\"",
        "\"source\":\"import\"",
    )
}

/// Writes `new` for `old` in one line of a segment; gives what it was.
fn write_into(segment: &Path, line: usize, old: &str, new: &str) -> Vec<u8> {
    let good = fs::read_to_string(segment).unwrap();
    let mut lines: Vec<String> = good.split_inclusive('\n').map(str::to_owned).collect();
    lines[line] = lines[line].replace(old, new);
    assert_ne!(lines.concat(), good);
    fs::write(segment, lines.concat()).unwrap();
    good.into_bytes()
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
    // What comes before the break is given, the changed record never.
    assert_eq!(k.changes(1, 10).unwrap(), [(1, action(1))]);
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
        !k.entity(&id(3005), &t, AsOf::Position(5), None)
            .unwrap()
            .is_empty()
    );
    drop(k);
    // Opened again it is still closed: the whole chain is checked now.
    assert!(dir.join("chain-broken").is_file());
    let k = Kernel::open(&dir).unwrap();
    assert!(chain_broken(&k));
    drop(k);
    fs::write(&segment, good).unwrap();
    for _ in 0..2 {
        let k = Kernel::open(&dir).unwrap();
        assert!(k.closed().is_none());
    }
    assert!(!dir.join("chain-broken").exists());
    let mut k = Kernel::open(&dir).unwrap();
    assert_eq!(k.add(5, &[action(6)]), Ok(6));
}

/// Asked for one record, the one changed: refused, not given as sound.
#[test]
fn a_changed_record_asked_alone_is_refused() {
    let (dir, segment) = two_segments("alone");
    change_the_second(&segment);
    let k = Kernel::open(&dir).unwrap();
    assert!(matches!(k.changes(2, 1), Err(Error::Broken(_))));
    assert!(chain_broken(&k));
}

/// The last record is linked to by none, but the kernel knows what it wrote.
#[test]
fn the_last_record_changed_while_running_is_refused() {
    let (dir, _) = two_segments("last");
    let k = Kernel::open(&dir).unwrap();
    change(&dir.join("journal/000000000005.journal"), 0);
    assert!(matches!(k.changes(5, 1), Err(Error::Broken(_))));
    assert!(chain_broken(&k));
}

#[test]
fn a_segment_gone_closes_writing() {
    let (dir, segment) = two_segments("gone");
    let k = Kernel::open(&dir).unwrap();
    fs::remove_file(&segment).unwrap();
    assert!(matches!(k.changes(1, 10), Err(Error::Broken(_))));
    assert!(chain_broken(&k));
    drop(k);
    assert!(chain_broken(&Kernel::open(&dir).unwrap()));
}

/// The open segment gone, and no one read: the next group is not written
/// into a file without a name.
#[test]
fn the_open_segment_gone_takes_no_group() {
    for how in ["gone", "cut", "another"] {
        let dir = folder("open-gone");
        let mut k = born(&dir);
        k.add(0, &[action(1)]).unwrap();
        let open = dir.join("journal/000000000001.journal");
        match how {
            "gone" => fs::remove_file(&open).unwrap(),
            "cut" => fs::write(&open, "").unwrap(),
            // A copy in its place: what is written would be in the other.
            _ => {
                let away = dir.join("away");
                fs::rename(&open, &away).unwrap();
                fs::copy(&away, &open).unwrap();
            }
        }
        assert!(matches!(
            k.add(1, &[action(2)]),
            Err(AddError::WritingClosed(Closed::Chain(_)))
        ));
        if how == "another" {
            assert_eq!(k.changes(1, 9).unwrap().len(), 1, "still proved");
        }
        drop(k);
        // The whole chain is checked; a true copy passes.
        let k = Kernel::open(&dir).unwrap();
        assert_eq!(chain_broken(&k), how != "another");
        assert_eq!(k.last(), 1, "the indexes hold it");
    }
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

/// The same, recorded after a few other actions.
fn later_redaction() -> Action {
    Action {
        id: id(9001),
        recorded: "2026-12-13T09:01:00+07:00".into(),
        name: None,
        reason: None,
        ..redaction()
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
    held_as_redacted(k);
}

/// The same of door 2.
fn held_as_redacted(k: &Kernel) {
    let ask = Ask {
        entity: id(3001),
        property: NAME.into(),
        t: Time::parse("2026-12-01").unwrap(),
        // Also as known before the redaction (D-231).
        r: AsOf::Position(1),
    };
    let held = k.holds(&[ask], None).unwrap();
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

/// The value store refuses to destroy, the journal holding the redaction:
/// no door gives the value, and the next group destroys it.
#[test]
fn a_value_redacted_and_not_destroyed_is_withheld() {
    let dir = folder("withheld");
    let mut k = born(&dir);
    k.add(0, &[named("Siti Rahmawati")]).unwrap();
    let other = rusqlite::Connection::open(dir.join("values.sqlite")).unwrap();
    other
        .execute_batch(
            "CREATE TRIGGER refuses BEFORE UPDATE ON held_key
             BEGIN SELECT RAISE(ABORT, 'refused'); END;",
        )
        .unwrap();
    assert_eq!(k.add(1, &[redaction()]), Ok(2));
    assert!(!anywhere(&dir, b"Rahmawati").is_empty());
    let all = k.changes(1, 9).unwrap();
    assert!(all.len() == 2 && all[0].1.facts[0].value.is_none());
    k.scan(|p, a| assert!(p != 1 || a.facts[0].value.is_none()))
        .unwrap();
    let t = Time::parse("2026-12-01").unwrap();
    let entity = k.entity(&id(3001), &t, AsOf::Position(2), None);
    assert!(matches!(entity, Err(Error::Behind)));
    other.execute_batch("DROP TRIGGER refuses").unwrap();
    drop(other);
    assert_eq!(k.add(2, &[action(3)]), Ok(3));
    given_as_redacted(&k);
    assert_eq!(anywhere(&dir, b"Rahmawati"), Vec::<PathBuf>::new());
}

fn lose_the_indexes(dir: &Path) {
    for file in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
        let _ = fs::remove_file(dir.join(file));
    }
}

/// The indexes lost with the chain broken, as after a restore: reading goes
/// on as far as they can be built again (D-238), and what a redaction past
/// the break names is withheld.
#[test]
fn past_a_break_reading_goes_as_far_as_it_can() {
    let dir = folder("as-far");
    let mut k = born(&dir);
    k.add(0, &[named("Siti Rahmawati")]).unwrap();
    k.add(1, &[action(2), action(3), action(4)]).unwrap();
    drop(k);
    // A redaction in the journal that the value store never took.
    let mut j = Journal::open(&dir.join("journal"), 4).unwrap();
    j.append(&[later_redaction()]).unwrap();
    drop(j);
    change(&dir.join("journal/000000000001.journal"), 2);
    lose_the_indexes(&dir);
    for _ in 0..2 {
        let k = Kernel::open(&dir).unwrap();
        assert!(chain_broken(&k));
        // Records 2 to 4 are one group, and 3 is changed: the first is the
        // last group whole before the break.
        assert_eq!((k.last(), k.state().last), (1, 1));
        let first = k.changes(1, 9).unwrap();
        assert_eq!(first.len(), 1);
        assert!(first[0].1.facts[0].value.is_none(), "withheld");
        held_as_redacted(&k);
        // "Never used" would not be known.
        assert!(matches!(
            k.by_request_key(&id(1), "r"),
            Err(Error::WritingClosed(_))
        ));
    }
    // Withheld, not destroyed.
    assert!(!anywhere(&dir, b"Rahmawati").is_empty());
}

/// The redaction's own record cannot be read, its value destroyed before:
/// the fact is given as redacted, not as damaged.
#[test]
fn a_value_destroyed_stays_redacted_past_a_break() {
    let dir = folder("destroyed-past");
    let mut k = born(&dir);
    k.add(0, &[named("Siti Rahmawati")]).unwrap();
    k.add(1, &[action(2)]).unwrap();
    k.add(2, &[later_redaction()]).unwrap();
    drop(k);
    let segment = dir.join("journal/000000000001.journal");
    write_into(&segment, 2, "{", "[");
    lose_the_indexes(&dir);
    let k = Kernel::open(&dir).unwrap();
    assert!(chain_broken(&k));
    assert_eq!(k.last(), 1);
    assert!(k.changes(1, 9).unwrap()[0].1.facts[0].value.is_none());
    held_as_redacted(&k);
}

/// The indexes cannot take the redaction, and then the chain is found
/// broken: reading goes on without them, the value given as redacted.
#[test]
fn a_redaction_the_indexes_lack_is_kept_to_past_a_break() {
    let dir = folder("lacking");
    let mut k = born(&dir);
    k.add(0, &[named("Siti Rahmawati")]).unwrap();
    let other = rusqlite::Connection::open(dir.join("index.sqlite")).unwrap();
    let refuses = "CREATE TRIGGER refuses BEFORE INSERT ON indexed_fact
                   BEGIN SELECT RAISE(ABORT, 'refused'); END;";
    other.execute_batch(refuses).unwrap();
    assert_eq!(k.add(1, &[redaction()]), Ok(2));
    k.writing.broken(&kernel_journal::Broken {
        segment: "000000000001.journal".into(),
        line: 1,
        why: "a test".into(),
    });
    assert_eq!(k.last(), 1);
    given_as_redacted(&k);
}

/// The same, the break inside a closed segment, where opening does not look:
/// building the indexes again meets it.
#[test]
fn past_a_break_in_a_closed_segment_reading_goes_on() {
    let (dir, segment) = two_segments("as-far-closed");
    // The first segment again, in two groups: 1, then 2 – 4.
    let journal = dir.join("journal");
    let mut limit = 1;
    for _ in 0..2 {
        fs::remove_dir_all(&journal).unwrap();
        let mut j = Journal::open_with_limit(&journal, 0, limit).unwrap();
        j.append(&[action(1)]).unwrap();
        limit = fs::metadata(&segment).unwrap().len() + 1;
        j.append(&[action(2), action(3), action(4)]).unwrap();
        j.append(&[action(5)]).unwrap();
    }
    assert!(journal.join("000000000005.journal").exists());
    change_the_second(&segment);
    lose_the_indexes(&dir);
    let k = Kernel::open(&dir).unwrap();
    assert!(chain_broken(&k));
    assert_eq!((k.last(), k.state().last), (1, 1));
    let t = Time::parse("2026-12-01").unwrap();
    let first = k.entity(&id(3001), &t, AsOf::Position(1), None).unwrap();
    assert!(!first.is_empty());
    assert_eq!(k.changes(1, 9).unwrap(), [(1, action(1))]);
}

/// The name of action 1 corrected, by an action at the place of the fourth.
fn corrected() -> Action {
    let mut a = later_redaction();
    a.facts[0].kind = FactKind::Correction;
    a.facts[0].value = Some(Value::Text {
        text: "Siti Aminah".into(),
        lang: None,
    });
    a
}

fn the_name(k: &Kernel, r: AsOf) -> Result<Vec<Option<Value>>, Error> {
    let ask = Ask {
        entity: id(3001),
        property: NAME.into(),
        t: Time::parse("2026-12-01").unwrap(),
        r,
    };
    let held = k.holds(&[ask], None)?.remove(0);
    Ok(held.into_iter().map(|h| h.fact.value).collect())
}

fn sought(k: &Kernel, text: &str) -> usize {
    let search = Search {
        text: text.into(),
        matching: Match::Part,
        properties: vec![NAME.into()],
        concepts: None,
        t: Time::parse("2026-12-01").unwrap(),
        limit: 9,
    };
    k.search(&search).unwrap().len()
}

/// A name corrected past a break. The indexes kept, reading goes on to the
/// last action; lost, what held before is never given as known later, and
/// search follows the register's marks.
#[test]
fn past_a_break_nothing_old_is_given_as_known_later() {
    let dir = folder("told");
    let mut k = born(&dir);
    k.register(&[Property::new(NAME, false, true)]).unwrap();
    let new = corrected().facts[0].value.clone();
    for (i, a) in [named("Siti Rahmawati"), action(2), action(3), corrected()]
        .iter()
        .enumerate()
    {
        k.add(i as u64, std::slice::from_ref(a)).unwrap();
    }
    drop(k);
    write_into(&dir.join("journal/000000000001.journal"), 2, "{", "[");
    let k = Kernel::open(&dir).unwrap();
    assert!(chain_broken(&k));
    assert_eq!(k.last(), 4);
    for r in [
        AsOf::Position(4),
        AsOf::Position(9),
        AsOf::Instant(i64::MAX),
    ] {
        assert_eq!(the_name(&k, r).unwrap(), std::slice::from_ref(&new));
    }
    assert_eq!((sought(&k, "Aminah"), sought(&k, "Rahmawati")), (1, 0));
    drop(k);

    lose_the_indexes(&dir);
    let k = Kernel::open(&dir).unwrap();
    assert_eq!(k.last(), 1);
    let before = named("Siti Rahmawati");
    let first = before.facts[0].value.clone();
    assert_eq!(the_name(&k, AsOf::Position(1)).unwrap(), [first]);
    let recorded = shared::written::instant_seconds(&before.recorded).unwrap();
    assert!(
        the_name(&k, AsOf::Instant(recorded - 1))
            .unwrap()
            .is_empty()
    );
    let t = Time::parse("2026-12-01").unwrap();
    let late = |e: Option<Error>| matches!(e, Some(Error::PastTheBreak { last: 1 }));
    for r in [
        AsOf::Position(2),
        AsOf::Instant(recorded),
        AsOf::Instant(i64::MAX),
    ] {
        assert!(late(the_name(&k, r).err()));
        assert!(late(k.entity(&id(3001), &t, r, None).err()));
        assert!(late(k.history(&id(3001), NAME, &t, &t, r, None).err()));
        assert!(late(k.referring(&[id(3001)], &t, r, None, None).err()));
        let scan = Scan {
            property: NAME.into(),
            t: t.clone(),
            r,
            filter: None,
        };
        assert!(late(k.with_property(&scan, None).err()));
    }
    // As known at the last position.
    assert_eq!(sought(&k, "Rahmawati"), 1);
    drop(k);

    // The first record itself: nothing is known, which is not "nothing held".
    write_into(&dir.join("journal/000000000001.journal"), 0, "{", "[");
    lose_the_indexes(&dir);
    let k = Kernel::open(&dir).unwrap();
    assert_eq!(k.last(), 0);
    assert!(matches!(
        the_name(&k, AsOf::Instant(i64::MAX)),
        Err(Error::PastTheBreak { last: 0 })
    ));
}

/// A group is all or nothing, also where a break cuts it.
#[test]
fn a_group_cut_by_a_break_is_not_read_in_part() {
    let dir = folder("cut-group");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    k.add(1, &[action(2), action(3), action(4)]).unwrap();
    k.add(4, &[action(5)]).unwrap();
    drop(k);
    write_into(&dir.join("journal/000000000001.journal"), 4, "{", "[");
    lose_the_indexes(&dir);
    // The fourth is proved by nothing, so its group is not whole.
    assert_eq!(Kernel::open(&dir).unwrap().last(), 1);
}

/// The same past the first batch taken in catching up.
#[test]
fn a_group_cut_after_a_batch_is_not_read_in_part() {
    let dir = folder("cut-after-a-batch");
    let mut k = born(&dir);
    let batch = crate::BATCH as u64;
    let empty = |n: u64| Action {
        id: id(500_000 + n),
        recorded: action(1).recorded,
        facts: Vec::new(),
        ..action(1)
    };
    let many: Vec<Action> = (1..=batch).map(empty).collect();
    k.add(0, &many).unwrap();
    let cut: Vec<Action> = (batch + 1..=batch + 4).map(empty).collect();
    k.add(batch, &cut).unwrap();
    k.add(batch + 4, &[empty(batch + 5)]).unwrap();
    drop(k);
    // The one after the group: nothing proves the group's last.
    let line = crate::BATCH + 4;
    write_into(&dir.join("journal/000000000001.journal"), line, "{", "[");
    lose_the_indexes(&dir);
    assert_eq!(Kernel::open(&dir).unwrap().last(), batch);
}

#[test]
fn past_a_break_the_holders_that_can_be_proved_are_given() {
    let dir = folder("holders");
    let mut k = born(&dir);
    let mut files = Vec::new();
    for content in [b"both", b"late"] {
        files.push(k.store_file(&content[..], &id(1), 0).unwrap());
    }
    for n in 1..=5 {
        let mut a = action(n);
        a.attachments = match n {
            2 => vec![files[0].clone()],
            5 => files.clone(),
            _ => Vec::new(),
        };
        k.add(n - 1, &[a]).unwrap();
    }
    drop(k);
    write_into(&dir.join("journal/000000000001.journal"), 3, "{", "[");
    let k = Kernel::open(&dir).unwrap();
    let both = k.file_holders(&files[0]).unwrap();
    assert!(both.len() == 1 && both[0].0 == 2);
    assert!(matches!(k.file_holders(&files[1]), Err(Error::Broken(_))));
    drop(k);
    // With the indexes lost too, "no holder" would not be known.
    lose_the_indexes(&dir);
    let k = Kernel::open(&dir).unwrap();
    assert_eq!(k.file_holders(&files[0]).unwrap().len(), 1);
    assert!(matches!(
        k.file_holders(&files[1]),
        Err(Error::PastTheBreak { last: 2 })
    ));
}

/// The last record of a closed segment changed: the first link of the next
/// shows it, so it is not given, and destroys nothing.
#[test]
fn the_record_before_a_break_is_not_given() {
    let dir = folder("before-a-break");
    let mut k = born(&dir);
    let mut retraction = redaction();
    retraction.id = id(9001);
    retraction.recorded = action(4).recorded;
    retraction.facts[0].kind = FactKind::Retraction;
    let group = [named("Siti Rahmawati"), action(2), action(3), retraction];
    k.add(0, &group).unwrap();
    k.add(4, &[action(5)]).unwrap();
    drop(k);
    let journal = dir.join("journal");
    fs::remove_dir_all(&journal).unwrap();
    let mut j = Journal::open_with_limit(&journal, 0, 1).unwrap();
    j.append(&group).unwrap();
    j.append(&[action(5)]).unwrap();
    drop(j);
    let segment = journal.join("000000000001.journal");
    let good = write_into(&segment, 3, "\"retraction\"", "\"redaction\"");
    for lost in [false, true] {
        if lost {
            lose_the_indexes(&dir);
        }
        let k = Kernel::open(&dir).unwrap();
        assert!(chain_broken(&k));
        assert_eq!(k.changes(1, 9).unwrap().len(), 3);
        assert!(matches!(k.changes(4, 1), Err(Error::Broken(_))));
    }
    fs::write(&segment, good).unwrap();
    lose_the_indexes(&dir);
    let k = Kernel::open(&dir).unwrap();
    assert!(k.closed().is_none());
    assert_eq!(k.changes(1, 1).unwrap()[0].1, named("Siti Rahmawati"));
}

/// While it is not known whether a group was stored, a request key is never
/// answered "not used" (F-30, 4).
#[test]
fn a_key_is_not_called_unused_while_that_is_not_known() {
    let dir = folder("keys");
    let mut k = born(&dir);
    let keyed = Action {
        request_key: Some("r-1".into()),
        ..action(1)
    };
    k.add(0, &[keyed]).unwrap();
    assert_eq!(k.by_request_key(&id(1), "r-2").unwrap(), None);
    k.writing.not_known("the disk does not answer".into());
    assert!(matches!(
        k.by_request_key(&id(1), "r-2"),
        Err(Error::WritingClosed(Closed::Storing(_)))
    ));
    let found = k.by_request_key(&id(1), "r-1").unwrap();
    assert_eq!(found.map(|f| (f.0, f.1)), Some((1, id(1001))));
}

#[test]
fn a_value_store_of_another_format_is_refused() {
    let dir = folder("format");
    drop(born(&dir));
    let db = rusqlite::Connection::open(dir.join("values.sqlite")).unwrap();
    for change in [
        "UPDATE register_kernel SET value = '0'",
        "DELETE FROM register_kernel",
    ] {
        let sql = format!("{change} WHERE name = 'format'");
        db.execute(&sql, []).unwrap();
        assert!(matches!(Kernel::open(&dir), Err(Error::OtherFormat(_))));
    }
    // And left as it is: its own tables are not added to.
    db.execute_batch("DROP TABLE held_value").unwrap();
    assert!(matches!(Kernel::open(&dir), Err(Error::OtherFormat(_))));
    assert!(db.prepare("SELECT * FROM held_value").is_err());
}

/// The same, when the indexes are built again before they catch up.
#[test]
fn building_the_indexes_again_finishes_a_redaction() {
    let dir = folder("built-again");
    let mut k = born(&dir);
    k.add(0, &[named("Siti Rahmawati")]).unwrap();
    let mut redaction = redaction();
    (redaction.name, redaction.reason) = (None, None);
    k.journal.append(&[redaction]).unwrap();
    k.register(&[Property::new(NAME, false, true)]).unwrap();
    given_as_redacted(&k);
    assert_eq!(anywhere(&dir, b"Rahmawati"), Vec::<PathBuf>::new());
}

/// A retraction that damage turned into a redaction destroys nothing, though
/// the indexes are built again from the journal.
#[test]
fn a_changed_record_destroys_no_value() {
    for long in [false, true] {
        let dir = folder("turned");
        let mut k = born(&dir);
        let mut retraction = redaction();
        retraction.facts[0].kind = FactKind::Retraction;
        let mut group = vec![named("Siti Rahmawati"), retraction];
        // More than the indexes take at once, or less.
        group.extend((3..if long { 1200 } else { 5 }).map(|n| Action {
            id: id(10_000 + n),
            recorded: "2026-12-14T09:00:00+07:00".into(),
            facts: Vec::new(),
            ..action(3)
        }));
        k.add(0, &group).unwrap();
        drop(k);
        let segment = dir.join("journal/000000000001.journal");
        let good = write_into(&segment, 1, "\"retraction\"", "\"redaction\"");
        lose_the_indexes(&dir);
        assert!(chain_broken(&Kernel::open(&dir).unwrap()));
        fs::write(&segment, good).unwrap();
        let k = Kernel::open(&dir).unwrap();
        assert!(k.closed().is_none());
        assert_eq!(k.changes(1, 1).unwrap()[0].1, named("Siti Rahmawati"));
    }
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

/// What opening again mends is told apart from a broken chain, which a person
/// mends (F-59).
#[test]
fn a_kernel_says_when_it_waits_to_be_opened_again() {
    let dir = folder("stuck");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    assert!(!k.stuck());

    // Recorded, and the indexes could not follow: nothing is read, and a
    // request with a key is not even looked for.
    let other = rusqlite::Connection::open(dir.join("index.sqlite")).unwrap();
    let refuses = "CREATE TRIGGER refuses BEFORE INSERT ON indexed_fact
                   BEGIN SELECT RAISE(ABORT, 'refused'); END;";
    other.execute_batch(refuses).unwrap();
    assert_eq!(k.add(1, &[action(2)]), Ok(2));
    assert!(matches!(k.by_request_key(&id(1), "r"), Err(Error::Behind)));
    assert!(k.stuck());
    other.execute_batch("DROP TRIGGER refuses").unwrap();
    drop((k, other));
    let mut k = Kernel::open(&dir).unwrap();
    assert!(!k.stuck() && k.by_request_key(&id(1), "r").unwrap().is_none());

    k.writing.not_known("the disk does not answer".into());
    assert!(k.stuck());
    drop(k);
    k = Kernel::open(&dir).unwrap();
    assert!(!k.stuck());
    k.writing.broken(&kernel_journal::Broken {
        segment: "000000000001.journal".into(),
        line: 1,
        why: "a test".into(),
    });
    assert!(!k.stuck());

    assert!(k.has_room() && !dir.join(crate::ROOM_TRIED).exists());
    fs::create_dir(dir.join(crate::ROOM_TRIED)).unwrap();
    assert!(!k.has_room());
}

/// D-240, F-59: what the program opens again by itself never writes on a
/// chain it found broken, though the check finds nothing: of the last record
/// only the memory knew. The opening at a start does, as it always did.
#[test]
fn opened_again_by_itself_a_break_met_stays_closed() {
    let dir = folder("met");
    let mut k = born(&dir);
    k.add(0, &[action(1)]).unwrap();
    k.add(1, &[action(2)]).unwrap();
    let segment = dir.join("journal/000000000001.journal");
    let good = write_into(&segment, 1, "\"direct\"", "\"import\"");
    assert!(matches!(k.changes(2, 1), Err(Error::Broken(_))));
    drop(k);
    // Noted or not: the disk may refuse the note.
    for noted in [true, false] {
        if !noted {
            fs::remove_file(dir.join("chain-broken")).unwrap();
        }
        let mut k = Kernel::open_again(&dir).unwrap();
        assert!(chain_broken(&k) && !k.stuck());
        assert!(matches!(
            k.add(2, &[action(3)]),
            Err(AddError::WritingClosed(Closed::Chain(_)))
        ));
        assert_eq!(k.last(), 2);
        // The record changed is given no more than before.
        assert_eq!(k.changes(1, 9).unwrap().len(), 1);
        assert!(matches!(k.changes(2, 1), Err(Error::Broken(_))));
        drop(k);
        assert!(dir.join("chain-broken").exists());
    }
    // Nor do indexes built meanwhile take it.
    lose_the_indexes(&dir);
    assert_eq!(Kernel::open_again(&dir).unwrap().last(), 1);
    #[cfg(unix)]
    {
        let other = dir.with_file_name("met-by-another-name");
        let _ = fs::remove_file(&other);
        std::os::unix::fs::symlink(&dir, &other).unwrap();
        assert!(chain_broken(&Kernel::open_again(&other).unwrap()));
    }
    fs::write(&segment, good).unwrap();
    assert!(chain_broken(&Kernel::open_again(&dir).unwrap()));
    let mut k = Kernel::open(&dir).unwrap();
    assert_eq!(k.changes(2, 1).unwrap()[0].1, action(2));
    k.add(2, &[action(3)]).unwrap();

    // Not known first, and the break met after.
    k.writing.not_known("the disk does not answer".into());
    assert!(k.stuck());
    write_into(&segment, 2, "\"direct\"", "\"import\"");
    assert!(matches!(k.changes(3, 1), Err(Error::Broken(_))));
    assert!(chain_broken(&k) && !k.stuck());
    drop(k);
    assert!(chain_broken(&Kernel::open_again(&dir).unwrap()));
}

/// F-72: for whom an action was done stays told where the fingerprint of what
/// was sent is destroyed, and while writing is closed; of one not known, "not
/// recorded" is not said while it may be there.
#[test]
fn for_whom_an_action_was_done_stays_told() {
    let dir = folder("done-for");
    let mut k = born(&dir);
    let done = |person: Option<u64>, task: Option<u64>| DoneFor {
        person: person.map(id),
        task: task.map(id),
    };
    let first = Action {
        on_behalf_of: Some(id(21)),
        task: Some(id(31)),
        sent: Some("sha256:0f".into()),
        ..named("Siti Rahmawati")
    };
    let second = Action {
        on_behalf_of: None,
        task: Some(id(32)),
        ..action(2)
    };
    k.add(0, &[first, second, action(3)]).unwrap();
    let all = |k: &Kernel| {
        for (n, told) in [
            (1, done(Some(21), Some(31))),
            (2, done(None, Some(32))),
            (3, done(None, None)),
        ] {
            assert_eq!(k.done_for(&action(n).id).unwrap(), Some(told), "{n}");
        }
    };
    all(&k);
    assert_eq!(k.done_for(&id(77)).unwrap(), None);
    // The identifier of a fact is no action's.
    assert_eq!(k.done_for(&action(1).facts[0].id).unwrap(), None);

    // The value redacted takes the fingerprint with it.
    assert!(k.sent(&action(1).id).unwrap().is_some());
    k.add(3, &[later_redaction()]).unwrap();
    assert_eq!(k.sent(&action(1).id).unwrap(), None);
    all(&k);

    // Writing closes at a break past them.
    let last = Action {
        recorded: "2026-12-13T09:02:00+07:00".into(),
        ..action(5)
    };
    k.add(4, &[last]).unwrap();
    drop(k);
    change(&dir.join("journal/000000000001.journal"), 3);
    let k = Kernel::open(&dir).unwrap();
    assert!(chain_broken(&k));
    all(&k);
    assert!(matches!(k.done_for(&id(77)), Err(Error::WritingClosed(_))));
}
