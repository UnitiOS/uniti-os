//! **What the page shows of a proposal** (doors 11 and 12; D-173, D-178,
//! D-375; F-65): who proposes, every fact the action would record, and what
//! it takes the place of, as the read gate released it to the one who
//! approves. **It is written once, here**: what the page is given is what the
//! fingerprint is taken of, and that fingerprint is kept with the approval.

use kernel::{Id, Value};
use read_gate::door_6::{CardWords, Change, Claims, How, Leaves, Named, Proposal, Put, Touches};
use shared::json::Json;
use write_gate::door_1::{Content, One, Part, Sent};

use crate::confirming::{Words, words};

/// Of the kind "approve": the parts of its call.
const APPROVAL: &str = "approval";
const PROPOSAL: &str = "proposal";
/// The part identity states itself, of what its page showed.
pub(crate) const CONFIRMATION: &str = "confirmation";

/// The proposal an act approves, where the act says nothing its page would
/// not show; put in the one form it is recorded in.
pub(crate) fn understood(sent: &mut Sent) -> Option<Id> {
    let Content::Call(call) = &mut sent.content else {
        return None;
    };
    if call.valid.is_some() || sent.approver.is_some() {
        return None;
    }
    let plain = |one: &One| {
        let more = one.new || one.concept.is_some() || one.within.is_some();
        !more && one.given.is_empty()
    };
    let known = |name: &String| [APPROVAL, PROPOSAL].contains(&name.as_str());
    let [one] = &call.entities.get(PROPOSAL)?[..] else {
        return None;
    };
    let approval = call.entities.get(APPROVAL);
    // The approval is made by the write gate: a client says nothing of it.
    let nothing = |of: &Vec<One>| matches!(&of[..], [a] if plain(a) && a.id.is_none());
    if !plain(one) || !approval.is_none_or(nothing) || !call.entities.keys().all(known) {
        return None;
    }
    let proposal = one.id.clone()?;
    call.entities
        .insert(APPROVAL.to_owned(), vec![One::default()]);
    Some(proposal)
}

/// The approval names what was shown (F-11).
pub(crate) fn confirmed(sent: &mut Sent, shown: &str) {
    let Content::Call(call) = &mut sent.content else {
        return;
    };
    for one in call.entities.get_mut(APPROVAL).into_iter().flatten() {
        let shown = Value::Text {
            text: shown.to_owned(),
            lang: None,
        };
        one.given
            .insert(CONFIRMATION.to_owned(), Part::Value(shown));
    }
}

fn text(of: &str) -> Json {
    Json::Text(of.to_owned())
}

fn object<const N: usize>(parts: [(&str, Option<Json>); N]) -> Json {
    let there = parts
        .into_iter()
        .filter_map(|(k, v)| Some((k.to_owned(), v?)));
    Json::Object(there.collect())
}

fn label(of: &CardWords) -> Json {
    let Words { text: of, language } = words(of).0;
    object([
        ("text", Some(text(&of))),
        ("language", language.as_deref().map(text)),
    ])
}

/// `name`: left out where it has none. `claims`: that name is only what it
/// calls itself; `from`, where it comes from, left out where that is closed.
fn named(of: &Named) -> Json {
    let title = of.title.as_deref().filter(|t| !t.trim().is_empty());
    let claims = |c: &Claims| object([("from", c.from.as_deref().map(text))]);
    object([
        ("concept", Some(label(&of.concept))),
        ("name", title.map(text)),
        ("claims", of.claims.as_ref().map(claims)),
        ("id", Some(text(of.id.as_str()))),
    ])
}

/// An object of one kind, as the module text writes a value, but for what is
/// named by its words.
fn put(of: &Put) -> Json {
    let one = |key: &str, of: Json| object([(key, Some(of))]);
    match of {
        Put::Value(Value::Text { text: of, lang }) => object([
            ("text", Some(text(of))),
            ("language", lang.as_deref().map(text)),
        ]),
        Put::Value(Value::Number { number, unit }) => object([
            ("number", Some(text(number))),
            ("unit", unit.as_deref().map(text)),
        ]),
        Put::Value(Value::YesNo(x)) => one("yes_no", Json::YesNo(*x)),
        Put::Value(Value::Date(d)) => one("date", text(d)),
        Put::Value(Value::Instant(i)) => one("instant", text(i)),
        // Named by their words, below; told as they are written, if ever.
        Put::Value(Value::Choice(c)) => one("text", text(c)),
        Put::Value(Value::Reference(id)) => one("text", text(id.as_str())),
        Put::Choice(address, card) => {
            let last = address.rsplit('/').next().unwrap_or(address);
            let named = || object([("text", Some(text(&last.replace('_', " "))))]);
            one("choice", card.as_ref().map_or_else(named, label))
        }
        Put::Entity(of) => one("entity", named(of)),
        Put::New(of) => one("new", named(of)),
    }
}

/// Of what holds afterwards: `another`, with its `value` where it can be
/// read; `nothing`; of many values, `not_this` or `still`.
fn leaves(of: &Leaves) -> Json {
    let (what, value) = match of {
        Leaves::Another(value) => ("another", value.as_ref().map(put)),
        Leaves::Nothing => ("nothing", None),
        Leaves::NotThis => ("not_this", None),
        Leaves::Still => ("still", None),
    };
    object([("what", Some(text(what))), ("value", value)])
}

fn change(of: &Change) -> Json {
    let how = match of.how {
        How::Given => "given",
        How::Replaced => "replaced",
        How::Ended => "ended",
        How::Corrected => "corrected",
        How::Retracted => "retracted",
    };
    object([
        ("label", Some(label(&of.label))),
        ("how", Some(text(how))),
        ("value", of.value.as_ref().map(put)),
        ("was", of.was.as_ref().map(put)),
        ("from", of.from.as_ref().map(|t| text(t.as_str()))),
        ("leaves", of.leaves.as_ref().map(leaves)),
    ])
}

fn touches(of: &Touches) -> Json {
    object([
        ("of", Some(named(&of.of))),
        ("new", Some(Json::YesNo(of.new))),
        (
            "changes",
            Some(Json::List(of.changes.iter().map(change).collect())),
        ),
    ])
}

/// All the page shows of it, but for the words of the act and who confirms.
pub(crate) fn written(of: &Proposal) -> Json {
    object([
        ("agent", Some(named(&of.agent))),
        ("proposed", Some(text(of.proposed.as_str()))),
        ("name", of.name.as_deref().map(text)),
        ("reason", of.reason.as_deref().map(text)),
        (
            "touches",
            Some(Json::List(of.touches.iter().map(touches).collect())),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use write_gate::door_1::Call;

    use super::*;

    fn sent(entities: Vec<(&str, One)>) -> Sent {
        let id = Id::parse("11111111-1111-4111-8111-111111111111").expect("an identifier");
        let entities = entities
            .into_iter()
            .map(|(k, one)| (k.to_owned(), vec![one]));
        Sent {
            actor: id,
            task: None,
            approver: None,
            source: "test".into(),
            request_key: None,
            name: None,
            reason: None,
            confidence: None,
            authority: None,
            attachments: Vec::new(),
            content: Content::Call(Call {
                kind: "uniti-base/approvals/approve".into(),
                valid: None,
                entities: entities.collect(),
            }),
        }
    }

    #[test]
    fn an_act_that_says_more_than_which_proposal_is_not_understood() {
        let id = Id::parse("22222222-2222-4222-8222-222222222222").expect("an identifier");
        let which = || One {
            id: Some(id.clone()),
            ..One::default()
        };
        for good in [
            vec![(PROPOSAL, which())],
            vec![(PROPOSAL, which()), (APPROVAL, One::default())],
        ] {
            assert_eq!(understood(&mut sent(good)), Some(id.clone()));
        }
        // A fingerprint of the client's own would stand for what was shown.
        let own = One {
            given: BTreeMap::from([(
                CONFIRMATION.to_owned(),
                Part::Value(Value::Text {
                    text: "sha256:1".into(),
                    lang: None,
                }),
            )]),
            ..One::default()
        };
        for bad in [
            vec![],
            vec![(PROPOSAL, One::default())],
            vec![(PROPOSAL, which()), (APPROVAL, own)],
            vec![(PROPOSAL, which()), (APPROVAL, which())],
            vec![(PROPOSAL, which()), ("more", One::default())],
        ] {
            assert_eq!(understood(&mut sent(bad)), None);
        }
        let mut dated = sent(vec![(PROPOSAL, which())]);
        if let Content::Call(call) = &mut dated.content {
            call.valid = kernel::Time::parse("2026-01-01");
        }
        assert_eq!(understood(&mut dated), None);
    }
}
