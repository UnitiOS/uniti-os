//! The writing of the page "allow this client" and of the endpoint of tokens
//! (F-73, F-74): the page speaks as identity's other pages do; the endpoint
//! in OAuth's own words, for the clients of others read it.

use identity::door_1::Agent;
use identity::door_7::{OAuthError, SCOPE, Token};
use identity::door_9::{Comes, Goes, Until, Wants, Wrong};
use shared::canonical::canonical;
use shared::json::Json;
use shared::written::instant_seconds;

use crate::login::{instant, object, text, texts};
use crate::{Refusal, unread};

/// What a client asks: the query it sent the person with.
pub fn asks(body: &[u8]) -> Result<String, Refusal> {
    texts(body, ["asks"]).map(|[asks]| asks)
}

/// What a person allows of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allows {
    pub asks: String,
    /// The fingerprint of what the page showed.
    pub shown: String,
    /// The end they chose; none, where one stands.
    pub until: Option<i64>,
}

pub fn allows(body: &[u8]) -> Result<Allows, Refusal> {
    let [asks, shown, until] = texts(body, ["asks", "shown", "until"])?;
    let until = match until.as_str() {
        "" => None,
        until => {
            let read = instant_seconds(until);
            Some(read.ok_or_else(|| unread("`until` is an instant, or empty"))?)
        }
    };
    Ok(Allows { asks, shown, until })
}

/// What the page shows of what a client asks.
pub fn comes(of: &Comes) -> (u16, Json) {
    let parts = match of {
        Comes::Wants(of) => wants(of),
        Comes::Nowhere(wrong) => {
            let wrong = match wrong {
                Wrong::Client => "client",
                Wrong::Return => "return",
            };
            vec![("outcome", text("nowhere")), ("wrong", text(wrong))]
        }
        Comes::Back(error, to) => vec![
            ("outcome", text("wrong")),
            ("error", text(error.word())),
            ("to", text(to)),
        ],
    };
    (200, object(parts))
}

fn wants(of: &Wants) -> Vec<(&'static str, Json)> {
    let mut parts = vec![
        ("outcome", text("shown")),
        ("organisation", text(&of.organisation)),
        ("person", text(&of.person)),
        ("host", text(&of.host)),
        ("changed", Json::YesNo(of.changed)),
        ("denied", text(&of.denied)),
        ("shown", text(&of.fingerprint)),
    ];
    parts.extend(of.name.as_deref().map(|name| ("name", text(name))));
    // Left out: to this computer.
    if let Goes::Host(host) = &of.goes {
        parts.push(("goes", text(host)));
    }
    parts.push(match &of.until {
        Until::Stands(until) => ("stands", instant(*until)),
        Until::Chosen(ends) => {
            let ends = ends.iter().map(|end| instant(*end));
            ("ends", Json::List(ends.collect()))
        }
    });
    parts
}

/// It is allowed: where the browser goes, with a code.
pub fn allowed(to: &str) -> (u16, Json) {
    let parts = vec![("outcome", text("allowed")), ("to", text(to))];
    (200, object(parts))
}

/// A token, told this once, as OAuth writes it: its seconds are a number,
/// which the system's own JSON has not.
pub fn token(of: &Token) -> String {
    let written = |s: &str| String::from_utf8_lossy(&canonical(&text(s))).into_owned();
    format!(
        r#"{{"access_token":{},"token_type":"Bearer","expires_in":{},"scope":{}}}"#,
        written(&of.token),
        of.lives,
        written(SCOPE)
    )
}

/// Whom a token is of, as the agent itself may know it.
pub fn who(of: &Agent) -> (u16, Json) {
    let parts = vec![
        ("outcome", text("recognised")),
        ("agent", text(of.agent.as_str())),
        ("person", text(of.person.as_str())),
        ("task", text(of.task.as_str())),
        ("until", instant(of.until)),
    ];
    (200, object(parts))
}

/// Why no token is given (RFC 6749, section 5.2).
pub fn no_token(why: OAuthError) -> (u16, Json) {
    let status = match why {
        OAuthError::InvalidClient => 401,
        _ => 400,
    };
    (status, object(vec![("error", text(why.word()))]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_is_written_as_oauth_asks() {
        let of = Token {
            token: "a1".into(),
            lives: 28_800,
        };
        let is =
            r#"{"access_token":"a1","token_type":"Bearer","expires_in":28800,"scope":"uniti"}"#;
        assert_eq!(token(&of), is);
    }

    #[test]
    fn an_end_is_an_instant_or_none_is_said() {
        let read = |until: &str| {
            let body = format!(r#"{{"asks": "a=b", "shown": "s", "until": "{until}"}}"#);
            allows(body.as_bytes()).map(|a| a.until)
        };
        assert_eq!(read("1970-01-01T00:01:00+00:00"), Ok(Some(60)));
        assert_eq!(read(""), Ok(None));
        for bad in ["60", "tomorrow", "1970-01-01"] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }
}
