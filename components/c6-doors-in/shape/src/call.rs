//! What comes in: a call of a kind of action, and a request for a page.

use std::collections::BTreeMap;

use kernel::{Id, Time};
use presentation::door_1::{Address, Link};
use shared::json::Json;
use write_gate::door_1::{APPROVE, Call, Content, One, Part, Proposes, Sent};

use crate::envelope::{message, ours};
use crate::value::{entity, nfc, value};
use crate::{Code, Refusal, unread};

/// A request for a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// None: the page a person begins at.
    pub page: Option<Link>,
    /// The page of a list: the last entity of the page before.
    pub after: Option<Id>,
    /// The words a list is searched by.
    pub search: Option<String>,
}

/// What one action holds at most: each entity named is one, and each value
/// given is one more (C6, limits of mechanism; F-95).
pub const FACTS: usize = 10_000;
/// The same, of an agent.
pub const FACTS_OF_AGENT: usize = 1_000;

/// Far more parts than the largest action is written with: a fact takes less
/// than ten. **It is for one action**: "submit several", once it is built, is
/// counted and read one by one.
const PARTS: usize = 10 * FACTS;

/// A body of too many parts is refused before it is read: reading 10 MB of
/// them takes many times what counting them does, and everybody waits
/// meanwhile. A long text is one part.
pub(crate) fn few(body: &[u8]) -> Result<(), Refusal> {
    let (mut parts, mut inside, mut signs) = (0, false, body.iter());
    while let Some(sign) = signs.next() {
        match sign {
            b'"' => inside = !inside,
            b'\\' if inside => _ = signs.next(),
            b',' | b'[' | b'{' if !inside => parts += 1,
            _ => {}
        }
    }
    match parts > PARTS {
        true => Err(large(format!("a request holds at most {PARTS} parts"))),
        false => Ok(()),
    }
}

fn large(why: String) -> Refusal {
    let code = Code::TooLarge;
    Refusal { code, why }
}

fn json(body: &[u8]) -> Result<Json, Refusal> {
    few(body)?;
    let text = std::str::from_utf8(body).map_err(|_| unread("the body is not UTF-8"))?;
    // The reader's words name a place and a rule, never what stands there.
    shared::json::read(text).map_err(|e| unread(e.to_string()))
}

/// What a door that reads is given: the same, whole, as a tool of MCP.
///
/// # Errors
/// It is no JSON of ours, or too much.
pub fn given(body: &[u8]) -> Result<Json, Refusal> {
    few(body)?;
    match message(body) {
        Some(j) => ours(&j),
        None => json(body),
    }
}

/// An object with these parts and no other: one not known is refused, so
/// that nothing sent is passed over in silence.
pub(crate) fn object<'j>(
    j: &'j Json,
    what: &str,
    known: &[&str],
) -> Result<&'j [(String, Json)], Refusal> {
    let parts = j.as_object();
    let parts = parts.ok_or_else(|| unread(format!("{what} is an object")))?;
    match parts.iter().all(|(k, _)| known.contains(&k.as_str())) {
        true => Ok(parts),
        false => Err(unread(format!("{what} has only: {}", known.join(", ")))),
    }
}

pub(crate) fn text<'j>(j: &'j Json, key: &str) -> Result<Option<&'j str>, Refusal> {
    let Some(of) = j.get(key) else {
        return Ok(None);
    };
    let of = of.as_text();
    of.map(Some)
        .ok_or_else(|| unread(format!("`{key}` is a text")))
}

/// The longest text looked for: each word of it is looked for in all there is,
/// and everybody waits meanwhile.
pub(crate) const WORDS: usize = 200;

/// Words to look for.
pub(crate) fn words(j: &Json, key: &str) -> Result<Option<String>, Refusal> {
    let of = text(j, key)?.map(|s| s.trim().to_owned());
    match of.as_deref() {
        Some("") => Err(unread(format!("`{key}` holds no words"))),
        Some(s) if s.chars().count() > WORDS => {
            Err(unread(format!("`{key}` holds at most {WORDS} characters")))
        }
        // No text of a person holds one, and the index of search ends at it.
        Some(s) if s.contains('\0') => Err(unread(format!(
            "`{key}` holds a character that is no writing"
        ))),
        _ => Ok(of),
    }
}

/// One action at the door of its kind: the call of the module text (D-196,
/// point 1), with a reason and its request key. `actor` and `source` come
/// from who was recognised, never from the body. `most`: how much it may
/// hold ([`FACTS`]), counted before any of it is looked at.
pub fn action(kind: &str, body: &[u8], who: (&Id, &str), most: usize) -> Result<Sent, Refusal> {
    called(kind, &json(body)?, who, most)
}

/// The same action, proposed by an agent under its task, both from its login
/// (F-62, F-72): its person approves it, and nobody it names. `given`: as a
/// tool is given it, and it holds as much as one of an agent may (F-95).
///
/// # Errors
/// As [`action`].
pub fn proposal(
    kind: &str,
    given: &Json,
    (agent, task): (&Id, &Id),
    source: &str,
) -> Result<Sent, Refusal> {
    let mut sent = called(kind, given, (agent, source), FACTS_OF_AGENT)?;
    sent.task = Some(task.clone());
    if let Content::Call(call) = sent.content {
        sent.content = Content::Propose(Box::new(Proposes {
            call,
            reason: sent.reason.take(),
            ..Proposes::default()
        }));
    }
    Ok(sent)
}

/// The approval of what waits, as its person's client asks for a link to it:
/// it says which, and nothing else.
pub fn approval(proposal: &Id, person: &Id, source: &str) -> Sent {
    let of = One {
        id: Some(proposal.clone()),
        ..One::default()
    };
    Sent {
        actor: person.clone(),
        task: None,
        approver: None,
        source: source.to_owned(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Call(Call {
            kind: APPROVE.to_owned(),
            valid: None,
            entities: [("proposal".to_owned(), vec![of])].into(),
        }),
    }
}

fn called(
    kind: &str,
    j: &Json,
    (actor, source): (&Id, &str),
    most: usize,
) -> Result<Sent, Refusal> {
    let known = ["request_key", "valid", "reason", "entities"];
    object(j, "an action", &known)?;
    if facts(j) > most {
        return Err(large(format!(
            "one action holds at most {most} entities and values together"
        )));
    }
    // A key made at random, so that no one's name stands in the journal,
    // where nothing is ever erased (F-31).
    let key = text(j, "request_key")?.filter(|k| Id::parse(k).is_some());
    let key = key.ok_or_else(|| {
        unread("`request_key` is a new random UUID (version 4, small letters), one per action")
    })?;
    let valid = text(j, "valid")?.map(|v| {
        Time::parse(v).ok_or_else(|| unread("`valid` is a date, or an instant with its offset"))
    });
    let mut entities = BTreeMap::new();
    if let Some(of) = j.get("entities") {
        let of = of.as_object();
        for (name, given) in of.ok_or_else(|| unread("`entities` is an object"))? {
            let Json::List(given) = given else {
                return Err(unread("each of `entities` is a list of those given"));
            };
            let given: Result<Vec<One>, Refusal> = given.iter().map(one).collect();
            entities.insert(name.clone(), given?);
        }
    }
    Ok(Sent {
        actor: actor.clone(),
        task: None,
        approver: None,
        source: source.to_owned(),
        request_key: Some(key.to_owned()),
        name: None,
        reason: text(j, "reason")?.map(nfc),
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Call(Call {
            kind: kind.to_owned(),
            valid: valid.transpose()?,
            entities,
        }),
    })
}

/// How much an action holds, whatever it is written as: a list with nothing
/// in it is one too, for it is looked at.
fn facts(action: &Json) -> usize {
    let list = |j: &Json| match j {
        Json::List(of) => of.len().max(1),
        _ => 1,
    };
    let values = |entity: &Json| {
        let given = entity.get("given").and_then(Json::as_object);
        given.map_or(0, |g| g.iter().map(|(_, of)| list(of)).sum())
    };
    let entities = action.get("entities").and_then(Json::as_object);
    let of = entities.into_iter().flatten().map(|(_, named)| {
        let within: usize = match named {
            Json::List(all) => all.iter().map(values).sum(),
            _ => 0,
        };
        list(named) + within
    });
    of.sum()
}

fn one(j: &Json) -> Result<One, Refusal> {
    let known = ["id", "new", "concept", "within", "given"];
    object(j, "an entity given", &known)?;
    let mut given = BTreeMap::new();
    if let Some(parts) = j.get("given") {
        let parts = parts.as_object();
        for (name, of) in parts.ok_or_else(|| unread("`given` is an object"))? {
            given.insert(name.clone(), part(of)?);
        }
    }
    Ok(One {
        id: text(j, "id")?.map(entity).transpose()?,
        new: match j.get("new") {
            None => false,
            Some(Json::YesNo(x)) => *x,
            Some(_) => return Err(unread("`new` is true or false")),
        },
        concept: text(j, "concept")?.map(str::to_owned),
        within: text(j, "within")?.map(entity).transpose()?,
        given,
    })
}

/// One value, a list of them, or a property the caller names and its value
/// (D-397).
fn part(j: &Json) -> Result<Part, Refusal> {
    if let Json::List(of) = j {
        let of: Result<_, Refusal> = of.iter().map(value).collect();
        return Ok(Part::List(of?));
    }
    if j.get("property").is_none() {
        return value(j).map(Part::Value);
    }
    object(j, "a property named", &["property", "value"])?;
    let property = text(j, "property")?.unwrap_or_default().to_owned();
    Ok(Part::Of(property, j.get("value").map(value).transpose()?))
}

/// A request for a page (D-291, D-368): the page's own link, as every page
/// names it, and which part of a list. With no `page`, the one a person
/// begins at.
pub fn page(body: &[u8]) -> Result<Asked, Refusal> {
    let j = json(body)?;
    object(&j, "a request for a page", &["page", "after", "search"])?;
    let after = text(&j, "after")?.map(entity).transpose()?;
    let search = words(&j, "search")?;
    let Some(link) = j.get("page") else {
        if after.is_some() || search.is_some() {
            return Err(unread("`after` and `search` are of a `page` named"));
        }
        return Ok(Asked {
            page: None,
            after,
            search,
        });
    };
    object(link, "`page`", &["model", "view", "on", "property"])?;
    let to = match (text(link, "model")?, text(link, "view")?) {
        (Some(a), None) => Address::Model(a.to_owned()),
        (None, Some(a)) => Address::View(a.to_owned()),
        _ => return Err(unread("`page` names one `model`, or one `view`")),
    };
    let on = text(link, "on")?;
    Ok(Asked {
        page: Some(Link {
            to,
            on: on.map(entity).transpose()?.map(|id| id.as_str().to_owned()),
            property: text(link, "property")?.map(str::to_owned),
        }),
        after,
        search,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11";

    fn sent(body: &str) -> Result<Sent, Refusal> {
        let actor = Id::parse(KEY).expect("an identifier");
        action("demo/shop/sell", body.as_bytes(), (&actor, "trial"), FACTS)
    }

    #[test]
    fn a_call_is_read_as_the_module_text_writes_it() {
        let body = format!(
            r#"{{"request_key": "{KEY}", "valid": "2026-12-01", "reason": "moved",
                "entities": {{"person": [{{"id": "{KEY}", "given": {{
                    "name": {{"text": "Budi"}},
                    "phones": [{{"text": "1"}}, {{"text": "2"}}],
                    "setting": {{"property": "a/b/c", "value": {{"yes_no": true}}}}}}}}]}}}}"#
        );
        let sent = sent(&body).expect("read");
        assert_eq!(sent.source, "trial");
        assert_eq!(sent.reason.as_deref(), Some("moved"));
        let Content::Call(call) = sent.content else {
            panic!("a call")
        };
        assert_eq!(call.kind, "demo/shop/sell");
        let given = &call.entities["person"][0].given;
        assert!(matches!(&given["name"], Part::Value(_)));
        assert!(matches!(&given["phones"], Part::List(of) if of.len() == 2));
        assert!(matches!(&given["setting"], Part::Of(p, Some(_)) if p == "a/b/c"));
    }

    #[test]
    fn what_an_action_holds_is_counted_before_it_is_looked_at() {
        let of = |entities: &str, most| {
            let body = format!(r#"{{"request_key": "{KEY}", "entities": {{{entities}}}}}"#);
            let actor = Id::parse(KEY).expect("an identifier");
            let sent = action("demo/shop/sell", body.as_bytes(), (&actor, "trial"), most);
            sent.map_err(|r| (r.code, r.why))
        };
        let list = |one: &str, n: usize| format!("[{}]", vec![one; n].join(","));
        let value = r#"{"text": "x"}"#;
        // Two entities, and three values of one of them: five.
        let five = format!(
            r#""a": [{{"id": "{KEY}"}}], "b": [{{"given": {{"c": {value}, "d": [{value}, {value}]}}}}]"#
        );
        assert!(of(&five, 5).is_ok());
        let over = of(&five, 4).expect_err("five are too many");
        assert_eq!((over.0, over.1.contains('4')), (Code::TooLarge, true));
        // Lists with nothing in them are looked at too, one by one.
        let names: Vec<_> = (0..5).map(|n| format!(r#""n{n}": []"#)).collect();
        assert!(of(&names.join(","), 4).is_err());
        let given = format!(r#""a": [{{"given": {{{}}}}}]"#, names.join(","));
        assert!(of(&given, 6).is_ok() && of(&given, 5).is_err());

        // As much as is allowed is read, written at its longest.
        let whole = format!(
            r#"{{"given": {{"a": {{"property": "a/b/c", "value": {{"number": "1", "unit": "a/b/kg"}}}}}},
                "id": "{KEY}", "new": false, "concept": "a/b/C", "within": "{KEY}"}}"#
        );
        let all = |n| format!(r#""a": {}"#, list(&whole, n));
        assert!(!matches!(
            of(&all(FACTS / 2), FACTS),
            Err((Code::TooLarge, _))
        ));
        let over = of(&all(FACTS / 2 + 1), FACTS);
        assert_eq!(over.expect_err("more than is allowed").0, Code::TooLarge);
    }

    #[test]
    fn a_body_of_too_many_parts_is_not_read() {
        let code = |body: String| page(body.as_bytes()).map_err(|r| r.code);
        let lists = |n: usize| format!(r#"{{"page": [{}]}}"#, vec!["[]"; n].join(","));
        // A list and a comma for each but the last, and the two around them.
        assert_eq!(code(lists(PARTS / 2 - 1)), Err(Code::NotReadable));
        assert_eq!(code(lists(PARTS / 2)), Err(Code::TooLarge));
        // What stands in a text is no part, whatever is escaped there.
        let text = r#"\",[{\\"#.repeat(PARTS);
        assert_eq!(few(format!(r#"["{text}"]"#).as_bytes()), Ok(()));
        assert!(few(format!(r#"["{text}", {}"#, ",".repeat(PARTS)).as_bytes()).is_err());
    }

    #[test]
    fn who_acts_and_a_key_of_ones_own_words_are_refused() {
        for body in [
            // Who acts comes from the login, never from the body.
            format!(r#"{{"request_key": "{KEY}", "actor": "{KEY}"}}"#),
            format!(r#"{{"request_key": "{KEY}", "source": "Budi"}}"#),
            // F-31: no person's writing in the journal.
            r#"{"request_key": "for-Budi"}"#.to_owned(),
            r#"{"entities": {}}"#.to_owned(),
            format!(r#"{{"request_key": "{KEY}", "valid": "yesterday"}}"#),
            format!(r#"{{"request_key": "{KEY}", "entities": {{"person": {{}}}}}}"#),
            "not JSON".to_owned(),
        ] {
            assert!(sent(&body).is_err(), "{body}");
        }
    }

    #[test]
    fn a_page_is_asked_for_by_its_link() {
        let asked = page(br#"{"page": {"model": "uniti/x/Y"}}"#).expect("read");
        assert_eq!(
            asked.page.expect("a link").to,
            Address::Model("uniti/x/Y".into())
        );
        assert_eq!(page(b"{}").expect("read").page, None);
        for body in [
            r#"{"page": {}}"#,
            r#"{"after": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11"}"#,
            r#"{"page": {"model": "a", "view": "b"}}"#,
            r#"{"page": {"model": "a", "on": "Budi"}}"#,
            r#"{"page": {"model": "a"}, "reader": "x"}"#,
        ] {
            assert!(page(body.as_bytes()).is_err(), "{body}");
        }
    }

    #[test]
    fn a_page_is_asked_for_by_its_link_and_the_part_of_its_list() {
        let read = |body: &str| page(body.as_bytes());
        let asked = read(r#"{"page": {"model": "a/b/C"}, "search": " budi "}"#).expect("read");
        assert_eq!(asked.search.as_deref(), Some("budi"));
        let asked = read(&format!(
            r#"{{"page": {{"model": "a/b/c", "on": "{KEY}", "property": "a/b/d"}}}}"#
        ));
        let link = asked.expect("read").page.expect("a page");
        assert_eq!(link.property.as_deref(), Some("a/b/d"));
        for wrong in [
            r#"{"page": {"model": "a/b/C"}, "search": "  "}"#,
            r#"{"page": {"model": "a/b/C"}, "search": "bu\u0000di"}"#,
            r#"{"search": "budi"}"#,
            r#"{"page": {"model": "a/b/C"}, "search": {"text": "budi"}}"#,
        ] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
    }
}
