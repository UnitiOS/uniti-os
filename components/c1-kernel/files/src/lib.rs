//! **C1 — Kernel: the attachment store** (physical form, row 10): the
//! contents of files named as evidence, flat and labelled only by their
//! fingerprint, so a file never changes — a changed file is a new file
//! (D-34). Truth, kept with the organisation's data, apart from the facts.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c1-kernel/01-concept.md`,
//! "Files"; `04-doors.md`, door 7 (D-354, D-364); `05-physical-form.md`,
//! row 10 (D-306); the waiting room in `c6-doors-in.md`, point 6 (D-196).
//!
//! | In the organisation's folder | Holds |
//! |---|---|
//! | `attachments/<2 digits>/<64 digits>` | A file, named by its SHA-256 — the first two digits a folder of their own, so that no folder grows too large |
//! | `files.sqlite` | **The waiting room**: who uploaded each file, and when |
//!
//! **Holders** (D-306). A file is held by the actions that name it — known
//! from the journal, kept in the derived indexes — and, for the **waiting
//! time of 24 hours** after an upload, by its uploader. A file held by
//! neither is an orphan, never testimony, and is removed. A file an action
//! names is never removed.
//!
//! **A file is checked against its name whenever it is given** (F-30): one
//! changed on the disk is never handed out as the one an action named, and
//! the true one, uploaded again, takes its place.
//!
//! **Storing** writes the file under a temporary name, forces it to the
//! disk, notes the uploader, then gives it its name. A crash leaves at most
//! a temporary file, removed on opening, or a note with no file, which
//! expires.

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use kernel_form::{Fingerprint, Id};
use rusqlite::{Connection, OptionalExtension, params};
use shared::canonical::Hasher;

/// The waiting time of an upload, in seconds (D-196).
pub const WAITING: i64 = 24 * 3600;

const TEMPORARY: &str = "tmp";

/// Why the store failed.
#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Db(rusqlite::Error),
    /// The file on the disk is not the one its name says.
    Damaged(Fingerprint),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::Db(e) => write!(f, "the waiting room: {e}"),
            Error::Damaged(file) => write!(f, "the file {} was changed on the disk", file.as_str()),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Error {
        Error::Io(e)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Error {
        Error::Db(e)
    }
}

/// One organisation's attachment store.
#[derive(Debug)]
pub struct Files {
    dir: PathBuf,
    db: Connection,
}

impl Files {
    /// Opens the store: the files in `dir`, the waiting room at `db`, both
    /// made if they are not there. Temporary files a crash left are removed.
    pub fn open(dir: &Path, db: &Path) -> Result<Files, Error> {
        let tmp = dir.join(TEMPORARY);
        if tmp.exists() {
            fs::remove_dir_all(&tmp)?;
        }
        fs::create_dir_all(&tmp)?;
        sync_dir(dir)?;
        let db = Connection::open(db)?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "FULL")?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS waiting (
                 fingerprint TEXT NOT NULL,
                 uploader TEXT NOT NULL,
                 at INTEGER NOT NULL,
                 PRIMARY KEY (fingerprint, uploader)
             ) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS waiting_at ON waiting (at);",
        )?;
        Ok(Files {
            dir: dir.to_owned(),
            db,
        })
    }

    fn path(&self, f: &Fingerprint) -> PathBuf {
        let digits = f.as_str().trim_start_matches("sha256:");
        self.dir.join(&digits[..2]).join(digits)
    }

    /// Stores a file uploaded by `uploader` at `at` (seconds): gives its
    /// fingerprint, the same whether the store held it already or not, and
    /// notes the uploader in the waiting room — again, if they uploaded it
    /// before, from `at`.
    pub fn store(
        &self,
        mut content: impl Read,
        uploader: &Id,
        at: i64,
    ) -> Result<Fingerprint, Error> {
        static N: AtomicU64 = AtomicU64::new(0);
        let tmp = self.dir.join(TEMPORARY).join(format!(
            "{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = File::create(&tmp)?;
        let mut hasher = Hasher::new();
        let mut buf = vec![0u8; 256 * 1024];
        loop {
            let n = content.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n])?;
        }
        file.sync_all()?;
        drop(file);
        let fingerprint = Fingerprint::parse(&hasher.finish())
            .ok_or_else(|| io::Error::other("SHA-256 gave no fingerprint"))?;
        self.db.execute(
            "INSERT INTO waiting (fingerprint, uploader, at) VALUES (?1, ?2, ?3)
             ON CONFLICT (fingerprint, uploader) DO UPDATE SET at = max(at, excluded.at)",
            params![fingerprint.as_str(), uploader.as_str(), at],
        )?;
        let path = self.path(&fingerprint);
        let folder = path.parent().unwrap_or(&self.dir);
        if holds(&path, &fingerprint) {
            fs::remove_file(&tmp)?;
        } else {
            fs::create_dir_all(folder)?;
            fs::rename(&tmp, &path)?;
        }
        // Its name and its folder's reach the disk, also when they were there
        // already: an upload before this one may have failed just here.
        sync_dir(folder)?;
        sync_dir(&self.dir)?;
        Ok(fingerprint)
    }

    /// Whether the store holds a file of this name. Its content is checked
    /// when it is stored and when it is given, not here.
    pub fn has(&self, f: &Fingerprint) -> bool {
        self.path(f).is_file()
    }

    /// Whether `actor` uploaded the file within the waiting time before
    /// `at` — the proof that they hold it (D-196).
    pub fn held_for(&self, f: &Fingerprint, actor: &Id, at: i64) -> Result<bool, Error> {
        let uploaded: Option<i64> = self
            .db
            .prepare("SELECT at FROM waiting WHERE fingerprint = ?1 AND uploader = ?2")?
            .query_row(params![f.as_str(), actor.as_str()], |row| row.get(0))
            .optional()?;
        Ok(uploaded.is_some_and(|u| u <= at && at - u <= WAITING) && self.has(f))
    }

    /// The file whole, to be read; `None` if the store does not hold it.
    /// Read once here before it is given, so that one changed is refused.
    pub fn fetch(&self, f: &Fingerprint) -> Result<Option<File>, Error> {
        let mut file = match File::open(self.path(f)) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) if unreadable(&e) => return Err(Error::Damaged(f.clone())),
            Err(e) => return Err(e.into()),
        };
        match fingerprint_of(&mut file) {
            Ok(found) if found == f.as_str() => {}
            Ok(_) => return Err(Error::Damaged(f.clone())),
            Err(e) if unreadable(&e) => return Err(Error::Damaged(f.clone())),
            Err(e) => return Err(e.into()),
        }
        file.seek(SeekFrom::Start(0))?;
        Ok(Some(file))
    }

    /// Ends the waiting of every upload older than the waiting time at
    /// `now`, and removes each file then held by no one — `named` tells
    /// whether an action names it. Gives the files removed. A note goes only
    /// after its file: stopped half way, the rest is found the next time.
    pub fn remove_orphans(
        &self,
        now: i64,
        named: impl Fn(&Fingerprint) -> Result<bool, Error>,
    ) -> Result<Vec<Fingerprint>, Error> {
        let expired: Vec<String> = self
            .db
            .prepare("SELECT DISTINCT fingerprint FROM waiting WHERE at < ?1")?
            .query_map(params![now - WAITING], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        let mut removed = Vec::new();
        let mut waiting = self
            .db
            .prepare("SELECT EXISTS (SELECT 1 FROM waiting WHERE fingerprint = ?1 AND at >= ?2)")?;
        let mut end = self
            .db
            .prepare("DELETE FROM waiting WHERE fingerprint = ?1 AND at < ?2")?;
        for f in expired.iter().filter_map(|f| Fingerprint::parse(f)) {
            let still_waiting: bool =
                waiting.query_row(params![f.as_str(), now - WAITING], |row| row.get(0))?;
            if !still_waiting && !named(&f)? {
                match fs::remove_file(self.path(&f)) {
                    Ok(()) => removed.push(f.clone()),
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e.into()),
                }
            }
            end.execute(params![f.as_str(), now - WAITING])?;
        }
        Ok(removed)
    }
}

fn fingerprint_of(file: &mut File) -> io::Result<String> {
    let mut hasher = Hasher::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(hasher.finish());
        }
        hasher.update(&buf[..n]);
    }
}

/// Whether `path` is the file `f` names, unchanged, and on the disk. One that
/// cannot be read is not: the true one takes its place.
fn holds(path: &Path, f: &Fingerprint) -> bool {
    File::open(path).is_ok_and(|mut file| {
        fingerprint_of(&mut file).is_ok_and(|found| found == f.as_str()) && file.sync_all().is_ok()
    })
}

/// Whether the failure is of the file itself — a damaged disk (`EIO`), rights
/// taken away —, not of the moment, as too many files open.
fn unreadable(e: &io::Error) -> bool {
    const EIO: i32 = 5;
    e.raw_os_error() == Some(EIO) || e.kind() == io::ErrorKind::PermissionDenied
}

/// Forces the names in a folder to the disk: a file made or renamed in it
/// is otherwise not sure to be found after a crash.
#[cfg(unix)]
pub fn sync_dir(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}

#[cfg(not(unix))]
pub fn sync_dir(_: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> (PathBuf, Files) {
        let dir = std::env::temp_dir().join(format!("uniti-files-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let files = Files::open(&dir.join("attachments"), &dir.join("files.sqlite")).unwrap();
        (dir, files)
    }

    fn id(n: u64) -> Id {
        Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).unwrap()
    }

    const DAY: i64 = 24 * 3600;

    #[test]
    fn a_file_is_named_by_its_fingerprint_and_read_back() {
        let (_, files) = store("named");
        let f = files
            .store(&b"prescription scan"[..], &id(1), 1000)
            .unwrap();
        assert_eq!(f.as_str(), shared::canonical::sha256(b"prescription scan"));
        let again = files
            .store(&b"prescription scan"[..], &id(2), 1000)
            .unwrap();
        assert_eq!(f, again, "the same answer whether it existed or not");
        let mut text = String::new();
        files
            .fetch(&f)
            .unwrap()
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, "prescription scan");
    }

    #[test]
    fn a_file_changed_on_the_disk_is_refused_and_put_right_by_its_upload() {
        let (_, files) = store("changed");
        let f = files.store(&b"invoice 100"[..], &id(1), 1000).unwrap();
        fs::write(files.path(&f), b"invoice 900").unwrap();
        assert!(matches!(files.fetch(&f), Err(Error::Damaged(d)) if d == f));
        assert_eq!(files.store(&b"invoice 100"[..], &id(2), 1000).unwrap(), f);
        let mut text = String::new();
        let mut back = files.fetch(&f).unwrap().unwrap();
        back.read_to_string(&mut text).unwrap();
        assert_eq!(text, "invoice 100");
    }

    #[cfg(unix)]
    #[test]
    fn a_file_that_cannot_be_read_is_damaged_and_put_right_by_its_upload() {
        use std::os::unix::fs::PermissionsExt;
        let (_, files) = store("unreadable");
        let f = files.store(&b"invoice"[..], &id(1), 1000).unwrap();
        fs::set_permissions(files.path(&f), fs::Permissions::from_mode(0o0)).unwrap();
        assert!(matches!(files.fetch(&f), Err(Error::Damaged(_))));
        files.store(&b"invoice"[..], &id(1), 1000).unwrap();
        assert!(files.fetch(&f).unwrap().is_some());
    }

    #[test]
    fn only_its_uploader_holds_it_and_only_for_the_waiting_time() {
        let (_, files) = store("held");
        let f = files.store(&b"invoice"[..], &id(1), 1000).unwrap();
        assert!(files.held_for(&f, &id(1), 1000 + DAY).unwrap());
        assert!(!files.held_for(&f, &id(1), 1001 + DAY).unwrap());
        assert!(!files.held_for(&f, &id(2), 1000).unwrap());
        assert!(!files.held_for(&f, &id(1), 999).unwrap());
    }

    #[test]
    fn an_orphan_is_removed_and_a_file_named_is_kept() {
        let (_, files) = store("orphans");
        let orphan = files.store(&b"never attached"[..], &id(1), 0).unwrap();
        let named = files.store(&b"attached"[..], &id(1), 0).unwrap();
        let fresh = files.store(&b"just now"[..], &id(1), DAY).unwrap();
        let is_named = |f: &Fingerprint| Ok(*f == named);
        assert!(files.remove_orphans(DAY, is_named).unwrap().is_empty());
        let removed = files.remove_orphans(DAY + 1, is_named).unwrap();
        assert_eq!(removed, std::slice::from_ref(&orphan));
        assert!(!files.has(&orphan) && files.has(&named) && files.has(&fresh));
    }

    #[test]
    fn an_orphan_is_found_again_when_removing_was_stopped() {
        let (_, files) = store("stopped");
        let orphan = files.store(&b"never attached"[..], &id(1), 0).unwrap();
        let stopped = files.remove_orphans(DAY + 1, |_| Err(io::Error::other("stopped").into()));
        assert!(stopped.is_err() && files.has(&orphan));
        assert_eq!(
            files.remove_orphans(DAY + 1, |_| Ok(false)).unwrap(),
            [orphan]
        );
    }
}
