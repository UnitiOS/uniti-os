//! **How a browser keeps its session** (D-343; F-51, decided by the
//! system's owner): in a cookie that no script of a page can read, sent to
//! this address alone and by no page of another site. Its value is
//! identity's; nothing of it is kept or read here.

use axum::http::{HeaderMap, HeaderValue, header};

use crate::Answered;

/// The longest a session lives (D-391): the browser forgets it then.
const LONGEST: i64 = 7 * 24 * 60 * 60;
/// The person a page was drawn for, as the page says it.
pub const PERSON: &str = "uniti-person";

/// What a request shows of who it is of.
pub struct Shown {
    pub session: Option<String>,
    pub person: Option<String>,
}

/// What an answer changes of the session kept.
pub enum Session {
    Is(String),
    Ended,
}

pub struct Reply {
    pub answered: Answered,
    pub session: Option<Session>,
}

impl From<Answered> for Reply {
    fn from(answered: Answered) -> Reply {
        Reply {
            answered,
            session: None,
        }
    }
}

/// The cookie's name. A browser shares cookies between the ports of one
/// machine, and more than one trial may run there.
pub fn name(port: u16) -> String {
    format!("uniti_{port}")
}

pub fn shown(name: &str, headers: &HeaderMap) -> Shown {
    let texts = |of| {
        let all = headers.get_all(of).iter();
        all.filter_map(|v: &HeaderValue| v.to_str().ok())
    };
    let pairs = texts(header::COOKIE.as_str()).flat_map(|v| v.split(';'));
    let mut ours = pairs
        .filter_map(|p| p.trim().split_once('='))
        .filter(|(k, _)| *k == name);
    let session = ours.next().map(|(_, v)| v.to_owned());
    // Two of the same name: one was put there by someone else.
    let session = session.filter(|_| ours.next().is_none());
    let person = texts(PERSON).next().map(str::to_owned);
    Shown { session, person }
}

pub fn kept(name: &str, session: &Session) -> Option<HeaderValue> {
    let (value, age) = match session {
        Session::Is(value) => (value.as_str(), LONGEST),
        Session::Ended => ("", 0),
    };
    let kept = format!("{name}={value}; Path=/; Max-Age={age}; HttpOnly; SameSite=Strict");
    HeaderValue::from_str(&kept).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_is_read_from_its_own_cookie() {
        let read = |cookies: &str| {
            let mut headers = HeaderMap::new();
            let value = HeaderValue::from_str(cookies).expect("a header");
            headers.insert(header::COOKIE, value);
            shown(&name(8081), &headers).session
        };
        assert_eq!(read("a=b; uniti_8081=x; c=d"), Some("x".into()));
        assert_eq!(read("uniti_8082=x; uniti=y"), None);
        assert_eq!(read("uniti_8081=x; uniti_8081=y"), None);
    }
}
