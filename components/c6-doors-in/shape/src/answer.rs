//! What goes out: the write gate's answer, a refusal at the door, and "there
//! is no such page".

use std::collections::BTreeMap;

use kernel::Id;
use shared::json::Json;
use write_gate::{Answer, Reason, Source, Warning};

use crate::Refusal;

fn object<const N: usize>(parts: [(&str, Option<Json>); N]) -> Json {
    let there = parts
        .into_iter()
        .filter_map(|(k, v)| Some((k.to_owned(), v?)));
    Json::Object(there.collect())
}

fn text(s: impl Into<String>) -> Option<Json> {
    Some(Json::Text(s.into()))
}

/// Words for a person: in the reader's language, or in another, marked
/// (D-281) — as a page description writes them (F-35).
fn words(by: &BTreeMap<String, String>, language: &str) -> Option<Json> {
    if let Some(w) = by.get(language) {
        return Some(object([("text", text(w))]));
    }
    let (other, w) = by.get_key_value("en").or_else(|| by.iter().next())?;
    Some(object([("text", text(w)), ("language", text(other))]))
}

/// What an answer names of what is recorded: an entity, and the property at
/// fault where it is one. In the order [`answer`] is told of them.
pub fn mentions(answer: &Answer) -> Vec<(&Id, Option<&str>)> {
    let (reasons, warnings) = match answer {
        Answer::Recorded(r) => (&[][..], &r.warnings[..]),
        Answer::Rejected(r) => (&r.reasons[..], &r.warnings[..]),
        _ => (&[][..], &[][..]),
    };
    let reasons = reasons.iter().filter_map(|r| {
        // A part of the call has a name of its own; a property, an address.
        let property = r.part.as_deref().filter(|p| p.contains('/'));
        r.entity.as_ref().map(|e| (e, property))
    });
    let warnings = warnings.iter().map(|w| match w {
        Warning::CorrectionRetracted { entity, property }
        | Warning::OldGap {
            entity, property, ..
        } => (entity, Some(property.as_str())),
        Warning::OldViolation { entity, .. } => (entity, None),
    });
    reasons.chain(warnings).collect()
}

/// The write gate's answer to a writer (D-98, D-196, point 4), and its HTTP
/// status. `open`: for each of its [`mentions`], whether the reader may be
/// told of it, as the read gate says; one not said is closed.
pub fn answer(answer: &Answer, open: &[bool], language: &str, request: u64) -> (u16, Json) {
    let mut open = open.iter().copied();
    let mut next = || open.next().unwrap_or(false);
    let again = answer.again().map(|a| Json::Text(a.word().to_owned()));
    match answer {
        Answer::Recorded(r) => {
            let new = r
                .new
                .iter()
                .map(|(name, id)| object([("entity", text(name)), ("id", text(id.as_str()))]));
            let new = new.collect();
            let body = object([
                ("outcome", text("recorded")),
                ("action", text(r.action.as_str())),
                ("position", text(r.position.to_string())),
                ("recorded", text(&r.recorded)),
                ("new", Some(Json::List(new))),
                ("warnings", warnings(&r.warnings, &mut next)),
            ]);
            (200, body)
        }
        Answer::First {
            action,
            position,
            recorded,
        } => {
            let body = object([
                ("outcome", text("first_result")),
                ("action", text(action.as_str())),
                ("position", text(position.to_string())),
                ("recorded", text(recorded)),
            ]);
            (200, body)
        }
        Answer::Rejected(r) => {
            let mut reasons = Vec::new();
            for of in &r.reasons {
                let told = of.entity.is_some() && next();
                reasons.push(reason(of, told, language));
            }
            let body = object([
                ("outcome", text("rejected")),
                ("again", again),
                ("reasons", Some(Json::List(reasons))),
                ("warnings", warnings(&r.warnings, &mut next)),
            ]);
            (200, body)
        }
        Answer::NotTried => {
            let body = object([
                ("outcome", text("not_tried")),
                ("code", answer.word().and_then(text)),
                ("again", again),
            ]);
            (200, body)
        }
        Answer::Door(why) => {
            let body = object([
                ("outcome", text("refused")),
                ("code", answer.word().and_then(text)),
                ("again", again),
                ("message", Some(object([("text", text(why))]))),
            ]);
            (400, body)
        }
        // What failed is the operator's to read in the log, by the number of
        // the request (D-240): never told to the writer.
        Answer::Fault(_) => {
            let body = object([
                ("outcome", text("fault")),
                ("code", answer.word().and_then(text)),
                ("again", again),
                ("request", text(request.to_string())),
            ]);
            (503, body)
        }
    }
}

/// "Closed to you": said in so many words, never left out in silence.
fn told(open: bool, what: &str) -> Option<Json> {
    match open {
        true => text(what),
        false => Some(object([("signal", text("closed"))])),
    }
}

fn reason(r: &Reason, open: bool, language: &str) -> Json {
    let (by, name, module) = match &r.by {
        Source::Constraint { address, module } => ("constraint", address.as_str(), Some(module)),
        Source::Rule(rule) => ("rule", *rule, None),
        Source::Code(code) => ("code", code.word(), None),
    };
    object([
        ("by", text(by)),
        ("name", text(name)),
        ("module", module.and_then(text)),
        ("stage", text(r.stage.to_string())),
        ("again", text(r.again().word())),
        (
            "entity",
            r.entity.as_ref().and_then(|e| told(open, e.as_str())),
        ),
        ("at", r.at.as_ref().and_then(|t| told(open, t.as_str()))),
        ("part", r.part.as_deref().and_then(text)),
        ("message", words(&r.message, language)),
        // Its details may hold values: not given.
        (
            "not_computable",
            r.not_computable.as_ref().and_then(|n| text(n.reason)),
        ),
    ])
}

fn warnings(all: &[Warning], next: &mut impl FnMut() -> bool) -> Option<Json> {
    let mut out = Vec::new();
    for w in all {
        let open = next();
        let (entity, property, constraint, at) = match w {
            Warning::CorrectionRetracted { entity, property } => {
                (entity, Some(property), None, None)
            }
            Warning::OldGap {
                entity,
                property,
                at,
            } => (entity, Some(property), None, Some(at)),
            Warning::OldViolation {
                constraint,
                entity,
                at,
            } => (entity, None, Some(constraint), Some(at)),
        };
        out.push(object([
            ("code", text(w.word())),
            ("entity", told(open, entity.as_str())),
            ("part", property.and_then(text)),
            ("constraint", constraint.and_then(text)),
            ("at", at.and_then(|t| told(open, t.as_str()))),
        ]));
    }
    Some(Json::List(out))
}

/// A refusal at the door. A fault carries the request's number (D-240).
pub fn refused(r: &Refusal, request: u64) -> (u16, Json) {
    let fault = r.code == crate::Code::SystemError;
    let body = object([
        ("outcome", text(if fault { "fault" } else { "refused" })),
        ("code", text(r.code.word())),
        ("again", text(r.code.again())),
        ("message", Some(object([("text", text(&r.why))]))),
        ("request", fault.then(|| Json::Text(request.to_string()))),
    ]);
    (r.code.status(), body)
}

/// No page at that address, an entity that is not there, and one closed to
/// the reader: the same answer exactly (D-186, D-198).
pub fn not_there(why: &str) -> (u16, Json) {
    let body = object([
        ("outcome", text("not_there")),
        ("code", text("not_there")),
        ("again", text("after_change")),
        ("message", Some(object([("text", text(why))]))),
    ]);
    (404, body)
}
