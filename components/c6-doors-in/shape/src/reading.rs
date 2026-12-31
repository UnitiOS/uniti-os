//! **A reading, as it is asked and as it is told** (D-198; F-35, point 4):
//! the same for every door that reads. What is asked is read strictly, as a
//! call is; what is told is what the read gate released, and nothing more.

use kernel::{Id, Time};
use read_gate::door_1::{Cell, Entity, List, Scope, Shown, Value};
use shared::json::Json;
use shared::written::write_instant;

use crate::answer::{object, text};
use crate::call::{object as only, text as said, words};
use crate::tools::{Finds, What};
use crate::value::entity;
use crate::{Code, Refusal, unread};

/// How many entities a page of a list has: where it is not said, and at most.
const PAGE: usize = 50;
const PAGE_AT_MOST: usize = 500;
/// How many properties are named: an answer holds each, for every entity.
pub(crate) const NAMED: usize = 100;
/// And how long a name is, which an answer repeats. The standard has no
/// longest address; none is near this, and one that were is still told where
/// no property is named.
pub(crate) const NAME: usize = 200;
/// The most cells of one answer, its entities times the properties of each:
/// a small question had drawn an answer of 250 MB.
const CELLS: usize = 5_000;

/// One reading of a concept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reads {
    pub asks: Asks,
    /// None named: the reading's own choice.
    pub properties: Option<Vec<String>>,
    pub at: Points,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asks {
    Read {
        entity: Id,
    },
    List {
        part: Part,
    },
    Referring {
        entity: Id,
        by: Option<String>,
        part: Part,
    },
}

/// Which part of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub after: Option<Id>,
    /// How many are asked for, where it is said.
    pub most: Option<usize>,
}

impl Part {
    /// How many entities a page holds, with so many cells for each: what is
    /// asked for, or as many of the usual page as an answer holds.
    ///
    /// # Errors
    /// More than one answer holds.
    pub fn page(&self, cells: usize) -> Result<usize, Refusal> {
        let hold = CELLS / cells.max(1);
        let most = self.most.unwrap_or(PAGE.min(hold));
        if (1..=hold).contains(&most) {
            return Ok(most);
        }
        Err(unread(format!(
            "one answer holds at most {CELLS} values, its entities times the properties of \
             each: name fewer properties, or ask for fewer entities"
        )))
    }
}

/// The points of asking (D-198), where they are said.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Points {
    pub valid: Option<Time>,
    /// As written, and in seconds.
    pub known: Option<(String, i64)>,
}

/// A search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Searches {
    pub concept: String,
    pub text: String,
    pub properties: Option<Vec<String>>,
}

fn properties(j: &Json) -> Result<Option<Vec<String>>, Refusal> {
    let wrong = || unread("`properties` is a list of addresses, each a text");
    let all = match j.get("properties") {
        None => return Ok(None),
        Some(Json::List(all)) => all,
        Some(_) => return Err(wrong()),
    };
    if all.len() > NAMED {
        return Err(unread(format!("`properties` names at most {NAMED}")));
    }
    // Nothing else is given back for each entity: a sign that JSON writes
    // with six would make an answer six times as long.
    let sign = |b: u8| b.is_ascii_alphanumeric() || b"/_-".contains(&b);
    let other = |p: &str| p.len() > NAME || !p.bytes().all(sign);
    if all.iter().filter_map(Json::as_text).any(other) {
        return Err(unread(format!(
            "an address has at most {NAME} signs, each a letter, a digit, `/`, `_`, or `-`"
        )));
    }
    let all = all.iter().map(|p| p.as_text().map(str::to_owned));
    all.collect::<Option<_>>().map(Some).ok_or_else(wrong)
}

fn identifier(j: &Json, key: &str) -> Result<Option<Id>, Refusal> {
    said(j, key)?.map(entity).transpose()
}

/// # Errors
/// It is not as the tool's own schema says.
pub fn reads(what: What, j: &Json) -> Result<Reads, Refusal> {
    let known: &[&str] = match what {
        What::Read => &["entity", "properties", "valid", "known"],
        What::List => &["properties", "after", "most", "valid", "known"],
        What::Referring => &[
            "entity",
            "by",
            "properties",
            "after",
            "most",
            "valid",
            "known",
        ],
    };
    only(j, "what this is given", known)?;
    let entity = || {
        let of = identifier(j, "entity")?;
        of.ok_or_else(|| unread("`entity` says which, by its identifier"))
    };
    let part = || {
        let most = said(j, "most")?.map(|m| {
            let number = m.parse().ok().filter(|n| (1..=PAGE_AT_MOST).contains(n));
            // Written one way.
            let number = number.filter(|n| n.to_string() == m);
            number.ok_or_else(|| {
                unread(format!(
                    "`most` is a whole number from 1 to {PAGE_AT_MOST}, written as text"
                ))
            })
        });
        Ok::<_, Refusal>(Part {
            after: identifier(j, "after")?,
            most: most.transpose()?,
        })
    };
    let asks = match what {
        What::Read => Asks::Read { entity: entity()? },
        What::List => Asks::List { part: part()? },
        What::Referring => {
            let (by, part) = (said(j, "by")?.map(str::to_owned), part()?);
            if by.is_none() && (part.after.is_some() || j.get("most").is_some()) {
                let why = "`after` and `most` are of one property, named in `by`";
                return Err(unread(why));
            }
            let entity = entity()?;
            Asks::Referring { entity, by, part }
        }
    };
    let valid = said(j, "valid")?.map(|v| {
        let why = "`valid` is a date, or an instant with its offset";
        Time::parse(v).ok_or_else(|| unread(why))
    });
    let known = said(j, "known")?.map(|k| {
        let why = "`known` is an instant with its offset";
        let seconds = shared::written::instant_seconds(k);
        seconds
            .map(|s| (k.to_owned(), s))
            .ok_or_else(|| unread(why))
    });
    Ok(Reads {
        asks,
        properties: properties(j)?,
        at: Points {
            valid: valid.transpose()?,
            known: known.transpose()?,
        },
    })
}

/// # Errors
/// As [`reads`].
pub fn nothing(j: &Json) -> Result<(), Refusal> {
    only(j, "what this is given", &[]).map(|_| ())
}

/// # Errors
/// As [`reads`].
pub fn searches(j: &Json) -> Result<Searches, Refusal> {
    only(j, "a search", &["concept", "text", "properties"])?;
    let concept = said(j, "concept")?.ok_or_else(|| unread("`concept` says of which concept"))?;
    Ok(Searches {
        concept: concept.to_owned(),
        text: words(j, "text")?.ok_or_else(|| unread("`text` says which words"))?,
        properties: properties(j)?,
    })
}

/// # Errors
/// As [`reads`].
pub fn finds(j: &Json) -> Result<Finds, Refusal> {
    only(j, "what this is given", &["words", "after"])?;
    Ok(Finds {
        words: words(j, "words")?,
        after: said(j, "after")?.map(str::to_owned),
    })
}

/// The joint way: which reading, and what that one is given.
///
/// # Errors
/// As [`reads`].
pub fn joint(j: &Json) -> Result<(String, What, Json), Refusal> {
    only(j, "what this is given", &["address", "what", "with"])?;
    let address = said(j, "address")?.ok_or_else(|| unread("`address` says which concept"))?;
    let what = said(j, "what")?.and_then(What::of);
    let what = what.ok_or_else(|| unread("`what` is one of: read, list, referring"))?;
    let with = j.get("with").cloned();
    let with = with.unwrap_or(Json::Object(Vec::new()));
    Ok((address.to_owned(), what, with))
}

/// The joint way to propose: which kind of action, and what that one is given.
///
/// # Errors
/// As [`reads`].
pub fn proposes(j: &Json) -> Result<(String, Json), Refusal> {
    only(j, "what this is given", &["address", "with"])?;
    let address = said(j, "address")?;
    let address = address.ok_or_else(|| unread("`address` says which kind of action"))?;
    let with = j.get("with").cloned();
    let with = with.ok_or_else(|| unread("`with` is what that action is given"))?;
    Ok((address.to_owned(), with))
}

/// The points of asking an answer was read at (D-198), as a page says them.
#[derive(Clone, Copy, Debug)]
pub struct Head<'a> {
    pub valid: &'a str,
    pub known: &'a str,
    /// Whether both are the time it was asked.
    pub now: bool,
    /// The number of the request, told of what failed (D-240).
    pub request: u64,
}

/// What an agent in a chat may do, with no workflow (D-180, F-66).
const MAY: &str = "You read what your person may see, but never the value of a property that is \
                   personal: it is told as closed. You record nothing yourself: what you propose is \
                   recorded once your person approves it, at the link the answer holds. You \
                   change nothing personal of who is there already. No brief and no limits \
                   are set for a task in a chat. At its end you are no longer recognised, and your \
                   person allows you again.";

/// "As far as you may see": of every answer (D-186).
pub fn scope() -> Json {
    words_of("As far as you may see.")
}

fn words_of(of: &str) -> Json {
    object([("text", text(of))])
}

impl Head<'_> {
    fn over(&self, of: Scope, parts: Vec<(&str, Json)>) -> Json {
        let times = object([
            ("valid", text(self.valid)),
            ("known", text(self.known)),
            ("now", Some(Json::YesNo(self.now))),
        ]);
        let Scope::AsFarAsYouMaySee = of;
        let head = [("times", times), ("scope", scope())];
        let all = head.into_iter().chain(parts);
        Json::Object(all.map(|(k, v)| (k.to_owned(), v)).collect())
    }

    /// One entity.
    pub fn one(&self, of: &Entity, scope: Scope) -> Json {
        self.over(scope, vec![("entity", self.entity(of))])
    }

    /// The task an agent works under (D-200, point 4), its end, and how long
    /// it still lives. `None`: the task itself is closed to it, which says
    /// nothing of its end.
    ///
    /// *Not yet:* a brief, a subject, and limits with their use so far. They
    /// are of a workflow, and a task in a chat has none.
    pub fn my_task(&self, of: Option<&Entity>, (until, now): (i64, i64)) -> Json {
        let task = of.map_or_else(|| self.cell(&Cell::Closed), |of| self.entity(of));
        let left = (until - now).max(0).to_string();
        let end = write_instant(until, 0).unwrap_or_default();
        let ends = [("at", text(&end)), ("seconds_left", text(&left))];
        let parts = vec![
            ("task", task),
            ("ends", object(ends)),
            ("limits", Json::List(Vec::new())),
            ("may", words_of(MAY)),
        ];
        self.over(Scope::AsFarAsYouMaySee, parts)
    }

    /// A page of a list. `on`: whether there is a next page to ask for.
    pub fn list(&self, of: &List, on: bool) -> Json {
        self.over(of.scope, self.listed(of, on))
    }

    /// What refers to an entity, by each property.
    pub fn referring(&self, entity: &Id, by: &[(&str, List)]) -> Json {
        let scope = by.first().map_or(Scope::AsFarAsYouMaySee, |(_, l)| l.scope);
        let by = by.iter().map(|(property, list)| {
            let property = Json::Text((*property).to_owned());
            let parts = std::iter::once(("property", property)).chain(self.listed(list, true));
            Json::Object(parts.map(|(k, v)| (k.to_owned(), v)).collect())
        });
        let of = vec![
            ("entity", Json::Text(entity.as_str().to_owned())),
            ("by", Json::List(by.collect())),
        ];
        self.over(scope, of)
    }

    fn listed(&self, of: &List, on: bool) -> Vec<(&'static str, Json)> {
        let all = of.of.iter().map(|e| self.entity(e)).collect();
        let mut parts = vec![
            ("entities", Json::List(all)),
            ("more", Json::YesNo(of.more)),
        ];
        let last = of.of.last().filter(|_| of.more && on);
        parts.extend(last.map(|e| ("after", Json::Text(e.id.as_str().to_owned()))));
        if of.closed {
            // Never told as nothing found (F-66, 2).
            let why = "What this was asked by is closed to you, in part or whole.";
            parts.push(("signal", signal("closed", "person_needed", why, None)));
        }
        parts
    }

    fn entity(&self, of: &Entity) -> Json {
        let concepts = of.concepts.iter().map(|c| Json::Text(c.clone()));
        let properties = of.properties.iter();
        let properties = properties.map(|(p, c)| (p.clone(), self.cell(c)));
        // The name of an agent, or of its client, is never told as anything
        // but its own claim (F-74, F-90).
        let claims = of.claims.as_ref().map(|c| {
            object([
                ("property", text(&*c.name)),
                ("from", c.from.as_deref().and_then(text)),
                ("signal", c.from.is_none().then(closed)),
                ("text", text("This is what it calls itself.")),
            ])
        });
        object([
            ("id", text(of.id.as_str())),
            ("concepts", Some(Json::List(concepts.collect()))),
            ("properties", Some(Json::Object(properties.collect()))),
            ("claims", claims),
        ])
    }

    /// **Never empty in silence** (D-25, D-102): values, that there are none,
    /// or a signal: closed, not computable and why, or a fault.
    fn cell(&self, of: &Cell) -> Json {
        let fault = || {
            let why = "Could not be computed: a fault of the system.";
            let of = signal("system_error", "as_is", why, None);
            let Json::Object(mut of) = of else { return of };
            let number = Json::Text(self.request.to_string());
            of.push(("request".into(), number));
            object([("signal", Some(Json::Object(of)))])
        };
        match of {
            Cell::Closed => object([("signal", Some(closed()))]),
            Cell::NotComputable(reason) => {
                let why = format!("Cannot be computed: {}.", reason.written());
                let reason = Some(reason.written());
                let of = signal("not_computable", "person_needed", &why, reason);
                object([("signal", Some(of))])
            }
            Cell::Failed => fault(),
            Cell::Shown(shown) => {
                let mut all = Vec::new();
                match values(shown, &mut all) {
                    // No value of a property is of such a form.
                    None => fault(),
                    Some(()) if all.is_empty() => object([("empty", Some(Json::YesNo(true)))]),
                    Some(()) => object([("values", Some(Json::List(all)))]),
                }
            }
        }
    }
}

fn closed() -> Json {
    signal("closed", "person_needed", "Closed to you.", None)
}

fn signal(code: &str, again: &str, why: &str, reason: Option<&str>) -> Json {
    object([
        ("code", text(code)),
        ("again", text(again)),
        ("reason", reason.and_then(text)),
        ("text", Some(words_of(why))),
    ])
}

fn values(of: &Shown, out: &mut Vec<Json>) -> Option<()> {
    match of {
        Shown::Value(v) => out.extend(value(v)?),
        // It refers to something, and not to what.
        Shown::Closed => out.push(object([("signal", Some(closed()))])),
        Shown::List { of, .. } => {
            for v in of {
                values(v, out)?;
            }
        }
        Shown::Record(_) => return None,
    }
    Some(())
}

/// `IDR/day`, as a call writes it.
fn unit(shown: &str) -> Option<Json> {
    let parts = shared::unit::shown(shown)?.into_iter();
    let parts = parts.map(|(code, p)| (code.to_owned(), Json::Text(p.to_string())));
    Some(Json::Object(parts.collect()))
}

/// A value as it is written in a call (F-50), so that what is read can be
/// sent back as it is. `Some(None)`: there is none.
fn value(of: &Value) -> Option<Option<Json>> {
    let one = |kind: &str, of: String| Json::Object(vec![(kind.to_owned(), Json::Text(of))]);
    Some(Some(match of {
        Value::Empty => return Some(None),
        Value::Text { text, .. } if text.is_empty() => return Some(None),
        Value::Text { text: of, lang } => object([
            ("text", text(&**of)),
            ("lang", lang.as_ref().and_then(|l| text(&**l))),
        ]),
        Value::YesNo(x) => object([("yes_no", Some(Json::YesNo(*x)))]),
        Value::Number(n) => {
            let unit = match n.unit.is_none() {
                true => None,
                false => Some(unit(&n.unit.to_string())?),
            };
            object([("number", text(n.value.to_string())), ("unit", unit)])
        }
        Value::Time(t) => {
            let kind = match t {
                read_gate::door_1::Time::Date(_) => "date",
                read_gate::door_1::Time::Instant(_) => "instant",
            };
            one(kind, t.to_string())
        }
        Value::Choice(address) | Value::Kind(address) => one("choice", address.to_string()),
        Value::Entity(id) => one("entity", id.as_str().to_owned()),
        Value::Range(_) | Value::Record(_) | Value::Collection(_) | Value::Action => return None,
    }))
}

/// What would be known at a time that has not come (D-101).
pub fn in_future() -> Refusal {
    Refusal {
        code: Code::TimeInFuture,
        why: "`known` is after the present: what will be known then is not known yet".into(),
    }
}

/// Nothing is there, or it is closed: which of the two is never told (D-186).
pub fn not_there() -> (u16, Json) {
    crate::answer::nothing("it is not there, or it is closed to you")
}

#[cfg(test)]
mod tests;
