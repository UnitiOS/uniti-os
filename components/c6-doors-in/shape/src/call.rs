//! What comes in: a call of a kind of action, and a request for a page.

use std::collections::BTreeMap;

use kernel::{Id, Time};
use presentation::door_1::{Address, Link};
use shared::json::Json;
use write_gate::door_1::{Call, Content, One, Part, Sent};

use crate::value::{entity, nfc, value};
use crate::{Refusal, unread};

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

fn json(body: &[u8]) -> Result<Json, Refusal> {
    let text = std::str::from_utf8(body).map_err(|_| unread("the body is not UTF-8"))?;
    // The reader's words name a place and a rule, never what stands there.
    shared::json::read(text).map_err(|e| unread(e.to_string()))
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
const WORDS: usize = 200;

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
/// from who was recognised, never from the body.
pub fn action(kind: &str, body: &[u8], actor: &Id, source: &str) -> Result<Sent, Refusal> {
    let j = json(body)?;
    let known = ["request_key", "valid", "reason", "entities"];
    object(&j, "an action", &known)?;
    // A key made at random, so that no one's name stands in the journal,
    // where nothing is ever erased (F-31).
    let key = text(&j, "request_key")?.filter(|k| Id::parse(k).is_some());
    let key = key.ok_or_else(|| {
        unread("`request_key` is a new random UUID (version 4, small letters), one per action")
    })?;
    let valid = text(&j, "valid")?.map(|v| {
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
        reason: text(&j, "reason")?.map(nfc),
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
        action("demo/shop/sell", body.as_bytes(), &actor, "trial")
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
