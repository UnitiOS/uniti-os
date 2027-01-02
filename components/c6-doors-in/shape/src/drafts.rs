//! What the Studio asks of the drafts, and is told (F-101): a closed list of
//! steps, each a small request, and the whole draft as the answer.

use module_lifecycle::door_6::{Concept, Draft, Is, Step, Thing, Value};
use shared::json::Json;

use crate::login::{object, text, texts};
use crate::{Refusal, unread};

/// A draft by its name.
pub fn draft_of(body: &[u8]) -> Result<String, Refusal> {
    texts(body, ["module"]).map(|[module]| module)
}

/// What is asked of the drafts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drafting {
    Begin { label: String },
    Discard { module: String },
    Step { module: String, step: Step },
}

struct Parts<'a>(&'a [(String, Json)]);

impl Parts<'_> {
    fn get(&self, key: &str) -> Option<&Json> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    fn may(&self, key: &str) -> Result<Option<String>, Refusal> {
        match self.get(key) {
            None => Ok(None),
            Some(Json::Text(t)) => Ok(Some(t.clone())),
            Some(_) => Err(unread(format!("`{key}` is a text"))),
        }
    }

    fn must(&self, key: &str) -> Result<String, Refusal> {
        let given = self.may(key)?;
        given.ok_or_else(|| unread(format!("`{key}` is not given")))
    }

    fn whether(&self, key: &str) -> Result<bool, Refusal> {
        match self.get(key) {
            None => Ok(false),
            Some(Json::YesNo(is)) => Ok(*is),
            Some(_) => Err(unread(format!("`{key}` is true or false"))),
        }
    }

    fn is(&self) -> Result<Is, Refusal> {
        Ok(match self.must("is")?.as_str() {
            "text" => Is::Text,
            "number" => Is::Number,
            "money" => Is::Money,
            "date" => Is::Date,
            "yes_no" => Is::YesNo,
            "choice" => {
                let Some(Json::List(all)) = self.get("choices") else {
                    return Err(unread("`choices` is a list of texts"));
                };
                let all = all.iter().map(|c| c.as_text().map(str::to_owned));
                let all: Option<Vec<String>> = all.collect();
                Is::Choice(all.ok_or_else(|| unread("`choices` is a list of texts"))?)
            }
            "reference" => Is::Reference(self.must("to")?),
            _ => {
                return Err(unread(
                    "`is` is text, number, money, date, yes_no, choice, or reference",
                ));
            }
        })
    }
}

/// The parts that go with each `do`; one more is refused, never passed over.
const DOES: [(&str, &[&str]); 9] = [
    ("begin", &["label"]),
    ("discard", &["module"]),
    ("add_thing", &["module", "label", "means"]),
    ("say_thing", &["module", "thing", "label", "means"]),
    ("remove_thing", &["module", "thing"]),
    (
        "add_value",
        &[
            "module", "thing", "label", "means", "is", "choices", "to", "required", "personal",
        ],
    ),
    ("say_value", &["module", "value", "label", "means"]),
    ("add_choice", &["module", "value", "choice"]),
    ("remove_value", &["module", "value"]),
];

pub fn drafting(body: &[u8]) -> Result<Drafting, Refusal> {
    crate::call::few(body)?;
    let why = || unread("the body is no object of JSON");
    let body = std::str::from_utf8(body).map_err(|_| why())?;
    let body = shared::json::read(body).map_err(|_| why())?;
    let p = Parts(body.as_object().ok_or_else(why)?);
    let does = p.must("do")?;
    let Some((_, parts)) = DOES.iter().find(|(d, _)| *d == does) else {
        let all: Vec<&str> = DOES.iter().map(|(d, _)| *d).collect();
        return Err(unread(format!("`do` is one of {}", all.join(", "))));
    };
    if !p
        .0
        .iter()
        .all(|(k, _)| k == "do" || parts.contains(&k.as_str()))
    {
        let all = parts.join(", ");
        return Err(unread(format!("with this `do` are given: {all}")));
    }
    let step = match does.as_str() {
        "begin" => {
            return Ok(Drafting::Begin {
                label: p.must("label")?,
            });
        }
        "discard" => {
            return Ok(Drafting::Discard {
                module: p.must("module")?,
            });
        }
        "add_thing" => Step::AddThing {
            label: p.must("label")?,
            means: p.may("means")?,
        },
        "say_thing" => Step::SayThing {
            thing: p.must("thing")?,
            label: p.must("label")?,
            means: p.may("means")?,
        },
        "remove_thing" => Step::RemoveThing {
            thing: p.must("thing")?,
        },
        "add_value" => Step::AddValue {
            thing: p.must("thing")?,
            label: p.must("label")?,
            means: p.may("means")?,
            is: p.is()?,
            required: p.whether("required")?,
            personal: p.whether("personal")?,
        },
        "say_value" => Step::SayValue {
            value: p.must("value")?,
            label: p.must("label")?,
            means: p.may("means")?,
        },
        "add_choice" => Step::AddChoice {
            value: p.must("value")?,
            choice: p.must("choice")?,
        },
        _ => Step::RemoveValue {
            value: p.must("value")?,
        },
    };
    Ok(Drafting::Step {
        module: p.must("module")?,
        step,
    })
}

fn head(d: &Draft) -> Vec<(&'static str, Json)> {
    let mut all = vec![
        ("module", text(&d.module)),
        ("label", text(&d.label)),
        ("changed", Json::YesNo(d.changed)),
    ];
    all.extend(d.installed.as_ref().map(|v| ("installed", text(v))));
    all
}

fn value(v: &Value) -> Json {
    let (is, of) = match &v.is {
        Is::Text => ("text", None),
        Is::Number => ("number", None),
        Is::Money => ("money", None),
        Is::Date => ("date", None),
        Is::YesNo => ("yes_no", None),
        Is::Choice(all) => {
            let all = Json::List(all.iter().map(|c| text(c)).collect());
            ("choice", Some(("choices", all)))
        }
        Is::Reference(to) => ("reference", Some(("to", text(to)))),
    };
    let mut all = vec![
        ("name", text(&v.name)),
        ("label", text(&v.label)),
        ("is", text(is)),
        ("required", Json::YesNo(v.required)),
        ("personal", Json::YesNo(v.personal)),
        ("installed", Json::YesNo(v.installed)),
    ];
    all.extend(of);
    all.extend(v.means.as_ref().map(|m| ("means", text(m))));
    object(all)
}

fn thing(t: &Thing) -> Json {
    let mut all = vec![
        ("name", text(&t.name)),
        ("label", text(&t.label)),
        ("installed", Json::YesNo(t.installed)),
        ("values", Json::List(t.values.iter().map(value).collect())),
    ];
    all.extend(t.title().map(|v| ("title", text(&v.name))));
    all.extend(t.means.as_ref().map(|m| ("means", text(m))));
    object(all)
}

pub fn drafts(all: &[Draft]) -> (u16, Json) {
    let all = Json::List(all.iter().map(|d| object(head(d))).collect());
    (200, object(vec![("outcome", text("drafts")), ("of", all)]))
}

/// The whole draft; `others`: what a value may point to outside it, each
/// with its words, in the system's main language where it can.
pub fn draft(d: &Draft, others: &[Concept]) -> (u16, Json) {
    let other = |c: &Concept| {
        let label = c.label.get("en").or_else(|| c.label.values().next());
        let label = label.map_or(c.address.as_str(), String::as_str);
        object(vec![("address", text(&c.address)), ("label", text(label))])
    };
    let mut all = head(d);
    all.push(("things", Json::List(d.things.iter().map(thing).collect())));
    let lacks = d.lacks().iter().map(|l| text(l)).collect();
    let all = vec![
        ("outcome", text("draft")),
        ("draft", object(all)),
        ("lacks", Json::List(lacks)),
        ("others", Json::List(others.iter().map(other).collect())),
    ];
    (200, object(all))
}

pub fn discarded() -> (u16, Json) {
    (200, object(vec![("outcome", text("discarded"))]))
}

/// Why the step was not made, in a sentence.
pub fn not_made(why: &str) -> (u16, Json) {
    let of = vec![("outcome", text("not_made")), ("why", text(why))];
    (200, object(of))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_is_read_whole_or_refused() {
        let read = |of: &str| drafting(of.as_bytes());
        let value = r#"{"do":"add_value","module":"ideas","thing":"Idea","label":"Status",
            "is":"choice","choices":["New","Done"],"required":true}"#;
        let Ok(Drafting::Step { module, step }) = read(value) else {
            panic!("not read");
        };
        assert_eq!(module, "ideas");
        let is = Is::Choice(vec!["New".into(), "Done".into()]);
        assert_eq!(
            step,
            Step::AddValue {
                thing: "Idea".into(),
                label: "Status".into(),
                means: None,
                is,
                required: true,
                personal: false,
            }
        );
        for wrong in [
            "[]",
            r#"{"do":"sell","module":"ideas"}"#,
            r#"{"do":"begin"}"#,
            r#"{"do":"begin","label":"Ideas","module":"ideas"}"#,
            r#"{"do":"remove_thing","module":"ideas"}"#,
            r#"{"do":"add_value","module":"i","thing":"T","label":"L","is":"colour"}"#,
            r#"{"do":"add_value","module":"i","thing":"T","label":"L","is":"choice"}"#,
            r#"{"do":"add_value","module":"i","thing":"T","label":"L","is":"text","required":"yes"}"#,
        ] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
    }
}
