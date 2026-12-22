//! The writing of the pages of identity's (F-51): what the login page asks
//! and is told. What a browser gives and is given of a passkey is JSON of
//! another form than the system's, so it is carried whole, as text.

use shared::json::Json;

use crate::{Refusal, unread};

/// What a browser answered: to which question, and what.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered {
    pub question: String,
    pub answer: String,
}

/// The parts of a body, each a text, and no other.
fn texts<const N: usize>(body: &[u8], names: [&str; N]) -> Result<[String; N], Refusal> {
    let why = || unread(format!("the body holds the texts {}", names.join(", ")));
    let body = std::str::from_utf8(body).map_err(|_| why())?;
    let body = shared::json::read(body).map_err(|_| why())?;
    let parts = body.as_object().filter(|p| p.len() == N).ok_or_else(why)?;
    let mut out = [const { String::new() }; N];
    for (name, out) in names.iter().zip(&mut out) {
        let part = parts.iter().find(|(k, _)| k == name);
        let part = part.and_then(|(_, v)| v.as_text()).ok_or_else(why)?;
        part.clone_into(out);
    }
    Ok(out)
}

pub fn invitation(body: &[u8]) -> Result<String, Refusal> {
    texts(body, ["invitation"]).map(|[secret]| secret)
}

pub fn answered(body: &[u8]) -> Result<Answered, Refusal> {
    let [question, answer] = texts(body, ["question", "answer"])?;
    Ok(Answered { question, answer })
}

/// A question to the browser: its number, and what the browser is asked.
pub fn asked(question: &str, ask: &str) -> (u16, Json) {
    let part = |k: &str, v: &str| (k.to_owned(), Json::Text(v.to_owned()));
    let parts = [("outcome", "asked"), ("question", question), ("ask", ask)];
    (200, Json::Object(parts.map(|(k, v)| part(k, v)).into()))
}

/// Logged in, or out.
pub fn logged(within: bool) -> (u16, Json) {
    let outcome = if within { "logged_in" } else { "logged_out" };
    let outcome = ("outcome".to_owned(), Json::Text(outcome.to_owned()));
    (200, Json::Object(vec![outcome]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_holds_its_parts_and_no_other() {
        let read = answered(br#"{"question": "1", "answer": "{\"id\": 1}"}"#);
        let is = Answered {
            question: "1".into(),
            answer: r#"{"id": 1}"#.into(),
        };
        assert_eq!(read, Ok(is));
        for bad in [
            r#"{"question": "1"}"#,
            r#"{"question": "1", "answer": {}}"#,
            r#"{"question": "1", "answer": "", "who": "Sari"}"#,
            "[]",
            "",
        ] {
            assert!(answered(bad.as_bytes()).is_err(), "{bad}");
        }
    }
}
