//! New identifiers (D-369): UUID version 4, of random bits from the
//! operating system. Nothing is computed here, and no library is needed.

use std::fs::File;
use std::io::{self, Read};

use kernel::Id;

/// Where Linux gives random bytes fit for keys.
const SOURCE: &str = "/dev/urandom";

pub struct Ids(File);

impl Ids {
    pub fn open() -> io::Result<Ids> {
        File::open(SOURCE).map(Ids)
    }

    pub fn fresh(&mut self) -> io::Result<Id> {
        let mut b = [0_u8; 16];
        self.0.read_exact(&mut b)?;
        // RFC 9562: the version, and the variant.
        b[6] = b[6] & 0x0f | 0x40;
        b[8] = b[8] & 0x3f | 0x80;
        let hex = |part: &[u8]| part.iter().map(|x| format!("{x:02x}")).collect::<String>();
        let groups = [&b[..4], &b[4..6], &b[6..8], &b[8..10], &b[10..]];
        Id::parse(&groups.map(hex).join("-"))
            .ok_or_else(|| io::Error::other("no identifier from the random bytes"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_are_well_formed_and_never_the_same() {
        let mut ids = Ids::open().expect("a source");
        let many: std::collections::BTreeSet<Id> =
            (0..1000).map(|_| ids.fresh().expect("one")).collect();
        assert_eq!(many.len(), 1000);
    }
}
