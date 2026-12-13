//! Identifiers and fingerprints (D-369): an identifier is a UUID version 4,
//! written as RFC 9562 writes it, in small letters; a file's fingerprint is
//! SHA-256, written as a module's is — `sha256:` and 64 small hexadecimal
//! digits.

use std::fmt;

fn hex(s: &str) -> bool {
    s.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

/// The identifier of an action, a fact, or an entity: random, unique in the
/// whole world, permanent, meaningless (FACT-5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(String);

impl Id {
    /// The identifier written `xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx`, `y` one
    /// of `8 9 a b`; `None` if it is not so written.
    pub fn parse(s: &str) -> Option<Id> {
        let groups: Vec<&str> = s.split('-').collect();
        let lengths: Vec<usize> = groups.iter().map(|g| g.len()).collect();
        let ok = lengths == [8, 4, 4, 4, 12]
            && groups.iter().all(|g| hex(g))
            && groups[2].starts_with('4')
            && groups[3].starts_with(['8', '9', 'a', 'b']);
        ok.then(|| Id(s.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The fingerprint of a file attached as evidence (D-34, D-369).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fingerprint(String);

impl Fingerprint {
    pub fn parse(s: &str) -> Option<Fingerprint> {
        let digits = s.strip_prefix("sha256:")?;
        (digits.len() == 64 && hex(digits)).then(|| Fingerprint(s.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_are_uuid_version_4() {
        assert!(Id::parse("8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11").is_some());
        for bad in [
            "8C21F0D4-5B6E-4A1F-9C3D-2E7B8A9F0C11", // small letters only
            "8c21f0d4-5b6e-1a1f-9c3d-2e7b8a9f0c11", // version 1
            "8c21f0d4-5b6e-4a1f-7c3d-2e7b8a9f0c11", // not the variant of RFC 9562
            "8c21f0d45b6e4a1f9c3d2e7b8a9f0c11",
            "c1",
        ] {
            assert!(Id::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn fingerprints_are_sha256() {
        let ok = format!("sha256:{}", "0a".repeat(32));
        assert!(Fingerprint::parse(&ok).is_some());
        assert!(Fingerprint::parse(&"0a".repeat(32)).is_none());
        assert!(Fingerprint::parse(&format!("sha256:{}", "0A".repeat(32))).is_none());
    }
}
