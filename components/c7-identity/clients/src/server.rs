//! This server, as clients know it.

use shared::json::Json;

use crate::Error;
use crate::params::Params;

/// The one scope there is: it says nothing of rights, which are the kernel's
/// (F-73, point 3).
pub const SCOPE: &str = "uniti";

/// The addresses a token may be for; one of the one does not open the other
/// (F-73, point 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Address {
    /// The organisation's own.
    Organisation,
    /// The MCP server's: `/mcp` under it.
    Mcp,
}

/// The authorisation server of one organisation, by its address.
#[derive(Clone, Debug)]
pub struct Server(String);

impl Server {
    /// `None`: codes and tokens are not sent to such an address. It is
    /// `https`, or `http://localhost` in a trial (F-73, point 7), and
    /// nothing follows its host and port.
    pub fn new(address: &str) -> Option<Server> {
        let url = url::Url::parse(address).ok()?;
        let safe = match url.scheme() {
            "https" => true,
            "http" => url.host_str() == Some("localhost"),
            _ => false,
        };
        // As it is written, for clients compare it by its characters.
        let itself = url.origin().ascii_serialization() == address;
        (safe && itself).then(|| Server(address.to_owned()))
    }

    /// Named in every answer to a client (RFC 9207).
    pub fn issuer(&self) -> &str {
        &self.0
    }

    /// Whether an address is on this server's own host, whatever its port;
    /// a dot at the end of a host names the same one.
    pub(crate) fn is_host_of(&self, url: &url::Url) -> bool {
        let host = |url: &url::Url| {
            let host = url.host_str()?;
            Some(host.strip_suffix('.').unwrap_or(host).to_owned())
        };
        url::Url::parse(&self.0).is_ok_and(|own| host(&own) == host(url))
    }

    pub fn address(&self, of: Address) -> String {
        match of {
            Address::Organisation => self.0.clone(),
            Address::Mcp => format!("{}/mcp", self.0),
        }
    }

    /// What a client is told of this server (RFC 8414). `known`: whether any
    /// client is known by its document's address; without, none is told to
    /// come with one.
    pub fn metadata(&self, known: bool) -> Json {
        let at = |path: &str| text(&format!("{}{path}", self.0));
        let mut all = vec![
            ("issuer", text(&self.0)),
            ("authorization_endpoint", at("/authorize")),
            ("token_endpoint", at("/token")),
            ("response_types_supported", list("code")),
            ("response_modes_supported", list("query")),
            ("grant_types_supported", list("authorization_code")),
            ("token_endpoint_auth_methods_supported", list("none")),
            ("code_challenge_methods_supported", list("S256")),
            ("scopes_supported", list(SCOPE)),
            (
                "authorization_response_iss_parameter_supported",
                Json::YesNo(true),
            ),
        ];
        if known {
            all.push(("client_id_metadata_document_supported", Json::YesNo(true)));
        }
        object(all)
    }

    /// What a client is told of an address its token is for (RFC 9728).
    pub fn resource(&self, of: Address) -> Json {
        object(vec![
            ("resource", text(&self.address(of))),
            ("authorization_servers", list(&self.0)),
            ("scopes_supported", list(SCOPE)),
            ("bearer_methods_supported", list("header")),
        ])
    }

    /// The address a token is asked for. `None`: none is named. The
    /// organisation's own may be written with the `/` of its empty path; and
    /// large and small letters are one in a scheme and a host (F-79, point 3).
    pub(crate) fn meant(&self, params: &Params) -> Result<Option<Address>, Error> {
        let mut meant = None;
        for named in params.resources() {
            let named = small_host(named);
            let of = if named.strip_suffix('/').unwrap_or(&named) == self.0 {
                Address::Organisation
            } else if named == self.address(Address::Mcp) {
                Address::Mcp
            } else {
                return Err(Error::InvalidTarget);
            };
            // A token is for one.
            if meant.is_some_and(|m| m != of) {
                return Err(Error::InvalidTarget);
            }
            meant = Some(of);
        }
        Ok(meant)
    }
}

/// An address with its scheme and host in small letters.
fn small_host(address: &str) -> String {
    let host = address.find("://").map_or(0, |at| at + 3);
    let ends = address[host..].find(['/', '?', '#']);
    let (host, path) = address.split_at(ends.map_or(address.len(), |at| host + at));
    host.to_ascii_lowercase() + path
}

fn text(t: &str) -> Json {
    Json::Text(t.to_owned())
}

fn list(one: &str) -> Json {
    Json::List(vec![text(one)])
}

fn object(of: Vec<(&str, Json)>) -> Json {
    let of = of.into_iter().map(|(k, v)| (k.to_owned(), v));
    Json::Object(of.collect())
}
