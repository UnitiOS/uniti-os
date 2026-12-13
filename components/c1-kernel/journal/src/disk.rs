//! The journal on disk (D-153, F-2): a folder of **segments**, each a file of
//! records, named by the position of its first record — `000000000001.journal`.
//! Only the last segment is open; a segment that reaches the limit is closed
//! when the next group begins, and never changed again.
//!
//! **Durable storing.** A group is written at once and forced to the disk
//! before it is confirmed — one wait per group (the guide's path 1).
//!
//! **Opening** checks what physical form row 2 asks on start (D-243): the
//! open segment, every record, and the links between segments — each closed
//! segment's first and last records. What a crash leaves past the last
//! confirmed group — a line cut short, or whole records of a group not
//! closed — was never confirmed, so it is cut. **Anything else that does not
//! hold is a broken chain**: the journal stays readable and refuses every
//! write (D-238); a person decides. Reading every segment again, the whole
//! chain, is [`Journal::scan`].
//!
//! *Stated openly:* the last record is linked to by none, so a change to it
//! alone that leaves it readable is found only against a copy — the standby,
//! a backup, an export (D-154, D-58).

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use kernel_form::Action;
use shared::canonical::sha256;

use crate::record::{self, Record};

/// A segment is closed once it holds this many bytes (F-2): reading the open
/// segment on start stays well under a second.
pub const SEGMENT_LIMIT: u64 = 64 * 1024 * 1024;

const SUFFIX: &str = ".journal";

/// Where and why the chain does not hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Broken {
    /// The segment's file name.
    pub segment: String,
    /// The line in the segment, counted from 1; 0 for its last line.
    pub line: usize,
    pub why: String,
}

impl std::fmt::Display for Broken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}, line {}: {}", self.segment, self.line, self.why)
    }
}

/// A failure of reading the journal again.
#[derive(Debug)]
pub enum Fault {
    Io(io::Error),
    Broken(Broken),
}

impl From<io::Error> for Fault {
    fn from(e: io::Error) -> Fault {
        Fault::Io(e)
    }
}

/// The last record held: what the next one links to, and its group.
#[derive(Clone, Debug)]
struct Last {
    position: u64,
    fingerprint: String,
    group: (u64, u64),
}

impl Last {
    /// Whether its group is closed.
    fn closes(&self) -> bool {
        self.position == self.group.1
    }
}

/// One organisation's journal.
#[derive(Debug)]
pub struct Journal {
    dir: PathBuf,
    limit: u64,
    /// The first position of every segment, in order.
    segments: Vec<u64>,
    /// The open segment and its length.
    open: Option<(File, u64)>,
    last: Option<Last>,
    broken: Option<Broken>,
    /// A write failed half way: nothing more until the journal is opened
    /// again, which cuts what was not confirmed.
    failed: bool,
}

fn name(first: u64) -> String {
    format!("{first:012}{SUFFIX}")
}

fn broken(segment: u64, line: usize, why: &str) -> Broken {
    Broken {
        segment: name(segment),
        line,
        why: why.to_owned(),
    }
}

/// The complete lines of a text, each with the offset just past its line
/// feed; bytes after the last line feed are not a line.
fn lines(bytes: &[u8]) -> Vec<(&[u8], usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'\n' {
            out.push((&bytes[start..i], i + 1));
            start = i + 1;
        }
    }
    out
}

/// The chain as it is followed: each record checked against the last.
fn follow(last: Option<&Last>, line: &[u8]) -> Result<(Record, Last), String> {
    let r = record::read(line).map_err(str::to_owned)?;
    let (want, link) = match last {
        None => (1, None),
        Some(l) => (l.position + 1, Some(l.fingerprint.as_str())),
    };
    if r.position != want {
        return Err(format!("position {} where {want} is due", r.position));
    }
    if r.previous.as_deref() != link {
        return Err("the link to the record before does not hold".to_owned());
    }
    let group_ok = match last {
        Some(l) if !l.closes() => r.group == l.group,
        _ => r.group.0 == r.position,
    };
    if !group_ok {
        return Err("a group is cut short".to_owned());
    }
    let next = Last {
        position: r.position,
        fingerprint: sha256(line),
        group: r.group,
    };
    Ok((r, next))
}

impl Journal {
    /// Opens the journal in `dir`, made if it is not there.
    pub fn open(dir: &Path) -> io::Result<Journal> {
        Journal::open_with_limit(dir, SEGMENT_LIMIT)
    }

    /// As [`Journal::open`], with another limit of a segment (for tests).
    pub fn open_with_limit(dir: &Path, limit: u64) -> io::Result<Journal> {
        fs::create_dir_all(dir)?;
        let mut segments = Vec::new();
        for entry in fs::read_dir(dir)? {
            let file = entry?.file_name();
            let Some(stem) = file.to_str().and_then(|f| f.strip_suffix(SUFFIX)) else {
                continue;
            };
            if stem.len() == 12 && stem.bytes().all(|b| b.is_ascii_digit()) {
                segments.push(stem.parse().unwrap_or(0));
            }
        }
        segments.sort_unstable();
        let mut j = Journal {
            dir: dir.to_owned(),
            limit,
            segments,
            open: None,
            last: None,
            broken: None,
            failed: false,
        };
        if let Err(b) = j.check_on_start()? {
            j.broken = Some(b);
        }
        Ok(j)
    }

    fn path(&self, first: u64) -> PathBuf {
        self.dir.join(name(first))
    }

    /// The closed segments' links, then the open segment whole.
    fn check_on_start(&mut self) -> io::Result<Result<(), Broken>> {
        let Some((&open, closed)) = self.segments.split_last() else {
            return Ok(Ok(()));
        };
        let mut last: Option<Last> = None;
        // On a break, the last record is the last confirmed before it: the
        // journal stays readable up to there.
        for &first in closed {
            match self.check_closed(first, last.as_ref())? {
                Ok(l) => last = Some(l),
                Err(b) => {
                    self.last = last;
                    return Ok(Err(b));
                }
            }
        }
        let path = self.path(open);
        let bytes = fs::read(&path)?;
        if last.as_ref().map_or(1, |l| l.position + 1) != open {
            self.last = last;
            return Ok(Err(broken(
                open,
                1,
                "the segment is not named by its first position",
            )));
        }
        // The confirmed part: the records that follow the chain, up to the
        // last one that closes a group. A crash leaves past it only a line
        // cut short, or whole records of a group not closed — a group is
        // written at once, and a file grows only by what reached the disk.
        // A whole line that does not follow is damage: the chain is broken.
        let mut confirmed = (0, last.clone());
        for (n, (line, end)) in lines(&bytes).into_iter().enumerate() {
            match follow(last.as_ref(), line) {
                Ok((_, l)) => {
                    if l.closes() {
                        confirmed = (end, Some(l.clone()));
                    }
                    last = Some(l);
                }
                Err(why) => {
                    self.last = confirmed.1;
                    return Ok(Err(broken(open, n + 1, &why)));
                }
            }
        }
        let file = OpenOptions::new().read(true).append(true).open(&path)?;
        if confirmed.0 < bytes.len() {
            // Never confirmed: cut.
            file.set_len(confirmed.0 as u64)?;
            file.sync_all()?;
        }
        self.last = confirmed.1;
        self.open = Some((file, confirmed.0 as u64));
        Ok(Ok(()))
    }

    /// A closed segment: its first record links to the last before it, and
    /// its last record closes a group.
    fn check_closed(&self, first: u64, before: Option<&Last>) -> io::Result<Result<Last, Broken>> {
        let mut file = File::open(self.path(first))?;
        let (Some(head), Some(tail)) = (first_line(&mut file)?, last_line(&mut file)?) else {
            return Ok(Err(broken(
                first,
                1,
                "a closed segment ends with a whole record",
            )));
        };
        if let Err(why) = follow(before, &head) {
            return Ok(Err(broken(first, 1, &why)));
        }
        match record::read(&tail) {
            Ok(r) if r.position == r.group.1 && r.position >= first => Ok(Ok(Last {
                position: r.position,
                fingerprint: sha256(&tail),
                group: r.group,
            })),
            Ok(_) => Ok(Err(broken(
                first,
                0,
                "a closed segment ends with a group closed",
            ))),
            Err(why) => Ok(Err(broken(first, 0, why))),
        }
    }

    /// The position of the last confirmed record; 0 for an empty journal.
    /// When the chain is broken, the last confirmed before the break.
    pub fn last(&self) -> u64 {
        self.last.as_ref().map_or(0, |l| l.position)
    }

    /// Where the chain does not hold, found on opening.
    pub fn broken(&self) -> Option<&Broken> {
        self.broken.as_ref()
    }

    /// Stores a group of actions after the last record, durably: they take
    /// the positions `last + 1`, `last + 2`, …; all or nothing. Refused when
    /// the chain is broken, or after a write that failed.
    pub fn append(&mut self, actions: &[Action]) -> io::Result<()> {
        if self.broken.is_some() || self.failed {
            return Err(io::Error::other("the journal refuses writing"));
        }
        if actions.is_empty() {
            return Ok(());
        }
        let first = self.last() + 1;
        let full = self
            .open
            .as_ref()
            .is_none_or(|(_, len)| *len >= self.limit && *len > 0);
        if full {
            let file = OpenOptions::new()
                .read(true)
                .append(true)
                .create_new(true)
                .open(self.path(first))?;
            File::open(&self.dir)?.sync_all()?;
            self.segments.push(first);
            self.open = Some((file, 0));
        }
        let mut bytes = Vec::new();
        let mut previous = self.last.as_ref().map(|l| l.fingerprint.clone());
        let group = (first, first + actions.len() as u64 - 1);
        for (i, action) in actions.iter().enumerate() {
            let line = record::write(first + i as u64, previous.as_deref(), group, action);
            previous = Some(sha256(&line));
            bytes.extend_from_slice(&line);
            bytes.push(b'\n');
        }
        let Some((file, len)) = self.open.as_mut() else {
            return Err(io::Error::other("no open segment"));
        };
        let stored = file.write_all(&bytes).and_then(|()| file.sync_data());
        if let Err(e) = stored {
            self.failed = true;
            return Err(e);
        }
        *len += bytes.len() as u64;
        self.last = Some(Last {
            position: group.1,
            fingerprint: previous.unwrap_or_default(),
            group,
        });
        Ok(())
    }

    /// Reads every record from the first, checking the whole chain, and
    /// gives each to `each` in order of position.
    pub fn scan(&self, mut each: impl FnMut(Record)) -> Result<(), Fault> {
        self.read_from(1, |r| {
            each(r);
            true
        })
    }

    /// Reads the records from position `from`, in order, until `each`
    /// answers `false` or the last confirmed record is given. The segments
    /// wholly before `from` are checked as on start — their links —, every
    /// segment read is checked whole. A chain broken is reported once the
    /// records before the break are given.
    pub fn read_from(&self, from: u64, mut each: impl FnMut(Record) -> bool) -> Result<(), Fault> {
        let end = self.last();
        let mut last: Option<Last> = None;
        for (i, &first) in self.segments.iter().enumerate() {
            if last.as_ref().map_or(1, |l| l.position + 1) != first {
                let why = "the segment is not named by its first position";
                return Err(Fault::Broken(broken(first, 1, why)));
            }
            if first > end {
                break;
            }
            if self.segments.get(i + 1).is_some_and(|&next| next <= from) {
                last = Some(
                    self.check_closed(first, last.as_ref())?
                        .map_err(Fault::Broken)?,
                );
                continue;
            }
            let bytes = fs::read(self.path(first))?;
            for (n, (line, _)) in lines(&bytes).into_iter().enumerate() {
                let (r, l) = follow(last.as_ref(), line)
                    .map_err(|why| Fault::Broken(broken(first, n + 1, &why)))?;
                if r.position > end {
                    break;
                }
                last = Some(l);
                if r.position >= from && !each(r) {
                    return Ok(());
                }
            }
        }
        if let Some(b) = &self.broken {
            return Err(Fault::Broken(b.clone()));
        }
        if last.as_ref().is_some_and(|l| !l.closes()) {
            let at = self.segments.last().copied().unwrap_or(0);
            return Err(Fault::Broken(broken(at, 0, "the last group is not closed")));
        }
        Ok(())
    }
}

/// The first line of a file, without its line feed; `None` if it has none.
fn first_line(file: &mut File) -> io::Result<Option<Vec<u8>>> {
    file.seek(SeekFrom::Start(0))?;
    let mut out = Vec::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(None);
        }
        if let Some(i) = buf[..n].iter().position(|b| *b == b'\n') {
            out.extend_from_slice(&buf[..i]);
            return Ok(Some(out));
        }
        out.extend_from_slice(&buf[..n]);
    }
}

/// The last line of a file that ends with a line feed, without it; `None`
/// if the file is empty or does not end so.
fn last_line(file: &mut File) -> io::Result<Option<Vec<u8>>> {
    let len = file.metadata()?.len();
    let mut window: u64 = 64 * 1024;
    loop {
        let from = len.saturating_sub(window);
        file.seek(SeekFrom::Start(from))?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;
        if buf.last() != Some(&b'\n') {
            return Ok(None);
        }
        let body = &buf[..buf.len() - 1];
        if let Some(i) = body.iter().rposition(|b| *b == b'\n') {
            return Ok(Some(body[i + 1..].to_vec()));
        }
        if from == 0 {
            return Ok(Some(body.to_vec()));
        }
        window *= 2;
    }
}
