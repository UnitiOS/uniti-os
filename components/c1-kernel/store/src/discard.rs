//! **Door 9 — discarding an example's kernel** (D-40, D-88): it holds no
//! testimony, and is thrown away once its example is run.
//!
//! **Never another's.** A kernel's kind is written at its birth and never
//! changes; a kernel of any other kind is refused before anything is touched.
//! And it is the kernel held that goes, never what its path leads to by then:
//! the folder is opened once, it must hold the very lock file this kernel
//! holds, and everything in it is removed through that opened folder. A
//! folder put in its place meanwhile is not reached.
//! *Narrower than the specification*, whose door 9 discards a test or a
//! scenario kernel too: that comes with them, and with who may ask it.
//!
//! *Stated openly:* the folder itself, empty by then, can be removed by its
//! path alone; an empty folder put there in that moment would go instead of
//! it.

use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::{
    ATTACHMENTS, BESIDE, Error, FILES, INDEX, JOURNAL, Kernel, Kind, LOCK, NOTE, REJECTED,
    REJECTIONS, ROOM_TRIED, VALUES, is_at,
};

/// Why a kernel was not discarded.
#[derive(Debug)]
pub struct NotDiscarded {
    /// As it was, still open, where it was refused; none where the disk
    /// failed on the way.
    pub kernel: Option<Box<Kernel>>,
    pub why: Error,
}

impl From<std::io::Error> for NotDiscarded {
    fn from(e: std::io::Error) -> NotDiscarded {
        NotDiscarded {
            kernel: None,
            why: Error::Io(e),
        }
    }
}

impl Kernel {
    /// Removes what is the kernel's own, and its folder if nothing else is in
    /// it. Where it is refused, nothing was touched and it is handed back.
    ///
    /// **Its kind goes last**: cut off before that, what is left still says
    /// that it is an example's, and is opened and discarded again. Cut off
    /// after it, what is left is the lock file, or the empty folder: no
    /// kernel, and a place free for a birth.
    pub fn discard(self) -> Result<(), NotDiscarded> {
        let opened = match self.opened() {
            Ok(opened) => opened,
            Err(why) => {
                return Err(NotDiscarded {
                    kernel: Some(Box::new(self)),
                    why,
                });
            }
        };
        self.remove(&opened)?;
        Ok(())
    }

    /// Its folder, if it may be discarded and is still its own.
    fn opened(&self) -> Result<Opened, Error> {
        if self.kind != Kind::Example {
            return Err(Error::NotAnExample(self.kind));
        }
        // A link would be left, and what it leads to emptied.
        if self.folder.is_symlink() {
            return Err(Error::AnotherFolder);
        }
        let opened = match Opened::of(&self.folder) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(Error::AnotherFolder),
            opened => opened?,
        };
        match is_at(&self._lock, &opened.at(LOCK))? {
            true => Ok(opened),
            false => Err(Error::AnotherFolder),
        }
    }

    fn remove(self, opened: &Opened) -> std::io::Result<()> {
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
            gone(fs::remove_dir_all(opened.at(name)))?;
        }
        for name in [NOTE, ROOM_TRIED] {
            gone(fs::remove_file(opened.at(name)))?;
        }
        for name in [INDEX, FILES, REJECTED, VALUES] {
            for beside in BESIDE {
                gone(fs::remove_file(opened.at(&format!("{name}{beside}"))))?;
            }
            gone(fs::remove_file(opened.at(name)))?;
        }
        gone(fs::remove_file(opened.at(LOCK)))?;
        drop(held);
        remove_if_empty(&folder)
    }
}

/// A folder opened once: what is reached through it is in that very folder,
/// whatever its path leads to by then.
pub(crate) struct Opened {
    #[cfg_attr(not(target_os = "linux"), expect(dead_code))]
    folder: File,
}

#[cfg(target_os = "linux")]
impl Opened {
    pub(crate) fn of(folder: &Path) -> std::io::Result<Opened> {
        let folder = File::open(folder)?;
        Ok(Opened { folder })
    }

    /// The system names every opened folder here, and follows the name to the
    /// folder itself, not to its path.
    pub(crate) fn at(&self, name: &str) -> PathBuf {
        use std::os::fd::AsRawFd;
        PathBuf::from(format!("/proc/self/fd/{}", self.folder.as_raw_fd())).join(name)
    }
}

/// Elsewhere there is no such name, and no kernel is discarded.
#[cfg(not(target_os = "linux"))]
impl Opened {
    pub(crate) fn of(_: &Path) -> std::io::Result<Opened> {
        Err(ErrorKind::Unsupported.into())
    }

    pub(crate) fn at(&self, name: &str) -> PathBuf {
        name.into()
    }
}

/// Removed, or not there.
fn gone(removed: std::io::Result<()>) -> std::io::Result<()> {
    match removed {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

fn remove_if_empty(folder: &Path) -> std::io::Result<()> {
    match fs::remove_dir(folder) {
        Err(e) if e.kind() == ErrorKind::DirectoryNotEmpty => Ok(()),
        removed => gone(removed),
    }
}
