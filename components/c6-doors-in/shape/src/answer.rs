//! What goes out: the write gate's answer, a refusal at the door, and "there
//! is no such page".

use std::collections::BTreeMap;

use kernel::Id;
use shared::json::Json;
use write_gate::{Answer, Reason, Source, Warning};

use crate::Refusal;

pub(crate) fn object<const N: usize>(parts: [(&str, Option<Json>); N]) -> Json {
    let there = parts
        .into_iter()
        .filter_map(|(k, v)| Some((k.to_owned(), v?)));
    Json::Object(there.collect())
}

pub(crate) fn text(s: impl Into<String>) -> Option<Json> {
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

/// What an answer names of what is recorded: an entity, and apart from it
/// the property at fault where there is one, since one may be open and the
/// other closed. In the order [`answer`] is told of them.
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
    let reasons = reasons.flat_map(|(e, p)| [(e, None), (e, p)]);
    reasons.chain(warned(warnings)).collect()
}

/// The same, of warnings alone.
pub fn warned(warnings: &[Warning]) -> Vec<(&Id, Option<&str>)> {
    let of = warnings.iter().map(|w| match w {
        Warning::CorrectionRetracted { entity, property }
        | Warning::OldGap {
            entity, property, ..
        } => (entity, Some(property.as_str())),
        Warning::OldViolation { entity, .. } => (entity, None),
    });
    of.flat_map(|(e, p)| [(e, None), (e, p)]).collect()
}

/// Warnings told before anything is recorded; `open` as for [`answer`], in the
/// order of [`warned`].
pub fn warnings_told(all: &[Warning], open: &[bool]) -> Option<Json> {
    let mut open = open.iter().copied();
    let mut next = || {
        let (entity, place) = (open.next() == Some(true), open.next() == Some(true));
        Open {
            entity,
            place: entity && place,
        }
    };
    warnings(all, &mut next).filter(|_| !all.is_empty())
}

/// What the read gate said of one place: whether the entity may be told, and
/// whether the place in it.
#[derive(Clone, Copy)]
struct Open {
    entity: bool,
    place: bool,
}

/// The write gate's answer to a writer (D-98, D-196, point 4), and its HTTP
/// status. `open`: for each of its [`mentions`], whether the reader may be
/// told of it, as the read gate says; one not said is closed.
pub fn answer(answer: &Answer, open: &[bool], language: &str, request: u64) -> (u16, Json) {
    let mut open = open.iter().copied();
    let mut next = || {
        let entity = open.next().unwrap_or(false);
        let place = open.next().unwrap_or(false);
        Open {
            entity,
            place: entity && place,
        }
    };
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
            made,
        } => {
            // As the first answer named it.
            let new = made.as_ref().map(|m| {
                let id = text(m.proposal.as_str());
                Json::List(vec![object([("entity", text("proposal")), ("id", id)])])
            });
            let body = object([
                ("outcome", text("first_result")),
                ("action", text(action.as_str())),
                ("position", text(position.to_string())),
                ("recorded", text(recorded)),
                ("new", new),
            ]);
            (200, body)
        }
        Answer::Rejected(r) => {
            let mut reasons = Vec::new();
            for of in &r.reasons {
                let open = of.entity.as_ref().map(|_| next());
                reasons.push(reason(of, open, &r.new, language));
            }
            let body = object([
                ("outcome", text("rejected")),
                // The first result of a request key sent again (D-97).
                ("first", r.first.then_some(Json::YesNo(true))),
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
        // All but the first of an example alone, which no door sends.
        Answer::Door(_) | Answer::AsWritten | Answer::TooManyWays => {
            let why = match answer {
                Answer::Door(why) => why,
                _ => "facts written out under a kind are of an example only",
            };
            let body = object([
                ("outcome", text("refused")),
                ("code", answer.word().and_then(text)),
                ("again", again),
                ("message", Some(object([("text", text(why))]))),
            ]);
            (400, body)
        }
        Answer::KeyReused => {
            let why = "this request key was used for something else: send this with a new one";
            let body = object([
                ("outcome", text("refused")),
                ("code", answer.word().and_then(text)),
                ("again", again),
                ("message", Some(object([("text", text(why))]))),
            ]);
            (409, body)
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

/// The answer to a proposal (F-85): beside what the write gate said, that
/// nothing of it is recorded yet, and where its person approves it. `link`:
/// whole, for an agent stands on no page of ours; `None`: none was made.
pub fn proposed(
    (status, mut told): (u16, Json),
    answer: &Answer,
    link: Option<&str>,
) -> (u16, Json) {
    let why = match answer {
        Answer::Recorded(_) => match link {
            Some(_) => {
                "Only your proposal is recorded: what it asks for waits for your person, who \
                 sees all of it at this link and approves it there with their passkey. Give \
                 them the link: it opens for them alone, for a day, and holds no secret."
            }
            None => {
                "Only your proposal is recorded: what it asks for waits for your person. A link \
                 to where they approve it could not be made now."
            }
        },
        Answer::First { made, .. } => match (made, link) {
            (_, Some(_)) => {
                "You proposed this already, under this request key: it is not proposed twice, \
                 and still waits for your person. Give them this link: it opens for them alone, \
                 for a day, and holds no secret."
            }
            (Some(made), None) if !made.waits => {
                "You proposed this already, under this request key: it is not proposed twice. \
                 Your person has approved it since; read what it was about to see what became of \
                 it."
            }
            _ => {
                "You proposed this already, under this request key: it is not proposed twice. A \
                 link to where your person approves it could not be made now."
            }
        },
        _ => return (status, told),
    };
    if let Json::Object(parts) = &mut told {
        let of = object([("link", link.and_then(text)), ("text", text(why))]);
        parts.push(("approve".to_owned(), of));
    }
    (status, told)
}

/// Whether an answer told says that an action was rejected, now: told again
/// for its request key, nothing was tried, and nothing new is learnt.
pub fn rejected(told: &Json) -> bool {
    told.get("outcome").and_then(Json::as_text) == Some("rejected") && told.get("first").is_none()
}

/// "Closed to you": said in so many words, never left out in silence.
fn told(open: bool, what: &str) -> Option<Json> {
    match open {
        true => text(what),
        false => Some(object([("signal", text("closed"))])),
    }
}

/// The entity at fault. One the action would have made is told by its name in
/// the call, and its place among the new ones of that name: it is the
/// writer's own, and its identifier says nothing to them.
fn at_fault(e: &Id, open: bool, new: &[(String, Id)]) -> Option<Json> {
    let Some(n) = new.iter().position(|(_, id)| id == e) else {
        return told(open, e.as_str());
    };
    let name = &new[n].0;
    let place = new[..=n].iter().filter(|(of, _)| of == name).count();
    Some(object([
        ("new", text(name)),
        ("place", text(place.to_string())),
    ]))
}

fn reason(r: &Reason, open: Option<Open>, new: &[(String, Id)], language: &str) -> Json {
    let open = open.unwrap_or(Open {
        entity: false,
        place: false,
    });
    let (by, name, module) = match &r.by {
        Source::Constraint { address, module } => ("constraint", address.as_str(), Some(module)),
        Source::Rule(rule) => ("rule", rule.as_str(), None),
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
            r.entity
                .as_ref()
                .and_then(|e| at_fault(e, open.entity, new)),
        ),
        (
            "at",
            r.at.as_ref().and_then(|t| told(open.place, t.as_str())),
        ),
        ("part", r.part.as_deref().map(part)),
        ("message", words(&r.message, language)),
        // Its details may hold values: not given.
        (
            "not_computable",
            r.not_computable.as_ref().and_then(|n| text(&n.reason)),
        ),
    ])
}

/// A part at fault: by its name in the call, as a form's input holds it, or
/// by the address of its property or its kind.
fn part(p: &str) -> Json {
    match p.contains('/') {
        true => object([("address", text(p))]),
        false => object([("name", text(p))]),
    }
}

fn warnings(all: &[Warning], next: &mut impl FnMut() -> Open) -> Option<Json> {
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
            ("entity", told(open.entity, entity.as_str())),
            ("part", property.map(|p| part(p))),
            ("constraint", constraint.and_then(text)),
            ("at", at.and_then(|t| told(open.place, t.as_str()))),
        ]));
    }
    Some(Json::List(out))
}

/// A refusal at the door. A fault carries the request's number (D-240).
pub fn refused(r: &Refusal, request: u64) -> (u16, Json) {
    let fault = matches!(
        r.code,
        crate::Code::SystemError | crate::Code::RecordingUnknown
    );
    let body = object([
        ("outcome", text(if fault { "fault" } else { "refused" })),
        ("code", text(r.code.word())),
        ("again", text(r.code.again())),
        ("wait", r.code.wait().map(|s| Json::Text(s.to_string()))),
        ("message", Some(object([("text", text(&r.why))]))),
        ("request", fault.then(|| Json::Text(request.to_string()))),
    ]);
    (r.code.status(), body)
}

/// No page at that address, an entity that is not there, and one closed to
/// the reader: the same answer exactly, as of one closed (D-186).
pub fn closed() -> (u16, Json) {
    nothing("there is no such page, or it is closed to you")
}

pub(crate) fn nothing(why: &str) -> (u16, Json) {
    let body = object([
        ("outcome", text("closed")),
        ("code", text("closed")),
        ("again", text("person_needed")),
        ("message", Some(object([("text", text(why))]))),
    ]);
    (404, body)
}
