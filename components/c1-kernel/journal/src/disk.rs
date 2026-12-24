//! The journal on disk (D-153, F-2): a folder of **segments**, each a file of
//! records, named by the position of its first record — `000000000001.journal`.
//! Only the last segment is open; a segment that reaches the limit is closed
//! when the next group begins, and never changed again.
//!
//! **Durable storing.** A group is written at once and forced to the disk
//! before it is confirmed — one wait per group (the guide's path 1). If that
//! fails, what was written is cut again, and the group is **not stored**; if
//! the cut cannot be forced either, whether it is stored is **not known**,
//! until the journal is opened again ([`Failed`]; F-30).
//!
//! **Opening** checks what physical form row 2 asks on start (D-243): the
//! open segment, every record, and the links between segments — each closed
//! segment's first and last records. What a crash leaves past the last
//! confirmed group — a line cut short, or whole records of a group not
//! closed — was never confirmed, so it is cut. The last group kept is
//! **written again as it is and forced to the disk** before anyone rests on
//! it: a program stopped between writing and forcing, or a disk that failed
//! while forcing, leaves a group whole that a power cut could still take
//! (F-30). **Anything else that does not hold is a broken chain**, a segment
//! gone or that the disk cannot read included: the journal stays readable
//! and refuses every write (D-238); a person decides. Reading every segment
//! again, the whole chain, is [`Journal::scan`].
//!
//! **A record is given only once it is proved** (F-30): by the link of the
//! next, or, the last of all, by its fingerprint kept in memory. Past a break
//! found on opening nothing proves the record before it, so it is not given.
//! *Stated openly:* opening a sound chain, the very last record is taken as
//! it is found.
//!
//! **A journal that ends too early is a broken chain too** (F-15): the caller
//! says which position it knows was confirmed — from the value store and the
//! indexes —, and a journal that ends before it was lost, cut, or replaced
//! by an older copy. Nothing is cut then.
//!
//! *Stated openly:* the last record is linked to by none, so a change to it
//! alone that leaves it readable is found only against a copy — the standby,
//! a backup, an export (D-154, D-58).

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use kernel_form::Action;
use shared::canonical::sha256;

use crate::record::{self, Content, Record};

/// A segment is closed once it holds this many bytes (F-2): reading a full
/// open segment on start takes about a second (F-15).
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

/// Why a group was not stored.
#[derive(Debug)]
pub enum Failed {
    /// Nothing of it is in the journal, which goes on.
    NotStored(io::Error),
    /// It may be in the journal whole: opening it again tells, and nothing
    /// more is written until then.
    Unknown(io::Error),
    /// The open segment is gone, or is not as it was left: nothing of the
    /// group was written.
    Broken(Broken),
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

/// One organisation's journal: of its actions, or of those rejected.
#[derive(Debug)]
pub struct Journal<C = Action> {
    content: PhantomData<C>,
    dir: PathBuf,
    limit: u64,
    /// The first position of every segment, in order.
    segments: Vec<u64>,
    /// The open segment and its length.
    open: Option<(File, u64)>,
    last: Option<Last>,
    broken: Option<Broken>,
    /// A write failed half way, or the open segment is not as it was left:
    /// nothing more until the journal is opened again, which cuts what was
    /// not confirmed, or finds the break.
    failed: bool,
    /// For tests: how many of the next times the disk is forced fail.
    #[cfg(test)]
    pub(crate) failing: u32,
}

/// What a failure of reading a segment means: that the segment is gone, or
/// that the disk cannot read it, is a chain that does not pass its check; a
/// failure of the moment, as too many files open, is not.
fn reading(segment: u64, e: io::Error) -> Fault {
    if e.kind() == io::ErrorKind::NotFound {
        Fault::Broken(broken(segment, 0, "the segment is gone"))
    } else if shared::failure::of_the_moment(&e) {
        Fault::Io(e)
    } else {
        let why = format!("the disk cannot read the segment: {e}");
        Fault::Broken(broken(segment, 0, &why))
    }
}

/// Whether the open segment is no longer the file its name leads to, or not
/// as long as it was left.
#[cfg(unix)]
fn changed(path: &Path, file: &File, len: u64) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let held = file.metadata()?;
    let named = match fs::metadata(path) {
        Ok(named) => named,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(e) => return Err(e),
    };
    Ok((named.dev(), named.ino()) != (held.dev(), held.ino()) || held.len() != len)
}

#[cfg(not(unix))]
fn changed(_: &Path, file: &File, len: u64) -> io::Result<bool> {
    Ok(file.metadata()?.len() != len)
}

/// Forces the names in the journal's folder to the disk.
fn force_names(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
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

/// A record read on its own, not followed from the one before it: the place
/// a reading starts from.
fn alone<C: Content>(line: &[u8]) -> Result<Last, String> {
    let r = record::read::<C>(line).map_err(str::to_owned)?;
    Ok(Last {
        position: r.position,
        fingerprint: sha256(line),
        group: r.group,
    })
}

/// The chain as it is followed: each record checked against the last.
fn follow<C: Content>(last: Option<&Last>, line: &[u8]) -> Result<(Record<C>, Last), String> {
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

impl<C: Content> Journal<C> {
    /// Opens the journal in `dir`, made if it is not there. `known` is the
    /// last position the caller knows was confirmed, 0 if none: a journal
    /// that ends before it is broken.
    pub fn open(dir: &Path, known: u64) -> io::Result<Journal<C>> {
        Journal::open_with_limit(dir, known, SEGMENT_LIMIT)
    }

    /// As [`Journal::open`], with another limit of a segment (for tests).
    pub fn open_with_limit(dir: &Path, known: u64, limit: u64) -> io::Result<Journal<C>> {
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
            content: PhantomData,
            dir: dir.to_owned(),
            limit,
            segments,
            open: None,
            last: None,
            broken: None,
            failed: false,
            #[cfg(test)]
            failing: 0,
        };
        match j.check_on_start(known) {
            Ok(()) => {}
            Err(Fault::Broken(b)) => j.broken = Some(b),
            Err(Fault::Io(e)) => return Err(e),
        }
        Ok(j)
    }

    fn path(&self, first: u64) -> PathBuf {
        self.dir.join(name(first))
    }

    /// The closed segments' links, then the open segment whole.
    fn check_on_start(&mut self, known: u64) -> Result<(), Fault> {
        let ends_early = |last: u64| {
            format!("the journal ends at position {last}, and position {known} was confirmed")
        };
        let Some((&open, closed)) = self.segments.split_last() else {
            if known > 0 {
                return Err(Fault::Broken(broken(1, 0, &ends_early(0))));
            }
            return Ok(());
        };
        let mut last: Option<Last> = None;
        // On a break, the last record is the last confirmed before it: the
        // journal stays readable up to there.
        for &first in closed {
            match self.check_closed(first, last.as_ref()) {
                Ok(l) => last = Some(l),
                Err(f) => {
                    self.last = last;
                    return Err(f);
                }
            }
        }
        let path = self.path(open);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) => {
                self.last = last;
                return Err(reading(open, e));
            }
        };
        if last.as_ref().map_or(1, |l| l.position + 1) != open {
            self.last = last;
            let why = "the segment is not named by its first position";
            return Err(Fault::Broken(broken(open, 1, why)));
        }
        // The confirmed part: the records that follow the chain, up to the
        // last one that closes a group. A crash leaves past it only a line
        // cut short, or whole records of a group not closed — a group is
        // written at once, and a file grows only by what reached the disk.
        // A whole line that does not follow is damage: the chain is broken.
        let mut confirmed = (0, last.clone());
        let mut group_at = 0;
        for (n, (line, end)) in lines(&bytes).into_iter().enumerate() {
            match follow::<C>(last.as_ref(), line) {
                Ok((_, l)) => {
                    if l.closes() {
                        group_at = confirmed.0;
                        confirmed = (end, Some(l.clone()));
                    }
                    last = Some(l);
                }
                Err(why) => {
                    self.last = confirmed.1;
                    return Err(Fault::Broken(broken(open, n + 1, &why)));
                }
            }
        }
        let end = confirmed.1.as_ref().map_or(0, |l| l.position);
        if end < known {
            self.last = confirmed.1;
            return Err(Fault::Broken(broken(open, 0, &ends_early(end))));
        }
        let file = OpenOptions::new().read(true).append(true).open(&path)?;
        if confirmed.0 < bytes.len() {
            // Never confirmed: cut.
            file.set_len(confirmed.0 as u64)?;
        }
        // The last group may have been written and not forced; or forcing it
        // failed, and the system, asked again, would write nothing. So the
        // same bytes are written once more where they are.
        let mut again = OpenOptions::new().write(true).open(&path)?;
        again.seek(SeekFrom::Start(group_at as u64))?;
        again.write_all(&bytes[group_at..confirmed.0])?;
        again.sync_all()?;
        force_names(&self.dir)?;
        self.last = confirmed.1;
        self.open = Some((file, confirmed.0 as u64));
        Ok(())
    }

    /// A closed segment: its first record links to the last before it, and
    /// its last record closes a group.
    fn check_closed(&self, first: u64, before: Option<&Last>) -> Result<Last, Fault> {
        let fault = |line, why: &str| Fault::Broken(broken(first, line, why));
        let ends = || -> io::Result<_> {
            let mut file = File::open(self.path(first))?;
            Ok((first_line(&mut file)?, last_line(&mut file)?))
        };
        let (Some(head), Some(tail)) = ends().map_err(|e| reading(first, e))? else {
            return Err(fault(1, "a closed segment ends with a whole record"));
        };
        follow::<C>(before, &head).map_err(|why| fault(1, &why))?;
        let last = alone::<C>(&tail).map_err(|why| fault(0, &why))?;
        if !last.closes() || last.position < first {
            return Err(fault(0, "a closed segment ends with a group closed"));
        }
        Ok(last)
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

    /// Opened again where its chain was found broken before (F-59): as if
    /// opening had found it, whatever it finds, so that the last record,
    /// proved by nothing, is not given.
    pub fn distrust(&mut self, b: Broken) {
        self.broken.get_or_insert(b);
    }

    /// Stores a group of actions, or of those rejected, after the last record, durably: they take
    /// the positions `last + 1`, `last + 2`, …; all or nothing. Refused when
    /// the chain is broken, or after a write whose outcome is not known.
    pub fn append(&mut self, actions: &[C]) -> Result<(), Failed> {
        if self.broken.is_some() || self.failed {
            let why = io::Error::other("the journal refuses writing");
            return Err(Failed::NotStored(why));
        }
        if actions.is_empty() {
            return Ok(());
        }
        if let (Some((file, len)), Some(&at)) = (&self.open, self.segments.last())
            && changed(&self.path(at), file, *len).map_err(Failed::NotStored)?
        {
            // What is in memory of the last record still proves it.
            self.failed = true;
            let why = "the open segment is gone, or not as it was left";
            return Err(Failed::Broken(broken(at, 0, why)));
        }
        let first = self.last() + 1;
        let full = self
            .open
            .as_ref()
            .is_none_or(|(_, len)| *len >= self.limit && *len > 0);
        if full {
            let path = self.path(first);
            let file = OpenOptions::new()
                .read(true)
                .append(true)
                .create_new(true)
                .open(&path)
                .map_err(Failed::NotStored)?;
            if let Err(e) = force_names(&self.dir) {
                // Empty, it holds nothing; left, it would stop the next group.
                return Err(match fs::remove_file(&path) {
                    Ok(()) => Failed::NotStored(e),
                    Err(_) => {
                        self.failed = true;
                        Failed::Unknown(e)
                    }
                });
            }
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
        if let Err(e) = self.write(&bytes) {
            return Err(match self.cut() {
                Ok(()) => Failed::NotStored(e),
                Err(_) => {
                    self.failed = true;
                    Failed::Unknown(e)
                }
            });
        }
        if let Some((_, len)) = self.open.as_mut() {
            *len += bytes.len() as u64;
        }
        self.last = Some(Last {
            position: group.1,
            fingerprint: previous.unwrap_or_default(),
            group,
        });
        Ok(())
    }

    /// Writes past the open segment's confirmed part, and forces it.
    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        let Some((file, _)) = self.open.as_mut() else {
            return Err(io::Error::other("no open segment"));
        };
        file.write_all(bytes)?;
        self.force()
    }

    /// Cuts the open segment back to its confirmed part, and forces that.
    fn cut(&mut self) -> io::Result<()> {
        if let Some((file, len)) = self.open.as_ref() {
            file.set_len(*len)?;
        }
        self.force()
    }

    fn force(&mut self) -> io::Result<()> {
        #[cfg(test)]
        if self.failing > 0 {
            self.failing -= 1;
            return Err(io::Error::other("the disk does not answer"));
        }
        match self.open.as_ref() {
            Some((file, _)) => file.sync_all(),
            None => Ok(()),
        }
    }

    /// Reads every record from the first, checking the whole chain, and
    /// gives each to `each` in order of position.
    pub fn scan(&self, mut each: impl FnMut(Record<C>)) -> Result<(), Fault> {
        self.read_from(1, |r| {
            each(r);
            true
        })
    }

    /// Reads the records from position `from`, in order, until `each`
    /// answers `false` or the last confirmed record is given. It starts at
    /// the record before `from`, found by its place in its segment, checks
    /// every record against the one before, and gives each once the next
    /// proves it; what lies earlier is checked on opening and by
    /// [`Journal::scan`]. A chain broken is reported once the records before
    /// the break are given.
    pub fn read_from(
        &self,
        from: u64,
        mut each: impl FnMut(Record<C>) -> bool,
    ) -> Result<(), Fault> {
        let end = self.last();
        let from = from.max(1);
        let start = self.segments.partition_point(|&first| first <= from);
        let start = start.saturating_sub(1);
        let mut last = match start.checked_sub(1).and_then(|i| self.segments.get(i)) {
            Some(&before) => Some(self.last_of(before).map_err(|f| self.known(f))?),
            None => None,
        };
        // Read, and not yet proved by what follows it.
        let mut waiting: Option<Record<C>> = None;
        for (i, &first) in self.segments.iter().enumerate().skip(start) {
            if first > end {
                break;
            }
            if last.as_ref().map_or(1, |l| l.position + 1) != first {
                let why = "the segment is not named by its first position";
                return Err(self.known(Fault::Broken(broken(first, 1, why))));
            }
            let unread = |e| self.known(reading(first, e));
            let mut file = File::open(self.path(first)).map_err(unread)?;
            // Within the first segment, straight to the record before `from`.
            let at = if i == start && from > first {
                place_before::<C>(&mut file, from - 1).map_err(unread)?
            } else {
                0
            };
            file.seek(SeekFrom::Start(at)).map_err(unread)?;
            let mut reader = BufReader::with_capacity(1 << 16, file);
            let mut line = Vec::new();
            let (mut n, mut jumped) = (0, at > 0);
            loop {
                line.clear();
                reader.read_until(b'\n', &mut line).map_err(unread)?;
                if line.pop() != Some(b'\n') {
                    break;
                }
                n += 1;
                let fault = |why: &str| {
                    // Past a jump the line's number is not known.
                    let line = if at > 0 { 0 } else { n };
                    self.known(Fault::Broken(broken(first, line, why)))
                };
                if jumped {
                    jumped = false;
                    last = Some(alone::<C>(&line).map_err(|why| fault(&why))?);
                    continue;
                }
                let (r, l) = follow(last.as_ref(), &line).map_err(|why| fault(&why))?;
                if let Some(proved) = waiting.take()
                    && !each(proved)
                {
                    return Ok(());
                }
                if r.position > end {
                    break;
                }
                last = Some(l);
                if r.position >= from {
                    waiting = Some(r);
                }
            }
        }
        let at = self.segments.last().copied().unwrap_or(1);
        let fault = |why| Err(self.known(Fault::Broken(broken(at, 0, why))));
        if from <= end {
            let held = self.last.as_ref().map(|l| l.fingerprint.as_str());
            match &last {
                Some(l) if l.position == end => {
                    if Some(l.fingerprint.as_str()) != held {
                        return fault("the last record is not the one written");
                    }
                }
                _ => return fault("the journal ends too early"),
            }
        }
        // Past a break found on opening, the fingerprint in memory is of the
        // record as it was found: it proves nothing.
        if let Some(b) = &self.broken {
            return Err(Fault::Broken(b.clone()));
        }
        if let Some(proved) = waiting {
            each(proved);
        }
        Ok(())
    }

    /// Gives every record that can be read, whatever the chain says of it:
    /// what cannot be read is passed over. Never the truth — it tells, past
    /// a break, what is better withheld. Gives how far the segments seem to
    /// reach, the lines that cannot be read counted.
    pub fn readable(&self, mut each: impl FnMut(Record<C>)) -> u64 {
        let mut reach = 0;
        for &first in &self.segments {
            let bytes = fs::read(self.path(first)).unwrap_or_default();
            let lines = lines(&bytes);
            reach = reach.max(first.saturating_add(lines.len() as u64).saturating_sub(1));
            for (line, _) in lines {
                if let Ok(r) = record::read(line) {
                    reach = reach.max(r.position);
                    each(r);
                }
            }
        }
        reach
    }

    /// The break found on opening, if any, is the one reported.
    fn known(&self, f: Fault) -> Fault {
        match (f, &self.broken) {
            (Fault::Broken(_), Some(b)) => Fault::Broken(b.clone()),
            (f, _) => f,
        }
    }

    /// The last record of a closed segment.
    fn last_of(&self, first: u64) -> Result<Last, Fault> {
        let tail = File::open(self.path(first)).and_then(|mut file| last_line(&mut file));
        tail.map_err(|e| reading(first, e))?
            .ok_or_else(|| "a closed segment ends with a whole record".to_owned())
            .and_then(|line| alone::<C>(&line))
            .map_err(|why| Fault::Broken(broken(first, 0, &why)))
    }
}

/// Where the line of position `position`, or one before it, starts in a
/// segment: halved until little is left to read. A line that cannot be read
/// gives 0, the segment's start, so that reading meets the damage itself.
fn place_before<C: Content>(file: &mut File, position: u64) -> io::Result<u64> {
    const LEFT: u64 = 64 * 1024;
    let mut low = 0;
    let mut high = file.metadata()?.len();
    while high - low > LEFT {
        let middle = low + (high - low) / 2;
        // The first line that starts past the middle.
        file.seek(SeekFrom::Start(middle))?;
        let mut reader = BufReader::with_capacity(1 << 13, &mut *file);
        let skipped = reader.read_until(b'\n', &mut Vec::new())?;
        let start = middle + skipped as u64;
        if start >= high {
            high = middle;
            continue;
        }
        let mut line = Vec::new();
        reader.read_until(b'\n', &mut line)?;
        if line.pop() != Some(b'\n') {
            high = middle;
            continue;
        }
        match record::read::<C>(&line) {
            Ok(r) if r.position <= position => low = start,
            Ok(_) => high = middle,
            Err(_) => return Ok(0),
        }
    }
    Ok(low)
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
