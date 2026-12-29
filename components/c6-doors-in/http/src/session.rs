//! **How a browser keeps its session** (D-343; F-51, decided by the
//! system's owner): in a cookie that no script of a page can read, sent to
//! this address alone and by no page of another site. Its value is
//! identity's; nothing of it is kept or read here.
//!
//! **A browser tells no port of a machine from another**: on `localhost` a
//! program listening on another port is sent the cookie too. A trial lives
//! with it; an organisation has an address of its own (D-174, point 5).

use std::time::Instant;

use axum::http::{HeaderMap, HeaderValue, header};

use crate::Answered;

/// The longest a session lives (D-391): the browser forgets it then.
const LONGEST: i64 = 7 * 24 * 60 * 60;
/// How many cookies of our name are looked at.
const MOST: usize = 8;
/// The person a page was drawn for, as the page says it.
pub const PERSON: &str = "uniti-person";

/// What a request shows of who it is of.
#[derive(Clone)]
pub struct Shown {
    /// Every value kept under our cookie's name: one, but where another put
    /// its own there.
    pub sessions: Vec<String>,
    pub person: Option<String>,
    /// The person the limits let in. Only they are answered as themselves:
    /// of two sessions shown, one may end while the request is still sent.
    pub counted: Option<String>,
}

/// What an answer changes of the session kept.
pub enum Session {
    Is(String),
    Ended,
}

/// Whose the sessions shown were found to be.
#[derive(Clone, PartialEq, Eq)]
pub enum Who {
    /// It was not asked.
    NotAsked,
    /// Nobody's, any more.
    Nobody,
    /// This person's, by this session.
    Person(String, String),
}

/// Never the session: whoever holds it is let in.
impl std::fmt::Debug for Who {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Who::NotAsked => f.write_str("NotAsked"),
            Who::Nobody => f.write_str("Nobody"),
            Who::Person(person, _) => write!(f, "Person({person:?}, ..)"),
        }
    }
}

pub struct Reply {
    pub answered: Answered,
    pub session: Option<Session>,
    pub who: Who,
    /// It leaves no sooner than then.
    pub held: Option<Instant>,
    /// The body itself, where it is in no writing of the system's.
    pub written: Option<String>,
}

impl From<Answered> for Reply {
    fn from(answered: Answered) -> Reply {
        Reply {
            answered,
            session: None,
            who: Who::NotAsked,
            held: None,
            written: None,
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
    let ours = pairs
        .filter_map(|p| p.trim().split_once('='))
        .filter(|(k, _)| *k == name);
    let sessions = ours.take(MOST).map(|(_, v)| v.to_owned()).collect();
    let person = texts(PERSON).next().map(str::to_owned);
    Shown {
        sessions,
        person,
        counted: None,
    }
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
            shown(&name(8081), &headers).sessions
        };
        assert_eq!(read("a=b; uniti_8081=x; c=d"), ["x"]);
        assert!(read("uniti_8082=x; uniti=y").is_empty());
        assert_eq!(read("uniti_8081=x; uniti_8081=y"), ["x", "y"]);
    }

    #[test]
    fn who_comes_is_printed_without_their_session() {
        let who = Who::Person("sari".into(), "a secret".into());
        assert_eq!(format!("{who:?}"), r#"Person("sari", ..)"#);
    }
}
