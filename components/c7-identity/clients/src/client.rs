//! A client, as the document at its own address says it is (Client ID
//! Metadata Documents, draft 3).

use shared::canonical::fingerprint;
use shared::json::Json;
use url::{Host, Url};

use crate::{Server, document};

/// Why a document makes no client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotFit {
    /// The address is none that a client may have (section 3).
    Identifier,
    /// Not a document of this system's reading, or not of that address
    /// (section 4.1).
    Document,
    /// It holds a secret, or asks for one.
    Secret,
    /// It does not come as clients come here: without authentication, for a
    /// code, exchanged for a token.
    Way,
    /// It returns nowhere a code may be sent.
    Returns,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Client {
    /// The address of its document.
    pub identifier: String,
    /// As it calls itself: its own claim, never more.
    pub name: Option<String>,
    /// Where a code for it may be sent, as it wrote them.
    pub returns: Vec<String>,
}

impl Client {
    /// The client whose document is at `identifier`, for this server.
    pub fn read(server: &Server, identifier: &str, document: &str) -> Result<Client, NotFit> {
        if !may_identify(server, identifier) {
            return Err(NotFit::Identifier);
        }
        let document = document::read(document).ok_or(NotFit::Document)?;
        let text = |key| document.get(key).and_then(Json::as_text);
        if text("client_id") != Some(identifier) {
            return Err(NotFit::Document);
        }
        let secret = |key| document.get(key).is_some();
        if secret("client_secret") || secret("client_secret_expires_at") {
            return Err(NotFit::Secret);
        }
        let methods = match document.get("token_endpoint_auth_methods_supported") {
            Some(all) => texts(all),
            None => {
                let one = document.get("token_endpoint_auth_method");
                one.map_or(Some(vec!["none"]), |m| Some(vec![m.as_text()?]))
            }
        };
        let methods = methods.ok_or(NotFit::Document)?;
        // One whose secret both sides know cannot be in a public document.
        if methods.iter().any(|m| m.starts_with("client_secret_")) {
            return Err(NotFit::Secret);
        }
        let has = |key, one: &str| match document.get(key) {
            None => Ok(true),
            Some(all) => texts(all)
                .map(|all| all.contains(&one))
                .ok_or(NotFit::Document),
        };
        let comes = has("grant_types", "authorization_code")? && has("response_types", "code")?;
        if !methods.contains(&"none") || !comes {
            return Err(NotFit::Way);
        }
        let returns = document.get("redirect_uris").and_then(texts);
        let returns = returns.ok_or(NotFit::Document)?;
        let returns = returns.into_iter().filter(|r| may_return(server, r));
        let returns: Vec<String> = returns.map(str::to_owned).collect();
        if returns.is_empty() {
            return Err(NotFit::Returns);
        }
        Ok(Client {
            identifier: identifier.to_owned(),
            name: text("client_name").and_then(name),
            returns,
        })
    }

    /// The host of its identifier: what is known of it beside its claims.
    pub fn host(&self) -> String {
        host(&self.identifier)
    }

    /// All the places it returns to, as one fingerprint: the same in any
    /// order, another where one came or went (F-74, point 5).
    pub fn returning(&self) -> String {
        let mut all = self.returns.clone();
        all.sort();
        all.dedup();
        fingerprint(&Json::List(all.into_iter().map(Json::Text).collect()))
    }

    /// Whether a code may be sent there: as one of its own is written,
    /// character by character; but to this computer by its number, at
    /// whatever port the client listens this time (F-73, point 5).
    pub(crate) fn returns_to(&self, back: &str) -> bool {
        let one = |own: &String| {
            let here = |(a, b)| a == b;
            own == back || portless(own).zip(portless(back)).is_some_and(here)
        };
        self.returns.iter().any(one)
    }
}

/// Where a code is sent, as a person is told it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Goes {
    /// To this computer, where any program may be the one that receives it.
    Here,
    Host(String),
}

/// Of an address where a code may be sent.
pub(crate) fn goes(address: &str) -> Goes {
    let url = Url::parse(address).ok();
    match url.as_ref().and_then(Url::host) {
        Some(at) if this_computer(&at) => Goes::Here,
        _ => Goes::Host(host(address)),
    }
}

/// The host of an address as it was understood, in the letters of a domain
/// name alone, and its port where it says another than usual (F-79, point 5).
fn host(address: &str) -> String {
    let Ok(url) = Url::parse(address) else {
        return String::new();
    };
    let host = url.host_str().unwrap_or_default();
    match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    }
}

fn this_computer(host: &Host<&str>) -> bool {
    match host {
        Host::Domain(name) => *name == "localhost",
        Host::Ipv4(ip) => ip.is_loopback(),
        Host::Ipv6(ip) => ip.is_loopback(),
    }
}

fn texts(all: &Json) -> Option<Vec<&str>> {
    match all {
        Json::List(all) => all.iter().map(Json::as_text).collect(),
        _ => None,
    }
}

/// The characters of an address, with nothing a reader could take otherwise.
fn plain(address: &str) -> bool {
    address.bytes().all(|b| b.is_ascii_graphic()) && !address.contains(['\\', '#', '"', '<', '>'])
}

/// Whether nobody is named before the host.
fn no_user(url: &Url) -> bool {
    url.username().is_empty() && url.password().is_none() && !url.authority().contains('@')
}

fn may_identify(server: &Server, identifier: &str) -> bool {
    let Ok(url) = Url::parse(identifier) else {
        return false;
    };
    // As a reader writes it: so no dots in its path, in any writing of them,
    // and no other host than it seems.
    let itself = url.as_str() == identifier;
    url.scheme() == "https"
        && plain(identifier)
        && itself
        && no_user(&url)
        && url.path() != "/"
        && !server.is_host_of(&url)
}

/// What an answer adds to where it is sent: an address that says one itself
/// would say two things (OAuth 2.1, section 2.3.1).
const ANSWERS: [&str; 6] = [
    "code",
    "state",
    "iss",
    "error",
    "error_description",
    "error_uri",
];

/// Whether a code may be sent there: over `https`, or to this computer; and
/// not to this server itself, unless that is this computer, in a trial
/// (F-79, point 1).
fn may_return(server: &Server, address: &str) -> bool {
    let Ok(url) = Url::parse(address) else {
        return false;
    };
    let safe = match (url.scheme(), url.host()) {
        ("https", Some(_)) => true,
        ("http", Some(host)) => this_computer(&host),
        _ => false,
    };
    let own = server.is_host_of(&url) && url.host_str() != Some("localhost");
    let answers = |(name, _): (_, _)| ANSWERS.iter().any(|a| name == *a);
    safe && plain(address) && no_user(&url) && !own && !url.query_pairs().any(answers)
}

/// An address of this computer by its number, before its port and after it:
/// compared with one a client wrote, which is an address in good order.
fn portless(address: &str) -> Option<(&'static str, &str)> {
    let here = ["http://127.0.0.1", "http://[::1]"];
    let (host, rest) = here
        .into_iter()
        .find_map(|h| Some((h, address.strip_prefix(h)?)))?;
    let Some(port) = rest.strip_prefix(':') else {
        return Some((host, rest));
    };
    let digits = port.bytes().take_while(u8::is_ascii_digit).count();
    let (port, path) = port.split_at(digits);
    port.parse::<u16>().ok().filter(|p| *p > 0)?;
    Some((host, path))
}

/// The longest name shown.
const NAME: usize = 80;

/// A name of one line, with nothing that is not seen, or that turns the
/// writing around it (F-79, point 4): what Unicode says may be passed over
/// (`Default_Ignorable_Code_Point`), and the empty sign of Braille. Nor any
/// mark of quotation, with which it could seem to end, and the page to go on:
/// Unicode's (`Quotation_Mark`), and those that look like one.
fn name(claimed: &str) -> Option<String> {
    let unseen = |c: char| {
        c.is_control()
            || matches!(c,
                '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}'
                | '\u{17b4}' | '\u{17b5}' | '\u{180b}'..='\u{180f}'
                | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}'
                | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}'
                | '\u{fff0}'..='\u{fffb}' | '\u{1bca0}'..='\u{1bca3}'
                | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}')
    };
    let quotes = |c: char| {
        matches!(c,
            '"' | '\'' | '`' | '\u{ab}' | '\u{b4}' | '\u{bb}' | '\u{2ba}' | '\u{2dd}'
            | '\u{2ee}' | '\u{2018}'..='\u{201f}' | '\u{2032}'..='\u{2037}'
            | '\u{2039}' | '\u{203a}' | '\u{2057}' | '\u{275b}'..='\u{2760}'
            | '\u{276e}' | '\u{276f}' | '\u{2e42}' | '\u{3003}'
            | '\u{300a}'..='\u{300f}' | '\u{301d}'..='\u{301f}'
            | '\u{fe41}'..='\u{fe44}' | '\u{ff02}' | '\u{ff07}' | '\u{ff40}'
            | '\u{ff62}' | '\u{ff63}' | '\u{1f676}'..='\u{1f678}')
    };
    let seen = claimed.chars().filter(|c| !unseen(*c) && !quotes(*c));
    let seen: String = seen.collect();
    let words: Vec<&str> = seen.split_whitespace().collect();
    let name: String = words.join(" ").chars().take(NAME).collect();
    let name = name.trim_end();
    (!name.is_empty()).then(|| name.to_owned())
}
