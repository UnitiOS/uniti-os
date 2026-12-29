//! **Door 9 — discarding an example's kernel** (D-40, D-88): it holds no
//! testimony, and is thrown away once its example is run.
//!
//! **Never another's.** A kernel's kind is written at its birth and never
//! changes; a kernel of any other kind is refused before anything is touched.
//! *Narrower than the specification*, whose door 9 discards a test or a
//! scenario kernel too: that comes with them, and with who may ask it.

use std::io::ErrorKind;
use std::path::Path;

use crate::writing::NOTE;
use crate::{
    ATTACHMENTS, Error, FILES, INDEX, JOURNAL, Kernel, Kind, LOCK, REJECTED, REJECTIONS,
    ROOM_TRIED, VALUES,
};

/// What SQLite may keep beside a file of its own.
const BESIDE: [&str; 4] = ["", "-wal", "-shm", "-journal"];

impl Kernel {
    /// Removes what is the kernel's own, and its folder if nothing else is in
    /// it. The kernel is closed, also where it is refused.
    ///
    /// **Its kind goes last**: cut off half way, what is left still says that
    /// it is an example's, and is opened and discarded again.
    pub fn discard(self) -> Result<(), Error> {
        if self.kind != Kind::Example {
            return Err(Error::NotAnExample(self.kind));
        }
        let Kernel {
            folder,
            journal,
            values,
            index,
            files,
            rejections,
            _lock: held,
            ..
        } = self;
        // Nothing of it is open when it goes, but the lock: no other program
        // takes the folder meanwhile.
        drop((journal, values, index, files, rejections));
        for name in [JOURNAL, REJECTIONS, ATTACHMENTS] {
            gone(std::fs::remove_dir_all(folder.join(name)))?;
        }
        for name in [INDEX, FILES, REJECTED, VALUES] {
            for beside in BESIDE {
                gone(std::fs::remove_file(folder.join(format!("{name}{beside}"))))?;
            }
        }
        for name in [NOTE, ROOM_TRIED, LOCK] {
            gone(std::fs::remove_file(folder.join(name)))?;
        }
        drop(held);
        remove_if_empty(&folder)
    }
}

/// Removed, or not there.
fn gone(removed: std::io::Result<()>) -> Result<(), Error> {
    match removed {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(Error::Io(e)),
        _ => Ok(()),
    }
}

fn remove_if_empty(folder: &Path) -> Result<(), Error> {
    match std::fs::remove_dir(folder) {
        Err(e) if e.kind() == ErrorKind::DirectoryNotEmpty => Ok(()),
        removed => gone(removed),
    }
}
