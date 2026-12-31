//! An allowing while the kernel is at fault: kept until it is known what
//! became of it, recorded once, and gone where it never was.

use std::path::Path;

use kernel::{door_9, door_13};

use super::*;

const OTHER: &str = "https://other.example/client";
const THIRD: &str = "https://third.example/client";
const OTHER_KEY: &str = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c21";
const THIRD_KEY: &str = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c31";

fn index(folder: &Path, statement: &str) {
    let code = "import sqlite3, sys\nc = sqlite3.connect(sys.argv[1])\n\
                c.execute(sys.argv[2])\nc.commit()";
    let mut python = std::process::Command::new("python3");
    let of = python
        .args(["-I", "-c", code])
        .arg(folder.join("index.sqlite"));
    assert!(of.arg(statement).status().expect("python3").success());
}

/// Opened once it is free: a program another test starts just then holds, for a
/// moment until it has begun, every file open here, a kernel's lock among them.
fn free(open: impl Fn() -> Result<kernel::Kernel, kernel::Error>) -> kernel::Kernel {
    for _ in 0..100 {
        match open() {
            Err(kernel::Error::InUse) => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            other => return other.expect("open"),
        }
    }
    panic!("the kernel was never let go");
}

impl Trial {
    fn folder(&self) -> PathBuf {
        door_13::state(&self.kernel).folder
    }

    /// The kernel let go, `meanwhile` done to its folder, and opened again.
    fn opened_again(&mut self, meanwhile: impl FnOnce(&Path)) {
        let folder = self.folder();
        let away = self.at.join("away");
        let _ = std::fs::remove_dir_all(&away);
        let away = door_9::birth(&away, door_9::Kind::Main, "+00:00").expect("a kernel");
        drop(std::mem::replace(&mut self.kernel, away));
        meanwhile(&folder);
        self.kernel = free(|| kernel::start::open(&folder));
    }

    /// Submitted, and the program stopped before the logins were told.
    fn submits(&mut self, login: &str, of: &Allowing) -> Answer {
        let person = self.people.person(login).expect("a person");
        let sent = sent(person, of).expect("written");
        submitted(&mut self.with().1, sent)
    }

    fn settles(&mut self) -> Result<(), Refused> {
        let (people, mut with) = self.with();
        people.settle_allowing(&mut with, None)
    }

    /// The clients whose allowing waits.
    fn wait(&self) -> Vec<String> {
        let all = self.people.logins.allowing().expect("read");
        all.into_iter().map(|a| a.identifier).collect()
    }
}

/// Recorded, while the indexes lack it: not known, so it waits, and nothing
/// is recorded a second time.
#[test]
fn an_allowing_the_indexes_lack_waits_until_the_kernel_is_opened_again() {
    let Some(mut t) = Trial::new("allowing-indexes") else {
        return;
    };
    let (login, sari) = t.in_with(&mut Device::new(1, HERE));
    let refuses = "CREATE TRIGGER refuses BEFORE INSERT ON indexed_fact \
                   BEGIN SELECT RAISE(ABORT, 'refused'); END";
    index(&t.folder(), refuses);
    let of = broken_off(&mut t, &login, (CLIENT, KEY));
    let last = t.last();
    let first = t.submits(&login, &of);
    assert!(matches!(first, Answer::Recorded(_)), "{first:?}");
    for _ in 0..2 {
        let settled = t.settles();
        assert!(matches!(settled, Err(Refused::Unknown(_))), "{settled:?}");
        assert_eq!(t.wait(), [CLIENT]);
    }
    index(&t.folder(), "DROP TRIGGER refuses");
    t.opened_again(|_| {});
    assert_eq!(t.last(), last + 1);
    for _ in 0..2 {
        assert_eq!(t.settles(), Ok(()));
        assert_eq!(t.last(), last + 1, "recorded once");
    }
    assert!(t.wait().is_empty());
    t.known("Agent", &[BACK]);
    assert_eq!(t.wants(&sari).until, Until::Stands(of.until));
}

/// Writing closed by a broken chain: one recorded before it broke is known
/// all the same; one that was not waits; and one tried for the first time
/// then never was.
#[test]
fn an_allowing_while_writing_is_closed_is_known_waits_or_never_was() {
    let Some(mut t) = Trial::new("allowing-closed") else {
        return;
    };
    let (login, sari) = t.in_with(&mut Device::new(1, HERE));
    let recorded = broken_off(&mut t, &login, (CLIENT, KEY));
    let answer = t.submits(&login, &recorded);
    assert!(matches!(answer, Answer::Recorded(_)), "{answer:?}");
    let not_yet = broken_off(&mut t, &login, (OTHER, OTHER_KEY));
    let last = t.last();

    let mut whole = String::new();
    let segment = |folder: &Path| folder.join("journal/000000000001.journal");
    t.opened_again(|folder| {
        whole = std::fs::read_to_string(segment(folder)).expect("the journal");
        let mut lines: Vec<String> = whole.split_inclusive('\n').map(str::to_owned).collect();
        let before_last = lines.len() - 2;
        let changed = lines[before_last].replacen("\"source\":\"", "\"source\":\"x", 1);
        assert_ne!(changed, lines[before_last]);
        lines[before_last] = changed;
        std::fs::write(segment(folder), lines.concat()).expect("written");
    });
    let closed = |t: &Trial| door_13::state(&t.kernel).writing_closed.is_some();
    assert!(closed(&t));
    let settled = t.settles();
    assert!(matches!(settled, Err(Refused::Fault(_))), "{settled:?}");
    assert_eq!(t.wait(), [OTHER], "the one recorded is known");
    let third = broken_off(&mut t, &login, (THIRD, THIRD_KEY));
    let now = t.now;
    let (people, mut with) = t.with();
    let tried = people.carry_out_allowing(&mut with, &third, Some(now));
    assert!(matches!(tried, Err(Refused::Fault(_))), "{tried:?}");
    assert_eq!(t.wait(), [OTHER], "the first try never was");

    t.opened_again(|folder| std::fs::write(segment(folder), &whole).expect("mended"));
    assert!(!closed(&t));
    for _ in 0..2 {
        assert_eq!(t.settles(), Ok(()));
        assert_eq!(t.last(), last + 1, "recorded once");
    }
    assert!(t.wait().is_empty());
    t.known("Agent", &[BACK]);
    assert_eq!(t.wants(&sari).until, Until::Stands(recorded.until));
    let theirs = t.people.logins.task(&login, (KERNEL, OTHER), now);
    let theirs = theirs.expect("read").expect("a task");
    assert_eq!((theirs.task, theirs.until), (not_yet.task, not_yet.until));
}
