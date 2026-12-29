//! The parameters of a request, as a form is written.

use std::collections::BTreeSet;

/// The one parameter that may be sent more than once (RFC 8707, section 2).
const RESOURCE: &str = "resource";

/// Those with a value: one without is as if it were not sent (OAuth 2.1,
/// section 3.1).
pub struct Params(Vec<(String, String)>);

impl Params {
    pub fn read(text: &str) -> Params {
        let all = form_urlencoded::parse(text.as_bytes()).into_owned();
        Params(all.filter(|(_, v)| !v.is_empty()).collect())
    }

    /// The value of the one sent once; of one sent twice, none is meant.
    pub fn one(&self, name: &str) -> Option<&str> {
        let mut all = self.all(name);
        all.next().filter(|_| all.next().is_none())
    }

    pub fn has(&self, name: &str) -> bool {
        self.all(name).next().is_some()
    }

    pub fn resources(&self) -> impl Iterator<Item = &str> {
        self.all(RESOURCE)
    }

    fn all(&self, name: &str) -> impl Iterator<Item = &str> {
        let of = self.0.iter().filter(move |(k, _)| k == name);
        of.map(|(_, v)| v.as_str())
    }

    /// Whether any is sent twice that may not be.
    pub fn twice(&self) -> bool {
        let mut seen = BTreeSet::new();
        let once = self.0.iter().filter(|(k, _)| k != RESOURCE);
        once.into_iter().any(|(k, _)| !seen.insert(k))
    }
}
