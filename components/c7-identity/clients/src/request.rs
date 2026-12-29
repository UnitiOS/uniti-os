//! A request to allow a client: what a browser is sent to `/authorize` with.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use crate::client::{Goes, goes};
use crate::params::Params;
use crate::{Address, Client, Error, Server};

/// What a client asks a person to allow. Which scope it names is not read:
/// there is one, and its token says so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub client: Client,
    /// Where the code is sent.
    pub back: String,
    /// Given back as it came.
    pub state: Option<String>,
    /// S256 of what the client keeps to itself (RFC 7636).
    pub challenge: String,
    /// What its token is to open.
    pub address: Address,
}

/// Why nothing is asked of the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Told on the page, which leads nowhere: the client is not known, or
    /// not where it returns.
    Here(Wrong),
    /// Told on the page; the person may go back with it, to that address.
    Back(Error, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    Client,
    Return,
}

impl Asked {
    /// Where the code would be sent, as a person is told it.
    pub fn goes(&self) -> Goes {
        goes(&self.back)
    }

    /// Where the browser goes with a code.
    pub fn allowed(&self, server: &Server, code: &str) -> String {
        let of = [("code", code)];
        back(server, &self.back, &of, self.state.as_deref())
    }

    /// Where it goes where the person does not allow it.
    pub fn denied(&self, server: &Server) -> String {
        let of = [("error", "access_denied")];
        back(server, &self.back, &of, self.state.as_deref())
    }
}

/// What is asked, by the query of the request. `known`: the client at an
/// identifier.
pub fn asked<'c>(
    server: &Server,
    known: impl FnOnce(&str) -> Option<&'c Client>,
    query: &str,
) -> Result<Asked, Refused> {
    let params = Params::read(query);
    let client = params.one("client_id").and_then(known);
    let client = client.ok_or(Refused::Here(Wrong::Client))?;
    let to = match (params.one("redirect_uri"), &client.returns[..]) {
        (Some(to), _) if client.returns_to(to) => to,
        // It may leave out the only one there is, and name none twice.
        (None, [only]) if !params.has("redirect_uri") => only,
        _ => return Err(Refused::Here(Wrong::Return)),
    };
    // Of the characters it may have (OAuth 2.1, appendix A.5).
    let writes = |s: &&str| s.bytes().all(|b| (0x20..=0x7e).contains(&b));
    let state = params.one("state").filter(writes);
    let wrong = |error: Error| {
        let of = [("error", error.word())];
        Refused::Back(error, back(server, to, &of, state))
    };
    if params.twice() || params.has("state") != state.is_some() {
        return Err(wrong(Error::InvalidRequest));
    }
    match params.one("response_type") {
        Some("code") => {}
        Some(_) => return Err(wrong(Error::UnsupportedResponseType)),
        None => return Err(wrong(Error::InvalidRequest)),
    }
    // Left out, the method would be `plain`.
    let method = params.one("code_challenge_method") == Some("S256");
    let challenge = params.one("code_challenge");
    let hash = |c: &&str| URL_SAFE_NO_PAD.decode(c).is_ok_and(|h| h.len() == 32);
    let challenge = challenge.filter(|c| method && hash(c));
    let challenge = challenge.ok_or_else(|| wrong(Error::InvalidRequest))?;
    let address = server.meant(&params).map_err(wrong)?;
    Ok(Asked {
        client: client.clone(),
        back: to.to_owned(),
        state: state.map(str::to_owned),
        challenge: challenge.to_owned(),
        address: address.unwrap_or(Address::Organisation),
    })
}

/// An address to return to, with an answer: who answers is in each (RFC
/// 9207).
fn back(server: &Server, to: &str, of: &[(&str, &str)], state: Option<&str>) -> String {
    let mut answer = form_urlencoded::Serializer::new(String::new());
    answer.extend_pairs(of);
    if let Some(state) = state {
        answer.append_pair("state", state);
    }
    answer.append_pair("iss", server.issuer());
    let answer = answer.finish();
    // What the address asks already stays.
    let joined = match to.split_once('?') {
        None => "?",
        Some((_, "")) => "",
        Some((_, asks)) if asks.ends_with('&') => "",
        Some(_) => "&",
    };
    format!("{to}{joined}{answer}")
}
