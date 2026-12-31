//! The writing of the pages of identity's (F-51): what the login page asks
//! and is told. What a browser gives and is given of a passkey is JSON of
//! another form than the system's, so it is carried whole, as text.

use identity::door_10::Held;
use identity::door_12::{Done, Shown, Stands, Words};
use shared::json::Json;
use shared::written::write_instant;

use crate::{Refusal, unread};

/// What a browser answered: to which question, and what.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answered {
    pub question: String,
    pub answer: String,
}

/// The parts of a body, each a text, and no other.
pub(crate) fn texts<const N: usize>(body: &[u8], names: [&str; N]) -> Result<[String; N], Refusal> {
    let why = || unread(format!("the body holds the texts {}", names.join(", ")));
    let body = std::str::from_utf8(body).map_err(|_| why())?;
    crate::call::few(body.as_bytes())?;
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

/// A link for another device, opened there.
pub fn link(body: &[u8]) -> Result<String, Refusal> {
    texts(body, ["link"]).map(|[secret]| secret)
}

/// The question in whose place such a link is asked for.
pub fn question(body: &[u8]) -> Result<String, Refusal> {
    texts(body, ["question"]).map(|[question]| question)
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

/// The act a confirmation page asks about, by its link.
pub fn act(body: &[u8]) -> Result<String, Refusal> {
    texts(body, ["act"]).map(|[act]| act)
}

/// The act, and the fingerprint of what the page showed of it.
pub fn asks(body: &[u8]) -> Result<(String, String), Refusal> {
    texts(body, ["act", "shown"]).map(|[act, shown]| (act, shown))
}

pub(crate) fn text(of: &str) -> Json {
    Json::Text(of.to_owned())
}

pub(crate) fn object(parts: Vec<(&str, Json)>) -> Json {
    let parts = parts.into_iter();
    Json::Object(parts.map(|(k, v)| (k.to_owned(), v)).collect())
}

/// Where the act is confirmed: a place of this system's own.
pub fn linked(act: &str) -> (u16, Json) {
    let link = text(&format!("/confirm#act={act}"));
    (
        200,
        object(vec![("outcome", text("to_confirm")), ("link", link)]),
    )
}

/// As the page description writes a label (F-35).
fn words(of: &Words) -> Json {
    let mut parts = vec![("text", text(&of.text))];
    parts.extend(of.language.as_deref().map(|l| ("language", text(l))));
    object(parts)
}

/// What the confirmation page shows. `refused`: the answer it would have now,
/// as the write gate and then the read gate gave it; `warnings`, what it would
/// be told beside.
pub fn shown(of: &Shown, refused: Option<Json>, warnings: Option<Json>) -> (u16, Json) {
    let part = |p: &Stands| {
        object(vec![
            ("label", words(&p.label)),
            ("concept", words(&p.concept)),
            ("name", text(&p.name)),
            ("id", text(p.id.as_str())),
        ])
    };
    let mut parts = vec![
        ("outcome", text("shown")),
        ("organisation", text(&of.organisation)),
        ("person", text(&of.person)),
        ("act", words(&of.act)),
        ("definition", words(&of.definition)),
        ("parts", Json::List(of.parts.iter().map(part).collect())),
        ("shown", text(&of.fingerprint)),
        ("revokes", text(&of.revokes.to_string())),
        ("own", Json::YesNo(of.own)),
    ];
    if let Some(made) = of.made {
        let made = ("made", instant(made));
        parts.push((
            "passkey",
            object(vec![made, ("last", Json::YesNo(of.last))]),
        ));
    }
    parts.extend(of.reason.as_deref().map(|r| ("reason", text(r))));
    parts.extend(of.proposal.clone().map(|p| ("proposal", p)));
    parts.extend(refused.map(|r| ("refused", r)));
    parts.extend(warnings.map(|w| ("warnings", w)));
    (200, object(parts))
}

/// The answer to an act confirmed, with the secret of the invitation it made,
/// told this once; or that one is recorded, and opens nothing. `carried`: the
/// answer to the action an approval approved, which is one of its own.
pub fn done((status, mut body): (u16, Json), of: &Done, carried: Option<Json>) -> (u16, Json) {
    if let Json::Object(parts) = &mut body {
        let secret = of.invitation.as_deref();
        parts.extend(secret.map(|s| ("invitation".to_owned(), text(s))));
        let partly = of
            .partly
            .then_some(("partly".to_owned(), Json::YesNo(true)));
        parts.extend(partly);
        parts.extend(carried.map(|c| ("carried_out".to_owned(), c)));
    }
    (status, body)
}

/// In UTC; the page says it in the time of its reader.
pub(crate) fn instant(of: i64) -> Json {
    text(&write_instant(of, 0).unwrap_or_default())
}

/// A person's own passkeys, told apart by when they were made and last used.
pub fn passkeys(all: &[Held]) -> (u16, Json) {
    let one = |h: &Held| {
        object(vec![
            ("id", text(&h.entity)),
            ("made", instant(h.made)),
            ("used", instant(h.used)),
        ])
    };
    let all = Json::List(all.iter().map(one).collect());
    (
        200,
        object(vec![("outcome", text("passkeys")), ("of", all)]),
    )
}

/// The secret of a link for another device, told this once.
pub fn link_made(secret: &str) -> (u16, Json) {
    let made = vec![("outcome", text("link")), ("link", text(secret))];
    (200, object(made))
}

/// One more passkey is kept.
pub fn added() -> (u16, Json) {
    (200, object(vec![("outcome", text("added"))]))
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
