//! A request to exchange a code for a token: what is posted to `/token`.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use shared::canonical::sha256;

use crate::params::Params;
use crate::{Error, Server};

#[derive(Clone, PartialEq, Eq)]
pub struct Exchange {
    /// Never written to a log: whoever holds it may be the client.
    pub code: String,
    client: String,
    verifier: String,
    back: Option<String>,
    address: Option<String>,
}

/// What a code was given for.
pub struct Bound<'a> {
    pub client: &'a str,
    pub back: &'a str,
    pub challenge: &'a str,
    /// As it is written.
    pub address: &'a str,
}

impl Exchange {
    /// `body`: a form.
    pub fn read(server: &Server, body: &str) -> Result<Exchange, Error> {
        let params = Params::read(body);
        // A client that has no secret shows none.
        let shows = ["client_secret", "client_assertion", "client_assertion_type"];
        if shows.iter().any(|s| params.has(s)) {
            return Err(Error::InvalidClient);
        }
        if params.twice() {
            return Err(Error::InvalidRequest);
        }
        let one = |name| {
            let one = params.one(name).map(str::to_owned);
            one.ok_or(Error::InvalidRequest)
        };
        if one("grant_type")? != "authorization_code" {
            return Err(Error::UnsupportedGrantType);
        }
        let address = server.meant(&params)?;
        let verifier = one("code_verifier")?;
        let writes = |b: u8| b.is_ascii_alphanumeric() || b"-._~".contains(&b);
        if !(43..=128).contains(&verifier.len()) || !verifier.bytes().all(writes) {
            return Err(Error::InvalidRequest);
        }
        Ok(Exchange {
            code: one("code")?,
            client: one("client_id")?,
            verifier,
            back: params.one("redirect_uri").map(str::to_owned),
            address: address.map(|a| server.address(a)),
        })
    }

    /// Whether whoever asks may have the token of this code.
    pub fn may(&self, of: &Bound<'_>) -> Result<(), Error> {
        let same = |sent: &Option<String>, of: &str| sent.as_ref().is_none_or(|s| s == of);
        if self.client != of.client || !same(&self.back, of.back) || !self.proves(of.challenge) {
            return Err(Error::InvalidGrant);
        }
        if !same(&self.address, of.address) {
            return Err(Error::InvalidTarget);
        }
        Ok(())
    }

    /// Whether the challenge is S256 of what is shown (RFC 7636, section
    /// 4.6).
    fn proves(&self, challenge: &str) -> bool {
        let Ok(hash) = URL_SAFE_NO_PAD.decode(challenge) else {
            return false;
        };
        let hash: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        sha256(self.verifier.as_bytes()) == format!("sha256:{hash}")
    }
}
