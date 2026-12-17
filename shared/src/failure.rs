//! What a failure of reading a file says about the file.

use std::io::{Error, ErrorKind};

/// Whether a failure is of the moment — interrupted, no memory, too many
/// files open — and says nothing of what was to be read. Any other is taken
/// as the disk, or the file on it, being damaged: the kinds a damaged disk
/// answers with are many, and not all have a name.
pub fn of_the_moment(e: &Error) -> bool {
    // ENFILE and EMFILE: too many files open, in the system, in the program.
    matches!(e.raw_os_error(), Some(23 | 24))
        || matches!(
            e.kind(),
            ErrorKind::Interrupted | ErrorKind::WouldBlock | ErrorKind::OutOfMemory
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_disk_is_not_of_the_moment() {
        // EINTR, EAGAIN, ENOMEM, ENFILE, EMFILE.
        for code in [4, 11, 12, 23, 24] {
            assert!(of_the_moment(&Error::from_raw_os_error(code)), "{code}");
        }
        // EIO, ENXIO, EACCES, EBADMSG, EUCLEAN, EREMOTEIO.
        for code in [5, 6, 13, 74, 117, 121] {
            assert!(!of_the_moment(&Error::from_raw_os_error(code)), "{code}");
        }
    }
}
