//! The journal's mechanical tests: the writing there and back, segments, the
//! chain, and what a crash leaves.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use kernel_form::{Action, Fact, FactKind, Fingerprint, Id, Proposed, Time, Value};

use crate::record;
use crate::{Failed, Fault, Record};

type Journal = crate::Journal;

/// A folder of its own for one test, emptied first.
fn folder(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("uniti-journal-{}-{name}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn id(n: u64) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).unwrap()
}

/// An action `n`, with one statement of a value, a name, and a reason.
fn action(n: u64) -> Action {
    Action {
        id: id(1000 + n),
        recorded: "2026-12-13T09:00:00+07:00".into(),
        actor: id(1),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: "direct".into(),
        name: Some(format!("record {n}")),
        reason: Some("Budi asked".into()),
        confidence: None,
        authority: None,
        task: None,
        request_key: Some(format!("k{n}")),
        sent: None,
        kind: Some("uniti/base/record".into()),
        proposed: None,
        attachments: Vec::new(),
        facts: vec![Fact {
            id: id(2000 + n),
            entity: id(3000 + n),
            property: "alex/rental/rental_date".into(),
            value: Some(Value::Date("2026-10-06".into())),
            valid: Time::parse("2026-10-06").unwrap(),
            kind: FactKind::Statement,
            target: None,
            version: "alex/rental@1.0.0".into(),
        }],
    }
}

/// The action as the journal gives it back: no value, no words.
fn stripped(mut a: Action) -> Action {
    for word in a.words_mut() {
        *word = None;
    }
    for f in &mut a.facts {
        f.value = None;
    }
    a
}

fn records(j: &Journal) -> Vec<Record> {
    let mut out = Vec::new();
    j.scan(|r| out.push(r)).unwrap();
    out
}

fn segment(dir: &std::path::Path, first: u64) -> PathBuf {
    dir.join(format!("{first:012}.journal"))
}

fn append_raw(path: &std::path::Path, bytes: &[u8]) {
    let mut f = OpenOptions::new().append(true).open(path).unwrap();
    f.write_all(bytes).unwrap();
}

#[test]
fn a_record_there_and_back_with_every_part() {
    let mut a = action(1);
    a.on_behalf_of = Some(id(7));
    a.approver = Some(id(8));
    a.approval = Some("passkey:abc".into());
    a.confidence = Some("sure, says Siti".into());
    a.authority = Some("asked by Wayan".into());
    a.sent = Some("sha256:5e17".into());
    a.task = Some(id(9));
    a.attachments = vec![Fingerprint::parse(&format!("sha256:{}", "0a".repeat(32))).unwrap()];
    a.facts.push(Fact {
        id: id(2100),
        entity: id(3001),
        property: "alex/rental/rental_date".into(),
        value: None,
        valid: Time::parse("2026-10-06T10:00:00+07:00").unwrap(),
        kind: FactKind::Retraction,
        target: Some(id(2001)),
        version: "alex/rental@1.0.0".into(),
    });
    let line = record::write(5, Some("sha256:00"), (4, 6), &a);
    let r = record::read::<Action>(&line).unwrap();
    assert_eq!((r.position, r.group), (5, (4, 6)));
    assert_eq!(r.previous.as_deref(), Some("sha256:00"));
    let words = r.content.words();
    assert!(words.iter().all(|w| w.as_deref() == Some("")));
    assert_eq!(stripped(r.content), stripped(a));
    // No value and no word of the action is in the journal.
    let text = String::from_utf8(line).unwrap();
    assert!(
        !text.contains("2026-10-06\"}") && !text.contains("Budi") && !text.contains("record 1")
    );
    assert!(!text.contains("Siti") && !text.contains("Wayan") && !text.contains("5e17"));
}

#[test]
fn only_the_one_writing_is_read() {
    let line = record::write(1, None, (1, 1), &action(1));
    let text = String::from_utf8(line.clone()).unwrap();
    let spaced = text.replacen(':', ": ", 1);
    assert!(record::read::<Action>(spaced.as_bytes()).is_err());
    let other = text.replace("\"format\":\"1\"", "\"format\":\"2\"");
    assert!(record::read::<Action>(other.as_bytes()).is_err());
    let extra = text.replacen('{', "{\"colour\":\"red\",", 1);
    assert!(record::read::<Action>(extra.as_bytes()).is_err());
    assert!(record::read::<Action>(&line).is_ok());
}

/// What is proposed (F-61) is held to the one writing too, and a frame holds
/// none of it.
#[test]
fn only_the_one_writing_of_what_is_proposed_is_read() {
    let mut a = action(1);
    let facts = action(2).facts;
    a.proposed = Some(Box::new(Proposed {
        kind: "uniti/base/record".into(),
        name: Some("Budi's rental".into()),
        reason: None,
        attachments: Vec::new(),
        facts,
    }));
    let line = record::write(1, None, (1, 1), &a);
    let read = record::read::<Action>(&line).unwrap().content;
    let proposed = read.proposed.unwrap();
    assert_eq!(proposed.name.as_deref(), Some(""));
    assert_eq!((proposed.reason, proposed.facts.len()), (None, 1));
    let text = String::from_utf8(line).unwrap();
    assert!(!text.contains("Budi"));
    let within = |more: &str| {
        let changed = text.replacen("\"proposed\":{", &format!("\"proposed\":{{{more},"), 1);
        assert_ne!(changed, text);
        record::read::<Action>(changed.as_bytes())
    };
    for more in ["\"actor\":\"x\"", "\"attachments\":[]", "\"reason\":false"] {
        assert!(within(more).is_err(), "{more}");
    }
    let frame = record::read_frame(&record::write_frame(&a)).unwrap();
    assert!(frame.proposed.is_none());
}

#[test]
fn groups_take_their_positions_and_come_back_in_order() {
    let dir = folder("groups");
    let mut j = Journal::open(&dir, 0).unwrap();
    assert_eq!(j.last(), 0);
    j.append(&[action(1)]).unwrap();
    j.append(&[action(2), action(3), action(4)]).unwrap();
    assert_eq!(j.last(), 4);
    drop(j);
    let j = Journal::open(&dir, 0).unwrap();
    assert!(j.broken().is_none());
    let rs = records(&j);
    let shape: Vec<_> = rs.iter().map(|r| (r.position, r.group)).collect();
    assert_eq!(shape, [(1, (1, 1)), (2, (2, 4)), (3, (2, 4)), (4, (2, 4))]);
    assert_eq!(rs[0].previous, None);
    assert_eq!(stripped(rs[2].content.clone()), stripped(action(3)));
}

#[test]
fn segments_close_at_the_limit_and_link() {
    let dir = folder("segments");
    let mut j = Journal::open_with_limit(&dir, 0, 1).unwrap();
    for n in 1..=3 {
        j.append(&[action(n)]).unwrap();
    }
    j.append(&[action(4), action(5)]).unwrap();
    drop(j);
    for first in [1, 2, 3, 4] {
        assert!(segment(&dir, first).exists(), "segment {first}");
    }
    let mut j = Journal::open_with_limit(&dir, 0, 1).unwrap();
    assert!(j.broken().is_none());
    assert_eq!(j.last(), 5);
    j.append(&[action(6)]).unwrap();
    assert_eq!(records(&j).len(), 6);
}

#[test]
fn reading_from_a_position_skips_the_segments_before_it() {
    let dir = folder("from");
    let mut j = Journal::open_with_limit(&dir, 0, 1).unwrap();
    for n in 1..=3 {
        j.append(&[action(n)]).unwrap();
    }
    j.append(&[action(4), action(5)]).unwrap();
    let mut got = Vec::new();
    j.read_from(3, |r| {
        got.push(r.position);
        r.position < 4
    })
    .unwrap();
    assert_eq!(got, [3, 4]);
    // The segment just before is the one the first record links to.
    fs::write(segment(&dir, 1), b"").unwrap();
    assert!(j.read_from(3, |_| true).is_ok());
    fs::write(segment(&dir, 3), b"").unwrap();
    assert!(matches!(j.read_from(4, |_| true), Err(Fault::Broken(_))));
}

/// Long enough that a position is found by halving, not by reading all.
#[test]
fn every_position_is_found_in_a_long_segment() {
    let dir = folder("long");
    let mut j = Journal::open(&dir, 0).unwrap();
    for n in (1..1000).step_by(2) {
        j.append(&[action(n), action(n + 1)]).unwrap();
    }
    assert!(fs::metadata(segment(&dir, 1)).unwrap().len() > 300_000);
    for from in (1..=1000).step_by(7).chain([2, 999, 1000]) {
        let mut got = Vec::new();
        j.read_from(from, |r| {
            got.push(r.position);
            got.len() < 3
        })
        .unwrap();
        let want: Vec<u64> = (from..=1000).take(3).collect();
        assert_eq!(got, want);
    }
    assert!(j.read_from(1001, |_| panic!("past the last")).is_ok());
}

#[test]
fn a_journal_that_ends_before_what_was_confirmed_is_broken() {
    let dir = folder("early");
    let mut j = Journal::open(&dir, 0).unwrap();
    for n in 1..=3 {
        j.append(&[action(n)]).unwrap();
    }
    drop(j);
    assert!(Journal::open(&dir, 3).unwrap().broken().is_none());
    let path = segment(&dir, 1);
    let whole = fs::read(&path).unwrap();
    // The last line cut short: without more, as a crash leaves it; not when
    // it is known to have been confirmed. Nothing is cut then.
    let cut = &whole[..whole.len() - 9];
    fs::write(&path, cut).unwrap();
    let mut j = Journal::open(&dir, 3).unwrap();
    assert!(j.broken().is_some_and(|b| b.why.contains("position 3")));
    assert_eq!(j.last(), 2);
    assert!(j.append(&[action(3)]).is_err());
    assert_eq!(fs::read(&path).unwrap(), cut);
    // The whole journal lost.
    fs::remove_file(&path).unwrap();
    let j = Journal::open(&dir, 3).unwrap();
    assert!(j.broken().is_some());
    assert_eq!(j.last(), 0);
}

#[test]
fn a_line_cut_short_by_a_crash_is_cut() {
    let dir = folder("torn");
    let mut j = Journal::open(&dir, 0).unwrap();
    j.append(&[action(1)]).unwrap();
    drop(j);
    let line = record::write(2, Some("sha256:x"), (2, 2), &action(2));
    append_raw(&segment(&dir, 1), &line[..line.len() / 2]);
    let mut j = Journal::open(&dir, 0).unwrap();
    assert!(j.broken().is_none());
    assert_eq!(j.last(), 1);
    j.append(&[action(2)]).unwrap();
    assert_eq!(records(&j).len(), 2);
}

/// The bytes of a journal holding action 1, then the group 2 – 4, and the
/// line where each record ends.
fn two_groups() -> Vec<Vec<u8>> {
    let full = folder("full");
    let mut k = Journal::open(&full, 0).unwrap();
    k.append(&[action(1)]).unwrap();
    k.append(&[action(2), action(3), action(4)]).unwrap();
    let bytes = fs::read(segment(&full, 1)).unwrap();
    bytes
        .split_inclusive(|b| *b == b'\n')
        .map(<[u8]>::to_vec)
        .collect()
}

#[test]
fn a_group_not_finished_is_cut_whole() {
    let lines = two_groups();
    let dir = folder("unfinished");
    let mut j = Journal::open(&dir, 0).unwrap();
    j.append(&[action(1)]).unwrap();
    drop(j);
    // As a crash leaves it: two whole records of the group, the third lost.
    append_raw(&segment(&dir, 1), &[&lines[1][..], &lines[2][..]].concat());
    let mut j = Journal::open(&dir, 0).unwrap();
    assert!(j.broken().is_none(), "{:?}", j.broken());
    assert_eq!(j.last(), 1);
    // Exactly as before the group: the same chain goes on.
    j.append(&[action(2), action(3), action(4)]).unwrap();
    assert_eq!(fs::read(segment(&dir, 1)).unwrap(), lines.concat());
}

#[test]
fn a_whole_line_that_cannot_be_read_breaks_the_chain() {
    let mut lines = two_groups();
    lines[2][10] = 0;
    let dir = folder("unreadable");
    fs::create_dir_all(&dir).unwrap();
    fs::write(segment(&dir, 1), lines.concat()).unwrap();
    let j = Journal::open(&dir, 0).unwrap();
    assert_eq!(j.broken().map(|b| b.line), Some(3));
    // Nothing was cut: a person decides.
    assert_eq!(fs::read(segment(&dir, 1)).unwrap(), lines.concat());
}

#[test]
fn a_changed_record_breaks_the_chain_and_closes_writing() {
    let dir = folder("changed");
    let mut j = Journal::open(&dir, 0).unwrap();
    for n in 1..=3 {
        j.append(&[action(n)]).unwrap();
    }
    drop(j);
    let path = segment(&dir, 1);
    let text = String::from_utf8(fs::read(&path).unwrap()).unwrap();
    let changed = text.replacen("\"source\":\"direct\"", "\"source\":\"import\"", 1);
    fs::write(&path, changed).unwrap();
    let mut j = Journal::open(&dir, 0).unwrap();
    let b = j.broken().cloned().unwrap();
    assert_eq!(b.line, 2, "{b}");
    assert!(j.append(&[action(4)]).is_err());
    assert!(matches!(j.scan(|_| {}), Err(Fault::Broken(_))));
    // Nothing was cut.
    assert_eq!(fs::read(&path).unwrap().len(), text.len());
}

#[test]
fn a_changed_closed_segment_is_found_by_its_links() {
    let dir = folder("closed");
    let mut j = Journal::open_with_limit(&dir, 0, 1).unwrap();
    for n in 1..=3 {
        j.append(&[action(n)]).unwrap();
    }
    drop(j);
    let path = segment(&dir, 2);
    let text = String::from_utf8(fs::read(&path).unwrap()).unwrap();
    fs::write(
        &path,
        text.replace("\"source\":\"direct\"", "\"source\":\"other\""),
    )
    .unwrap();
    let j = Journal::open_with_limit(&dir, 0, 1).unwrap();
    assert_eq!(
        j.broken().map(|b| b.segment.as_str()),
        Some("000000000003.journal")
    );
}

#[test]
fn a_missing_segment_breaks_the_chain() {
    let dir = folder("missing");
    let mut j = Journal::open_with_limit(&dir, 0, 1).unwrap();
    for n in 1..=3 {
        j.append(&[action(n)]).unwrap();
    }
    drop(j);
    fs::remove_file(segment(&dir, 2)).unwrap();
    let j = Journal::open_with_limit(&dir, 0, 1).unwrap();
    assert!(j.broken().is_some());
}

/// The disk fails once: what was written is cut, and the same group is
/// stored next.
#[test]
fn a_group_the_disk_refused_leaves_nothing() {
    let dir = folder("refused");
    let mut j = Journal::open(&dir, 0).unwrap();
    j.append(&[action(1)]).unwrap();
    let before = fs::read(segment(&dir, 1)).unwrap();
    j.failing = 1;
    assert!(matches!(j.append(&[action(2)]), Err(Failed::NotStored(_))));
    assert_eq!(fs::read(segment(&dir, 1)).unwrap(), before);
    assert_eq!(j.last(), 1);
    j.append(&[action(2)]).unwrap();
    drop(j);
    assert_eq!(records(&Journal::open(&dir, 2).unwrap()).len(), 2);
}

/// The disk fails for the cut too: nothing is written until the journal is
/// opened again, which tells what is stored.
#[test]
fn a_group_whose_outcome_is_not_known_stops_writing() {
    let dir = folder("unknown");
    let mut j = Journal::open(&dir, 0).unwrap();
    j.append(&[action(1)]).unwrap();
    j.failing = 2;
    assert!(matches!(j.append(&[action(2)]), Err(Failed::Unknown(_))));
    assert!(matches!(j.append(&[action(2)]), Err(Failed::NotStored(_))));
    drop(j);
    let mut j = Journal::open(&dir, 1).unwrap();
    assert!(j.broken().is_none());
    let next = j.last() + 1;
    j.append(&[action(next)]).unwrap();
}
