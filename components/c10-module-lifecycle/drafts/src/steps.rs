//! **The steps a draft is changed by**: a closed list (D-164, point 4), each
//! refused whole with its reason, in a sentence for who makes it.

use std::collections::BTreeSet;

use unicode_normalization::UnicodeNormalization;

use crate::draft::{Draft, Is, Thing, Value};
use crate::written::names;

/// Far more than a page of a module shows well.
pub const MOST_THINGS: usize = 20;
pub const MOST_VALUES: usize = 40;
const MOST_CHOICES: usize = 50;
/// The longest label, and the longest sentence of what something means.
const LABEL: usize = 60;
const MEANS: usize = 500;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    AddThing {
        label: String,
        means: Option<String>,
    },
    /// Its words alone: what it is called in the module stays.
    SayThing {
        thing: String,
        label: String,
        means: Option<String>,
    },
    RemoveThing {
        thing: String,
    },
    AddValue {
        thing: String,
        label: String,
        means: Option<String>,
        is: Is,
        required: bool,
        personal: bool,
    },
    SayValue {
        value: String,
        label: String,
        means: Option<String>,
    },
    /// One more choice, after the others.
    AddChoice {
        value: String,
        choice: String,
    },
    RemoveValue {
        value: String,
    },
}

/// Why a step was not made: a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrong(pub String);

fn wrong<T>(why: impl Into<String>) -> Result<T, Wrong> {
    Err(Wrong(why.into()))
}

/// A name of the form of `like_this` from a label, or none where nothing in
/// it can be written so.
pub(crate) fn plain(label: &str, between: char) -> Option<String> {
    let mut out = String::new();
    for c in label.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with(between) {
            out.push(between);
        }
    }
    let out = out.trim_end_matches(between);
    let begins = out.starts_with(|c: char| c.is_ascii_lowercase());
    begins.then(|| out.to_owned())
}

/// `LikeThis`.
fn grand(label: &str) -> Option<String> {
    let plain = plain(label, '_')?;
    let parts = plain.split('_').map(|p| {
        let (first, rest) = p.split_at(1);
        format!("{}{rest}", first.to_ascii_uppercase())
    });
    Some(parts.collect())
}

fn words(of: &str, most: usize, what: &str) -> Result<String, Wrong> {
    let of = of.split_whitespace().collect::<Vec<_>>().join(" ");
    // As every text of a module is (`module.1`).
    let of: String = of.nfc().collect();
    if of.is_empty() {
        return wrong(format!("{what} is empty."));
    }
    if of.chars().count() > most {
        return wrong(format!("{what} is longer than {most} characters."));
    }
    if of.chars().any(char::is_control) {
        return wrong(format!("{what} holds characters that cannot be shown."));
    }
    Ok(of)
}

fn means(of: Option<&String>) -> Result<Option<String>, Wrong> {
    let of = of.filter(|m| !m.trim().is_empty());
    of.map(|m| words(m, MEANS, "What it means")).transpose()
}

const UNWRITABLE: &str = "needs a letter from a to z at its beginning.";

/// A new draft of this name.
pub fn began(label: &str, by: &str) -> Result<Draft, Wrong> {
    let label = words(label, LABEL, "The name")?;
    let Some(module) = plain(&label, '-') else {
        return wrong(format!("The name {UNWRITABLE}"));
    };
    Ok(Draft {
        module,
        label,
        installed: None,
        changed: true,
        by: vec![by.to_owned()],
        things: Vec::new(),
    })
}

/// Names what is new in a draft: the first of `name`, `name2`, … with which
/// the whole module holds no name twice.
fn free(draft: &mut Draft, name: &str, mut call: impl FnMut(&mut Draft, String)) -> bool {
    let more = (2..1000).map(|n| format!("{name}{n}"));
    std::iter::once(name.to_owned()).chain(more).any(|name| {
        call(draft, name);
        !twice(draft)
    })
}

/// Whether the module would hold one name twice (ADDRESS-3).
fn twice(draft: &Draft) -> bool {
    let all = names(draft);
    let each: BTreeSet<&String> = all.iter().collect();
    each.len() < all.len()
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

impl Draft {
    fn thing(&mut self, name: &str) -> Result<&mut Thing, Wrong> {
        let found = self.things.iter_mut().find(|t| t.name == name);
        found.ok_or_else(|| Wrong(format!("There is no “{name}” in this draft.")))
    }

    fn value(&mut self, name: &str) -> Result<(&mut Thing, usize), Wrong> {
        for thing in &mut self.things {
            if let Some(n) = thing.values.iter().position(|v| v.name == name) {
                return Ok((thing, n));
            }
        }
        wrong(format!("There is no “{name}” in this draft."))
    }
}

fn choices(of: Vec<String>) -> Result<Vec<String>, Wrong> {
    let mut out: Vec<String> = Vec::new();
    for choice in of {
        out = with_choice(out, &choice)?;
    }
    if out.len() < 2 {
        return wrong("Give at least two choices.");
    }
    Ok(out)
}

fn with_choice(mut all: Vec<String>, choice: &str) -> Result<Vec<String>, Wrong> {
    let choice = words(choice, LABEL, "A choice")?;
    if all.iter().any(|c| same(c, &choice)) {
        return wrong(format!("The choice “{choice}” is there already."));
    }
    if all.len() == MOST_CHOICES {
        return wrong(format!("A list holds at most {MOST_CHOICES} choices."));
    }
    all.push(choice);
    Ok(all)
}

/// Makes one step, or none. `known`: the concepts another thing may be of,
/// outside the draft.
pub fn step(draft: &Draft, step: Step, by: &str, known: &[String]) -> Result<Draft, Wrong> {
    let mut next = draft.clone();
    match step {
        Step::AddThing { label, means: m } => add_thing(&mut next, &label, m.as_ref())?,
        Step::SayThing {
            thing,
            label,
            means: m,
        } => {
            let (label, m) = (words(&label, LABEL, "The name")?, means(m.as_ref())?);
            let other = |t: &Thing| t.name != thing && same(&t.label, &label);
            if next.things.iter().any(other) {
                return wrong(format!("There is “{label}” already."));
            }
            let thing = next.thing(&thing)?;
            (thing.label, thing.means) = (label, m);
        }
        Step::RemoveThing { thing } => {
            let of = next.thing(&thing)?;
            if of.installed {
                return wrong(stays(&of.label));
            }
            let to = Is::Reference(thing.clone());
            let others = next.things.iter().filter(|t| t.name != thing);
            let mut pointing = others.flat_map(|t| &t.values).filter(|v| v.is == to);
            if let Some(value) = pointing.next() {
                return wrong(format!(
                    "“{}” points to it: remove that first.",
                    value.label
                ));
            }
            next.things.retain(|t| t.name != thing);
        }
        Step::AddValue {
            thing,
            label,
            means,
            is,
            required,
            personal,
        } => {
            let asked = (required, personal);
            add_value(
                &mut next,
                &thing,
                (&label, means.as_ref()),
                is,
                asked,
                known,
            )?;
        }
        Step::SayValue {
            value,
            label,
            means: m,
        } => {
            let (label, m) = (words(&label, LABEL, "The name")?, means(m.as_ref())?);
            let (thing, n) = next.value(&value)?;
            let other = |v: &Value| v.name != value && same(&v.label, &label);
            if thing.values.iter().any(other) {
                return wrong(format!("There is “{label}” already."));
            }
            (thing.values[n].label, thing.values[n].means) = (label, m);
        }
        Step::AddChoice { value, choice } => {
            let (thing, n) = next.value(&value)?;
            let Is::Choice(all) = &mut thing.values[n].is else {
                return wrong("It is no list of choices.");
            };
            *all = with_choice(std::mem::take(all), &choice)?;
            if twice(&next) {
                return wrong(format!(
                    "“{choice}” cannot be used here. Say it in other words."
                ));
            }
        }
        Step::RemoveValue { value } => {
            let (thing, n) = next.value(&value)?;
            if thing.values[n].installed {
                return wrong(stays(&thing.values[n].label));
            }
            thing.values.remove(n);
        }
    }
    next.changed = true;
    if !next.by.iter().any(|b| b == by) {
        next.by.push(by.to_owned());
    }
    Ok(next)
}

fn stays(label: &str) -> String {
    format!(
        "“{label}” is installed, and stays, so that what was recorded with it can still be read. It can be renamed."
    )
}

fn add_thing(draft: &mut Draft, label: &str, m: Option<&String>) -> Result<(), Wrong> {
    let (label, means) = (words(label, LABEL, "The name")?, means(m)?);
    if draft.things.len() == MOST_THINGS {
        return wrong(format!("A module holds at most {MOST_THINGS} things."));
    }
    if draft.things.iter().any(|t| same(&t.label, &label)) {
        return wrong(format!("There is “{label}” already."));
    }
    let Some(name) = grand(&label) else {
        return wrong(format!("The name {UNWRITABLE}"));
    };
    draft.things.push(Thing {
        name: String::new(),
        label,
        means,
        values: Vec::new(),
        installed: false,
    });
    let call = |d: &mut Draft, name| {
        if let Some(thing) = d.things.last_mut() {
            thing.name = name;
        }
    };
    if !free(draft, &name, call) {
        return wrong("Give it another name.");
    }
    Ok(())
}

fn add_value(
    draft: &mut Draft,
    thing: &str,
    (label, m): (&str, Option<&String>),
    is: Is,
    (required, personal): (bool, bool),
    known: &[String],
) -> Result<(), Wrong> {
    let (label, means) = (words(label, LABEL, "The name")?, means(m)?);
    let Some(after) = plain(&label, '_') else {
        return wrong(format!("The name {UNWRITABLE}"));
    };
    let is = match is {
        Is::Choice(all) => Is::Choice(choices(all)?),
        Is::Reference(to) => {
            if !known.contains(&to) && !draft.things.iter().any(|t| t.name == to) {
                return wrong("What it points to is not there.");
            }
            Is::Reference(to)
        }
        is => is,
    };
    let name = format!("{}_{after}", snake(thing));
    let of = thing;
    let thing = draft.thing(thing)?;
    if thing.values.len() == MOST_VALUES {
        return wrong(format!("A thing holds at most {MOST_VALUES} values."));
    }
    if thing.values.iter().any(|v| same(&v.label, &label)) {
        return wrong(format!("There is “{label}” already."));
    }
    if required && thing.installed {
        return wrong(format!(
            "“{}” is installed, and what is recorded already has no “{label}”: it cannot be required.",
            thing.label
        ));
    }
    thing.values.push(Value {
        name: String::new(),
        label,
        means,
        is,
        required,
        personal,
        installed: false,
    });
    let call = |d: &mut Draft, name| {
        let thing = d.things.iter_mut().find(|t| t.name == of);
        if let Some(value) = thing.and_then(|t| t.values.last_mut()) {
            value.name = name;
        }
    };
    if !free(draft, &name, call) {
        return wrong("Give it another name.");
    }
    Ok(())
}

/// `LikeThis` as `like_this`.
pub(crate) fn snake(of: &str) -> String {
    let mut out = String::new();
    for c in of.chars() {
        if c.is_ascii_uppercase() && !out.is_empty() {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ideas() -> Draft {
        let draft = began(" Ide  Komunitas ", "sari").expect("a draft");
        assert_eq!(draft.module, "ide-komunitas");
        assert_eq!(draft.label, "Ide Komunitas");
        draft
    }

    fn does(draft: &Draft, of: Step) -> Result<Draft, String> {
        step(draft, of, "sari", &["uniti/party/Person".to_owned()]).map_err(|w| w.0)
    }

    fn thing(label: &str) -> Step {
        Step::AddThing {
            label: label.into(),
            means: None,
        }
    }

    fn value(label: &str, is: Is) -> Step {
        Step::AddValue {
            thing: "IdeBaru".into(),
            label: label.into(),
            means: None,
            is,
            required: false,
            personal: false,
        }
    }

    #[test]
    fn names_are_made_once_and_labels_change() {
        let draft = does(&ideas(), thing("Ide baru")).expect("a thing");
        assert!(!draft.lacks().is_empty(), "it has no title yet");
        let draft = does(&draft, value("Judul", Is::Text)).expect("a value");
        assert_eq!(draft.things[0].values[0].name, "ide_baru_judul");
        assert!(draft.lacks().is_empty());
        let says = Step::SayValue {
            value: "ide_baru_judul".into(),
            label: "Nama".into(),
            means: Some("Apa idenya.".into()),
        };
        let draft = does(&draft, says).expect("renamed");
        assert_eq!(draft.things[0].values[0].name, "ide_baru_judul");
        // The label that is free now takes another name.
        let draft = does(&draft, value("Judul", Is::Text)).expect("another");
        assert_eq!(draft.things[0].values[1].name, "ide_baru_judul2");
        assert!(does(&draft, value("nama", Is::Date)).is_err(), "said twice");
        assert!(does(&draft, value("標題", Is::Date)).is_err());
        assert!(does(&draft, thing("  ")).is_err());
    }

    #[test]
    fn choices_are_at_least_two_and_each_once() {
        let draft = does(&ideas(), thing("Ide baru")).expect("a thing");
        let of = |all: &[&str]| {
            let all = all.iter().map(|c| (*c).to_owned()).collect();
            does(&draft, value("Status", Is::Choice(all)))
        };
        assert!(of(&["Baru"]).is_err());
        assert!(of(&["Baru", "baru"]).is_err());
        let draft = of(&["Baru", "Sedang dibahas"]).expect("a list");
        let more = Step::AddChoice {
            value: "ide_baru_status".into(),
            choice: "Selesai".into(),
        };
        let draft = does(&draft, more).expect("one more");
        let all = ["Baru", "Sedang dibahas", "Selesai"].map(str::to_owned);
        assert_eq!(draft.things[0].values[0].is, Is::Choice(all.into()));
    }

    #[test]
    fn what_is_installed_stays() {
        let draft = does(&ideas(), thing("Ide baru")).expect("a thing");
        let mut draft = does(&draft, value("Judul", Is::Text)).expect("a value");
        let remove = || Step::RemoveValue {
            value: "ide_baru_judul".into(),
        };
        assert!(does(&draft, remove()).is_ok());
        draft.is_installed("v1");
        assert!(!draft.changed);
        assert!(does(&draft, remove()).is_err());
        let thing = Step::RemoveThing {
            thing: "IdeBaru".into(),
        };
        assert!(does(&draft, thing).is_err());
        let required = Step::AddValue {
            thing: "IdeBaru".into(),
            label: "Tanggal".into(),
            means: None,
            is: Is::Date,
            required: true,
            personal: false,
        };
        assert!(does(&draft, required).is_err());
        let more = does(&draft, value("Tanggal", Is::Date)).expect("a value");
        assert!(more.changed);
        assert!(does(&more, value("Siapa", Is::Reference("x/y/Z".into()))).is_err());
        let who = Is::Reference("uniti/party/Person".into());
        assert!(does(&more, value("Siapa", who)).is_ok());
    }
}
