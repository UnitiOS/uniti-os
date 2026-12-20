//! **The record of releases** (D-179, D-185, D-186): which personal values
//! of whom were shown to whom, and when — never the values. It is not
//! facts, and is written before the answer leaves.
//!
//! One file in the organisation's folder, beside its kernel, open once at a
//! time, and only added to: one line a
//! request, the canonical writing of one object (F-42) —
//! `{"at": …, "format": "1", "read": [{"entity": …, "properties": […]}],
//! "reader": …, "used": […]}`. `used`, as `read` and only where there are
//! any: the personal values of others that what was shown was computed from.
//!
//! *Not yet:* reading it (stage 8); one writing to the disk for several
//! requests at once.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use kernel::{Id, Kernel, Time, door_13};
use shared::json::Json;

const NAME: &str = "releases.jsonl";

/// Properties, by the entity they are of.
type Of = BTreeMap<Id, BTreeSet<String>>;

#[derive(Debug)]
pub struct Releases {
    /// Whose releases: those of the kernel kept there.
    folder: PathBuf,
    /// Locked until it is dropped.
    file: File,
    /// Where the next line goes: all before it is whole, and on the disk.
    end: u64,
}

impl Releases {
    /// The record of this kernel's organisation, made if it is not there. A
    /// last line cut short by a crash is taken away: its answer never left.
    /// Opened twice, one would write over the other: the second is refused.
    pub fn open(kernel: &Kernel) -> io::Result<Releases> {
        Releases::open_in(door_13::state(kernel).folder)
    }

    /// Whether it is the record of this kernel: what another organisation
    /// shows is never written here.
    pub fn is_of(&self, kernel: &Kernel) -> bool {
        self.folder == door_13::state(kernel).folder
    }

    fn open_in(folder: PathBuf) -> io::Result<Releases> {
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        let mut file = options.open(folder.join(NAME))?;
        file.try_lock()?;
        sync_dir(&folder)?;
        let end = whole(&mut file)?;
        if file.metadata()?.len() != end {
            file.set_len(end)?;
            file.sync_all()?;
        }
        Ok(Releases { folder, file, end })
    }

    /// On the disk when it returns; on an error nothing may leave.
    pub fn write(&mut self, at: &Time, reader: &Id, read: &Of, used: &Of) -> io::Result<()> {
        let text = |s: &str| Json::Text(s.to_owned());
        let one = |(entity, properties): (&Id, &BTreeSet<String>)| {
            let properties = properties.iter().map(|p| text(p)).collect();
            Json::Object(vec![
                ("entity".into(), text(entity.as_str())),
                ("properties".into(), Json::List(properties)),
            ])
        };
        let all = |of: &Of| Json::List(of.iter().map(one).collect());
        let mut line = vec![
            ("at".into(), text(at.as_str())),
            ("format".into(), text("1")),
            ("read".into(), all(read)),
            ("reader".into(), text(reader.as_str())),
        ];
        if !used.is_empty() {
            line.push(("used".into(), all(used)));
        }
        let mut line = shared::canonical::canonical(&Json::Object(line));
        line.push(b'\n');
        // Over what a writing that failed may have left.
        self.file.set_len(self.end)?;
        self.file.seek(SeekFrom::Start(self.end))?;
        self.file.write_all(&line)?;
        self.file.sync_data()?;
        self.end += line.len() as u64;
        Ok(())
    }
}

/// That the file itself is in its folder after a crash.
#[cfg(unix)]
fn sync_dir(folder: &Path) -> io::Result<()> {
    File::open(folder)?.sync_all()
}

#[cfg(not(unix))]
fn sync_dir(_: &Path) -> io::Result<()> {
    Ok(())
}

/// How far the file is whole lines.
fn whole(file: &mut File) -> io::Result<u64> {
    const PART: u64 = 1 << 16;
    let mut end = file.metadata()?.len();
    while end > 0 {
        let from = end.saturating_sub(PART);
        let mut part = Vec::new();
        file.seek(SeekFrom::Start(from))?;
        Read::by_ref(file).take(end - from).read_to_end(&mut part)?;
        if let Some(n) = part.iter().rposition(|b| *b == b'\n') {
            return Ok(from + n as u64 + 1);
        }
        end = from;
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_cut_short_is_taken_away() {
        let name = format!("uniti-releases-{}", std::process::id());
        let at = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("a folder");
        let id = Id::parse("00000000-0000-4000-8000-000000000001").expect("an identifier");
        let time = Time::parse("2026-12-20T09:00:00+07:00").expect("a time");
        let read = || std::fs::read(at.join(NAME)).expect("read");
        let open = || Releases::open_in(at.clone());
        let mut r = open().expect("opened");
        assert!(open().is_err(), "open once at a time");
        let of = Of::from([(id.clone(), ["a/b/c".to_owned()].into())]);
        let none = Of::new();
        r.write(&time, &id, &of, &none).expect("one");
        drop(r);
        let whole = read();
        let mut cut = whole.clone();
        cut.extend(&whole[..20]);
        std::fs::write(at.join(NAME), &cut).expect("cut");
        let mut r = open().expect("opened again");
        assert_eq!(read(), whole);
        r.write(&time, &id, &of, &none).expect("two");
        assert_eq!(read(), whole.repeat(2));
        let _ = std::fs::remove_dir_all(&at);
    }
}
