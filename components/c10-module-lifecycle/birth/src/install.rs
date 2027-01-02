//! **Installing after the birth** (D-23, D-167; B-38): a module added to an
//! organisation that already runs, or moved to another version of it.
//!
//! The next version of the organisation's application is written here, the
//! set it makes is compiled and held against the one in use, and the two
//! facts of what is installed are recorded through the write gate. **What is
//! recorded stays readable**: a set that has lost a concept, a property, or
//! a choice of the one in use, or given one another meaning, is refused
//! whole. Until the facts are recorded, nothing of it is in use.
//!
//! **Thin, each refused with its words until it is built:** a module with
//! settings of its own; removing a module; another author's module that must
//! move with this one. *Not built:* the report of what will behave
//! differently, and the signature of a package.

use std::collections::BTreeMap;

use kernel::{AsOf, FactKind, Id, Kernel, Value, door_2, door_9, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{ModelStore, door_36, door_37, door_40, door_44, door_49};
use reactions_and_clock::Clock;
use write_gate::door_1::{After, By, Content, Given, Sent, submit};
use write_gate::{Answer, Reason, Recorded, Source};

use crate::birth::ORGANISATION;
use crate::sets::{Error, INSTALLED_APPLICATION, INSTALLED_SET, Sets, installed};

/// The application an organisation has once it has installed anything itself:
/// which modules it uses together, and nothing else (D-39, D-87). *Until an
/// organisation has a registered name of its own (D-312)*, every one has this.
const APPLICATION: &str = "local/application";

/// A module that may be installed, or is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offered {
    pub module: String,
    /// The last version in the store.
    pub version: String,
    /// The one in use.
    pub installed: Option<String>,
    /// What one does with it, each by language.
    pub acts: Vec<BTreeMap<String, String>>,
}

/// What may be installed: the last version of every module in the store that
/// has a kind of action, and the version in use. The words of the standard
/// come with the module that uses them, and are not told here.
pub fn offered(
    kernel: &Kernel,
    graph: &ModelStore,
    sets: &Sets<'_>,
) -> Result<Vec<Offered>, Error> {
    let now = sets.set(kernel, At::Current)?;
    let now = now.map_or(Ok(BTreeMap::new()), |now| door_37::modules(graph, &now))?;
    let all = door_37::stored(graph).into_iter();
    let all = all.filter(|m| !m.acts.is_empty()).map(|m| Offered {
        installed: now.get(&m.module).cloned(),
        module: m.module,
        version: m.version,
        acts: m.acts,
    });
    Ok(all.collect())
}

/// What a person asks to install.
#[derive(Clone, Debug)]
pub struct Installing {
    /// Who installs, from their own login: never an agent.
    pub person: Id,
    /// A module of the store: `owner/module`, and `v1`.
    pub module: String,
    pub version: String,
    pub request_key: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Installed {
    /// The application now in force: `local/application@v2`.
    pub application: String,
    pub recorded: Recorded,
}

/// Why it was not. Nothing is installed then, and nothing recorded.
#[derive(Debug)]
pub enum NotInstalled {
    /// There is no organisation here yet.
    NotBorn,
    /// This version is installed already.
    Already,
    /// The draft lacks these, each in a sentence for its author.
    Lacks(Vec<String>),
    /// The one who asks may not freeze it, or not install it.
    NoRight,
    /// It is not in the store, or not with everything it uses.
    NotThere(String),
    /// It does not fit with what is installed: why, in the compiler's words.
    DoesNotFit(Vec<String>),
    /// What is recorded would no longer be understood: what is missing.
    WouldLose(Vec<String>),
    /// It brings settings, which cannot be given at an installation yet.
    HasSettings(Vec<String>),
    /// Another was installed in this same second: what is installed has one
    /// value at a time.
    TooSoon,
    Error(Error),
    /// The write gate did not record it: such as one who may not install.
    Refused(Box<Answer>),
}

impl std::fmt::Display for NotInstalled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let all = |of: &[String]| of.join(", ");
        match self {
            NotInstalled::NotBorn => f.write_str("there is no organisation here yet"),
            NotInstalled::Already => f.write_str("this version is installed already"),
            NotInstalled::Lacks(what) => write!(f, "the draft is not whole: {}", all(what)),
            NotInstalled::NoRight => f.write_str("they may not freeze and install it"),
            NotInstalled::NotThere(what) => write!(f, "not here: {what}"),
            NotInstalled::DoesNotFit(why) => {
                write!(f, "it does not fit with what is installed: {}", all(why))
            }
            NotInstalled::WouldLose(what) => {
                write!(
                    f,
                    "what is recorded with these would be lost: {}",
                    all(what)
                )
            }
            NotInstalled::HasSettings(which) => {
                write!(
                    f,
                    "a module with settings cannot be installed yet: {}",
                    all(which)
                )
            }
            NotInstalled::TooSoon => f.write_str("another was installed in this same second"),
            NotInstalled::Error(e) => write!(f, "{e}"),
            NotInstalled::Refused(answer) => write!(f, "it was not recorded: {answer:?}"),
        }
    }
}

impl std::error::Error for NotInstalled {}

impl<E: Into<Error>> From<E> for NotInstalled {
    fn from(e: E) -> NotInstalled {
        NotInstalled::Error(e.into())
    }
}

/// The set of these versions, each named, or why they make none. `drafts`:
/// documents taken before what is stored.
fn together(
    graph: &ModelStore,
    modules: &BTreeMap<String, String>,
    drafts: &[&str],
) -> Result<SetFingerprint, NotInstalled> {
    let roots: Vec<(&str, &str)> = modules.iter().map(|(m, v)| (&**m, &**v)).collect();
    let found = match door_44::compile(graph, &roots, drafts) {
        Err(model_store::Error::Missing(what)) => return Err(NotInstalled::NotThere(what)),
        found => found?,
    };
    let why = |f: &model_store::Finding| format!("{} at {}", f.check, f.path);
    let all: Vec<String> = found.findings.iter().chain(&found.holes).map(why).collect();
    if all.is_empty() {
        return Ok(found.set);
    }
    Err(NotInstalled::DoesNotFit(all))
}

/// What an organisation would use with one more version, held against what it
/// uses now: nothing recorded is lost, and no setting is left without its
/// value. `drafts`: that version itself, where it is not stored.
pub(crate) fn planned(
    graph: &ModelStore,
    now: &SetFingerprint,
    in_force: &str,
    (module, version): (&str, &str),
    drafts: &[&str],
) -> Result<BTreeMap<String, String>, NotInstalled> {
    let mut modules = door_37::modules(graph, now)?;
    // The application itself is what is written anew.
    if let Some((application, _)) = in_force.split_once('@') {
        modules.remove(application);
    }
    let was = modules.insert(module.to_owned(), version.to_owned());
    if was.as_deref() == Some(version) {
        return Err(NotInstalled::Already);
    }
    // With what it uses that is not here yet.
    let modules = door_37::modules(graph, &together(graph, &modules, drafts)?)?;
    let next = together(graph, &modules, drafts)?;
    let lost = door_37::lost(graph, now, &next)?;
    if !lost.is_empty() {
        return Err(NotInstalled::WouldLose(lost));
    }
    let before = door_40::defaults(graph, now, ORGANISATION)?;
    let after = door_40::defaults(graph, &next, ORGANISATION)?;
    let new = after.into_keys().filter(|s| !before.contains_key(s));
    let new: Vec<String> = new.collect();
    if !new.is_empty() {
        return Err(NotInstalled::HasSettings(new));
    }
    Ok(modules)
}

/// An application that uses these, as a document.
fn document(modules: &BTreeMap<String, String>, version: u64) -> String {
    // Addresses and versions of stored modules: nothing in them to escape.
    let uses = modules.iter().map(|(m, v)| format!("{m:?}:{v:?}"));
    let uses: Vec<String> = uses.collect();
    format!(
        r#"{{"forms":{{"module":"1"}},"module":"{APPLICATION}","uses":{{{}}},"version":"v{version}"}}"#,
        uses.join(",")
    )
}

/// Stores the next version of the application. One stored before and never
/// installed — the disk or the gate failed after it — is passed over, or
/// taken where it says the same.
fn stored(graph: &ModelStore, modules: &BTreeMap<String, String>) -> Result<String, Error> {
    let mut version = 1;
    loop {
        match door_49::store(graph, &document(modules, version)) {
            Ok(()) => return Ok(format!("{APPLICATION}@v{version}")),
            Err(model_store::Error::Exists(_)) => version += 1,
            Err(e) => return Err(e.into()),
        }
    }
}

/// Installs one version of a module, with what it uses.
pub fn install(
    kernel: &mut Kernel,
    graph: &ModelStore,
    sets: &Sets<'_>,
    clock: &Clock,
    installing: &Installing,
) -> Result<Installed, NotInstalled> {
    let now = sets.set(kernel, At::Current)?;
    let now = now.ok_or(NotInstalled::NotBorn)?;
    let at = AsOf::Position(door_13::state(kernel).last);
    let in_force = installed(kernel, INSTALLED_APPLICATION, at)?;
    let in_force = in_force.ok_or(NotInstalled::NotBorn)?.0;

    let wanted = (&*installing.module, &*installing.version);
    let modules = planned(graph, &now, &in_force, wanted, &[])?;

    let application = stored(graph, &modules)?;
    let set = sets.compile(&application)?;
    let register: Vec<door_9::Property> = door_36::properties(graph, &set)?
        .into_iter()
        .map(|p| door_9::Property {
            address: p.address,
            many: p.many,
            searchable: p.searchable,
        })
        .collect();
    // Before the facts, so that no value of a property is ever recorded that
    // the kernel was not told of. One told of and never used harms nothing.
    door_9::register(kernel, &register)?;

    let facts = vec![
        instead(kernel, INSTALLED_APPLICATION, &application, at)?,
        instead(kernel, INSTALLED_SET, set.as_str(), at)?,
    ];
    let sent = Sent {
        actor: installing.person.clone(),
        task: None,
        approver: None,
        source: "installing".to_owned(),
        request_key: installing.request_key.clone(),
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Facts(facts),
    };
    let mut answers = submit(
        kernel,
        graph,
        sets,
        clock,
        &By::Install,
        &[sent],
        After::Stop,
    );
    match answers.pop() {
        Some(Answer::Recorded(recorded)) => Ok(Installed {
            application,
            recorded,
        }),
        // Of a value this function itself writes, a rule of the form of facts
        // is broken by its time alone.
        Some(Answer::Rejected(r)) if r.reasons.iter().all(of_its_time) => {
            Err(NotInstalled::TooSoon)
        }
        other => Err(NotInstalled::Refused(Box::new(
            other.unwrap_or(Answer::NotTried),
        ))),
    }
}

fn of_its_time(r: &Reason) -> bool {
    let of_it = [INSTALLED_APPLICATION, INSTALLED_SET].map(Some);
    matches!(r.by, Source::Rule(_)) && of_it.contains(&r.part.as_deref())
}

/// What is installed, in place of what was: of the organisation, from now.
fn instead(kernel: &Kernel, property: &str, is: &str, at: AsOf) -> Result<Given, NotInstalled> {
    let last = door_2::last_of(kernel, property, at)?;
    let was = last.ok_or(NotInstalled::NotBorn)?.fact;
    let value = Value::Text {
        text: is.to_owned(),
        lang: None,
    };
    Ok(Given {
        kind: FactKind::Replacement,
        target: Some(was.id),
        ..Given::statement(&was.entity, property, value)
    })
}
