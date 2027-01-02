//! **The modules an organisation makes for itself** (D-164, D-165; B-38, the
//! second round; F-101): its drafts changed step by step, judged, and frozen
//! as a version that never changes again.
//!
//! Who may draft, and who may freeze, the base module Permissions says; it is
//! asked here, for a draft is no fact, and no gate stands before it.
//!
//! **The gate of freezing, thin:** the one who asks may freeze and install;
//! the draft changed something; it compiles with all that is installed, with
//! no hole; nothing recorded is lost by it. *Not yet, and so said:* its
//! examples — a draft holds no rule of its author's own, and the rules
//! written for it are those the built-in modules have —, the report of what
//! will behave differently, and the record of who froze it beside the
//! document: the action that installs it says both who and when.

use std::collections::BTreeMap;

use evaluator::door_4;
use kernel::{AsOf, Id, Kernel, Time, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{ModelStore, door_37, door_49};
use module_lifecycle_drafts::{self as drafts, Draft, Drafts, OWNER, Step};
use reactions_and_clock::{Clock, door_1 as clock};

use crate::install::{NotInstalled, planned};
use crate::sets::{Error, INSTALLED_APPLICATION, Sets, installed};

const MAY_DRAFT: &str = "uniti-base/permissions/may_draft";
const MAY_FREEZE: &str = "uniti-base/permissions/may_freeze";
const MAY_INSTALL: &str = "uniti-base/permissions/may_install";
/// What these record is how the organisation is run, and no value of a
/// module of its own points to it.
const CONFIGURATION: [&str; 3] = [
    "uniti-base/approvals/",
    "uniti-base/permissions/",
    "uniti-base/system/",
];

/// What the organisation has now.
type Has<'a, 's> = (&'a Kernel, &'a ModelStore, &'a Sets<'s>);

/// Why a draft was not changed.
#[derive(Debug)]
pub enum NotMade {
    /// The one who asks may not draft.
    NoRight,
    /// There is no such draft.
    NotThere,
    /// Why, in a sentence for its author.
    Wrong(String),
    Error(Error),
    Drafts(drafts::Error),
}

impl From<drafts::Error> for NotMade {
    fn from(e: drafts::Error) -> NotMade {
        NotMade::Drafts(e)
    }
}

impl From<Error> for NotMade {
    fn from(e: Error) -> NotMade {
        NotMade::Error(e)
    }
}

impl From<model_store::Error> for NotMade {
    fn from(e: model_store::Error) -> NotMade {
        NotMade::Error(e.into())
    }
}

impl From<drafts::Wrong> for NotMade {
    fn from(why: drafts::Wrong) -> NotMade {
        NotMade::Wrong(why.0)
    }
}

/// What another thing may be, outside the draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Concept {
    pub address: String,
    /// By language.
    pub label: BTreeMap<String, String>,
}

/// A draft that is a version now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frozen {
    /// `owner/name`.
    pub module: String,
    pub version: String,
}

/// The set in use, or that there is none yet.
fn in_use((kernel, _, sets): Has<'_, '_>) -> Result<SetFingerprint, Error> {
    let now = sets.set(kernel, At::Current)?;
    now.ok_or_else(|| Error::Installed("nothing is installed".to_owned()))
}

/// Whether a person has these rights now.
fn may(has: Has<'_, '_>, at: &Clock, who: &Id, rights: &[&str]) -> Result<bool, Error> {
    let (kernel, graph, _) = has;
    let now = shared::written::write_instant(clock::instant(at), 0);
    let t = now.and_then(|now| Time::parse(&now));
    let t = t.ok_or_else(|| Error::Installed("the clock tells no time".to_owned()))?;
    let asks = rights.iter().map(|rule| door_4::Ask {
        rule,
        entity: who,
        t: &t,
        r: AsOf::Position(door_13::state(kernel).last),
        reader: None,
        question_time: None,
    });
    let asks: Vec<door_4::Ask<'_>> = asks.collect();
    let set = in_use(has)?;
    let answers = door_4::compute(kernel, graph, &set, &asks);
    let answers = answers.map_err(|e| Error::Installed(format!("a right: {e}")))?;
    let yes =
        |a: &door_4::Answer| matches!(a, door_4::Answer::Value(evaluator::Value::YesNo(true)));
    Ok(answers.len() == rights.len() && answers.iter().all(yes))
}

fn allowed(has: Has<'_, '_>, at: &Clock, who: &Id) -> Result<(), NotMade> {
    if may(has, at, who, &[MAY_DRAFT])? {
        return Ok(());
    }
    Err(NotMade::NoRight)
}

/// Every draft there is, to one who may draft.
pub fn all(has: Has<'_, '_>, at: &Clock, kept: &Drafts, who: &Id) -> Result<Vec<Draft>, NotMade> {
    allowed(has, at, who)?;
    Ok(kept.all()?)
}

/// Those that wait to be installed, to one who may: changed since they were,
/// or never, and not empty. To another there are none.
pub fn waiting(has: Has<'_, '_>, at: &Clock, kept: &Drafts, who: &Id) -> Result<Vec<Draft>, Error> {
    if !may(has, at, who, &[MAY_FREEZE, MAY_INSTALL])? {
        return Ok(Vec::new());
    }
    let all = kept.all().map_err(|e| Error::Installed(e.to_string()))?;
    let waits = |d: &Draft| d.changed && !d.things.is_empty();
    Ok(all.into_iter().filter(waits).collect())
}

pub fn draft(
    has: Has<'_, '_>,
    at: &Clock,
    kept: &Drafts,
    who: &Id,
    module: &str,
) -> Result<Draft, NotMade> {
    allowed(has, at, who)?;
    kept.of(module)?.ok_or(NotMade::NotThere)
}

/// The concepts of other modules that a value may point to: what is recorded
/// with them. *Not yet:* those of another module of the organisation's own,
/// since both would have to move together (CHANGE-16).
pub fn others(has: Has<'_, '_>) -> Result<Vec<Concept>, NotMade> {
    let all = door_37::recorded(has.1, &in_use(has)?)?.into_iter();
    let own = format!("{OWNER}/");
    let of_it = |a: &str| a.starts_with(&own) || CONFIGURATION.iter().any(|c| a.starts_with(c));
    let all = all.filter(|c| !of_it(&c.concept)).map(|c| Concept {
        address: c.concept,
        label: c.label,
    });
    Ok(all.collect())
}

/// Starts one, of a module that is not there yet.
pub fn begin(
    has: Has<'_, '_>,
    at: &Clock,
    kept: &Drafts,
    who: &Id,
    label: &str,
) -> Result<Draft, NotMade> {
    allowed(has, at, who)?;
    let draft = drafts::began(label, who.as_str())?;
    let module = format!("{OWNER}/{}", draft.module);
    let taken = door_37::stored(has.1).iter().any(|m| m.module == module);
    // `application`: what the organisation itself is called in the store.
    if taken || draft.module == "application" || kept.of(&draft.module)?.is_some() {
        let why = format!(
            "There is a module “{}” already. Give it another name.",
            draft.label
        );
        return Err(NotMade::Wrong(why));
    }
    kept.keep(&draft)?;
    Ok(draft)
}

/// One step of a draft: made and kept, or the draft as it was.
pub fn make(
    has: Has<'_, '_>,
    at: &Clock,
    kept: &Drafts,
    who: &Id,
    (module, step): (&str, Step),
) -> Result<Draft, NotMade> {
    let draft = draft(has, at, kept, who, module)?;
    let known = others(has)?.into_iter().map(|c| c.address);
    let known: Vec<String> = known.collect();
    let next = drafts::step(&draft, step, who.as_str(), &known)?;
    kept.keep(&next)?;
    Ok(next)
}

/// Lets go of one that was never installed. *Not yet:* only of what was
/// changed since.
pub fn discard(
    has: Has<'_, '_>,
    at: &Clock,
    kept: &Drafts,
    who: &Id,
    module: &str,
) -> Result<(), NotMade> {
    let draft = draft(has, at, kept, who, module)?;
    // The draft itself may not know: the disk failed after it was installed.
    let of = door_37::modules(has.1, &in_use(has)?)?;
    if draft.installed.is_some() || of.contains_key(&format!("{OWNER}/{module}")) {
        let why = format!("“{}” is installed, so it stays.", draft.label);
        return Err(NotMade::Wrong(why));
    }
    Ok(kept.discard(module)?)
}

/// The number after `v1`.
fn after(version: Option<&String>) -> u64 {
    let number = version.and_then(|v| v.strip_prefix('v')?.parse::<u64>().ok());
    number.unwrap_or(0) + 1
}

/// **Asked first** (C10, discipline 2): whether the draft would be frozen and
/// installed as it is now, or what stands against it. Nothing is frozen.
fn judge(has: Has<'_, '_>, draft: &Draft) -> Result<(), NotInstalled> {
    let (kernel, graph, _) = has;
    let lacks = draft.lacks();
    if !lacks.is_empty() {
        return Err(NotInstalled::Lacks(lacks));
    }
    if !draft.changed {
        return Err(NotInstalled::Already);
    }
    let now = in_use(has)?;
    let at = AsOf::Position(door_13::state(kernel).last);
    let in_force = installed(kernel, INSTALLED_APPLICATION, at)?;
    let in_force = in_force.ok_or(NotInstalled::NotBorn)?.0;
    let of = door_37::modules(graph, &now)?;
    let module = format!("{OWNER}/{}", draft.module);
    let version = format!("v{}", after(of.get(&module)));
    let document = drafts::document(draft, &version, &of);
    planned(graph, &now, &in_force, (&module, &version), &[&document])?;
    Ok(())
}

/// Freezes a draft, for a person who may freeze it and install it: judged
/// first, so that nothing is frozen that could not be installed.
///
/// One frozen before and never installed — the gate or the disk failed after
/// it — is passed over, or taken where it says the same.
pub fn freeze(
    has: Has<'_, '_>,
    at: &Clock,
    who: &Id,
    draft: &Draft,
) -> Result<Frozen, NotInstalled> {
    if !may(has, at, who, &[MAY_FREEZE, MAY_INSTALL])? {
        return Err(NotInstalled::NoRight);
    }
    judge(has, draft)?;
    let of = door_37::modules(has.1, &in_use(has)?)?;
    let module = format!("{OWNER}/{}", draft.module);
    let mut number = after(of.get(&module));
    loop {
        let version = format!("v{number}");
        match door_49::store(has.1, &drafts::document(draft, &version, &of)) {
            Ok(()) => return Ok(Frozen { module, version }),
            Err(model_store::Error::Exists(_)) => number += 1,
            Err(e) => return Err(e.into()),
        }
    }
}
