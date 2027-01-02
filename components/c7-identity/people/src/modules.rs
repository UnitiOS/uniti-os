//! **A module installed, confirmed on the system's own page** (door 12; D-167,
//! F-98): the page names the modules there are; a touch of the person's
//! passkey answers a question made for one version of one of them, and for
//! what was installed then. Whether the person may install, the write gate
//! says. **A draft of the organisation's own** is there too (F-101): what it
//! holds is shown, and what was shown is what is frozen and installed, by the
//! one touch.

use kernel::Id;
use module_lifecycle::door_8::{self, Draft, Is, Value};
use module_lifecycle::door_9::{self, Installing, NotInstalled};
use write_gate::door_1::identifier;
use write_gate::{Answer, Fault};

use crate::{Asked, KERNEL, LOGINS, People, Question, Refused, With, fault};

const LANGUAGE: &str = "en";
const MODULES: &str = "identity: the modules there are";
/// The modules an organisation makes for itself (F-98).
const OWN: &str = "local/";
/// Stands before the fingerprint of a draft, in place of a version: what was
/// shown is what is asked for, and another is another.
const DRAFT: &str = "draft-";

/// A module there is, as the page tells of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    pub module: String,
    /// The last version there is.
    pub version: String,
    pub installed: Option<String>,
    /// What one does with it, in the system's main language where it can.
    pub acts: Vec<String>,
    pub draft: Option<Drafted>,
}

/// What a draft holds, in its author's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drafted {
    pub label: String,
    /// Each thing, with its values: what each holds, and how it is marked.
    pub things: Vec<(String, Vec<String>)>,
}

/// One version of a module, and the one of it installed when it was asked.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Wanted {
    module: String,
    version: String,
    was: Option<String>,
    /// Of a draft: all of it, as it was shown.
    draft: Option<Draft>,
}

/// What came of it, where the passkey was the person's.
#[derive(Debug)]
pub enum Installs {
    Done,
    /// Nothing is installed: why, in a sentence.
    Not(String),
}

fn said(why: &NotInstalled) -> String {
    let listed = |of: &[String]| of.join(", ");
    match why {
        NotInstalled::Already => "This version is installed already.".to_owned(),
        NotInstalled::Lacks(what) => what.join(" "),
        NotInstalled::NoRight => "Only an administrator installs a module.".to_owned(),
        NotInstalled::DoesNotFit(why) => {
            format!("It does not fit with what is installed: {}.", listed(why))
        }
        NotInstalled::WouldLose(what) => format!(
            "What is recorded would no longer be understood, so it is not installed. \
             Missing in it: {}.",
            listed(what)
        ),
        NotInstalled::HasSettings(which) => format!(
            "It has settings of its own, and such a module cannot be installed yet: {}.",
            listed(which)
        ),
        NotInstalled::NotThere(what) => format!("It needs what is not here: {what}."),
        NotInstalled::Refused(answer) => match &**answer {
            Answer::Rejected(r) => {
                let said = r.reasons.iter().filter_map(|r| r.message.get("en"));
                said.map(String::as_str).collect::<Vec<_>>().join(" ")
            }
            _ => "It was not recorded.".to_owned(),
        },
        NotInstalled::TooSoon => "Another module was installed just now. Try again.".to_owned(),
        NotInstalled::NotBorn | NotInstalled::Error(_) => "It cannot be installed now.".to_owned(),
    }
}

fn as_draft(d: &Draft) -> String {
    format!("{DRAFT}{}", door_8::fingerprint(d))
}

/// A value as its author reads it: `Status (New / Done; private)`.
fn holds(d: &Draft, v: &Value, title: bool) -> String {
    let is = match &v.is {
        Is::Text => "text".to_owned(),
        Is::Number => "number".to_owned(),
        Is::Money => "money".to_owned(),
        Is::Date => "date".to_owned(),
        Is::YesNo => "yes or no".to_owned(),
        Is::Choice(all) => all.join(" / "),
        Is::Reference(to) => {
            let own = d.things.iter().find(|t| t.name == *to);
            let other = to.rsplit('/').next().unwrap_or(to);
            own.map_or(other, |t| &t.label).to_owned()
        }
    };
    let mut marks = vec![&*is];
    marks.extend((v.required || title).then_some("required"));
    marks.extend(v.personal.then_some("private"));
    format!("{} ({})", v.label, marks.join("; "))
}

fn of_draft(d: &Draft) -> Module {
    let things = d.things.iter().map(|t| {
        let title = t.title().map(|v| &v.name);
        let values = t.values.iter();
        let values = values.map(|v| holds(d, v, title == Some(&v.name)));
        (t.label.clone(), values.collect())
    });
    Module {
        module: format!("{OWN}{}", d.module),
        version: as_draft(d),
        installed: d.installed.clone(),
        acts: Vec::new(),
        draft: Some(Drafted {
            label: d.label.clone(),
            things: things.collect(),
        }),
    }
}

impl People {
    fn drafts(&self, with: &With<'_>, who: &Id) -> Result<Vec<Draft>, Refused> {
        let of = (with.graph, with.sets, with.clock);
        door_8::waiting(with.kernel, of, with.drafts, who).map_err(fault(MODULES))
    }

    /// The modules there are, each with the version installed; and, to one
    /// who may install them, the drafts that wait for it.
    pub fn modules(&self, with: &With<'_>, who: &Id) -> Result<Vec<Module>, Refused> {
        let all = door_9::offered(with.kernel, with.graph, with.sets).map_err(fault(MODULES))?;
        // A version of its own that was frozen and never installed is made
        // again from its draft.
        let all = all.into_iter().filter_map(|mut m| {
            if m.module.starts_with(OWN) {
                m.version = m.installed.clone()?;
            }
            Some(m)
        });
        let all = all.map(|m| Module {
            draft: None,
            module: m.module,
            version: m.version,
            installed: m.installed,
            acts: m
                .acts
                .iter()
                .filter_map(|by| by.get(LANGUAGE).or_else(|| by.values().next()).cloned())
                .collect(),
        });
        let drafts = self.drafts(with, who)?;
        Ok(all.chain(drafts.iter().map(of_draft)).collect())
    }

    fn wanted(&self, with: &With<'_>, who: &Id, of: (&str, &str)) -> Result<Wanted, Refused> {
        if let (Some(module), true) = (of.0.strip_prefix(OWN), of.1.starts_with(DRAFT)) {
            let all = self.drafts(with, who)?.into_iter();
            let draft = all.into_iter().find(|d| d.module == module);
            let draft = draft.ok_or(Refused::NotThere)?;
            if as_draft(&draft) != of.1 {
                return Err(Refused::Changed);
            }
            return Ok(Wanted {
                module: of.0.to_owned(),
                version: of.1.to_owned(),
                was: draft.installed.clone(),
                draft: Some(draft),
            });
        }
        let all = self.modules(with, who)?;
        let one = all.into_iter().find(|m| (&*m.module, &*m.version) == of);
        let one = one.ok_or(Refused::NotThere)?;
        Ok(Wanted {
            module: one.module,
            version: one.version,
            was: one.installed,
            draft: None,
        })
    }

    /// Asks for the touch that installs it.
    pub fn ask_to_install(
        &mut self,
        with: &With<'_>,
        who: &Id,
        of: (&str, &str),
        now: i64,
    ) -> Result<Question, Refused> {
        let wanted = self.wanted(with, who, of)?;
        let asked = self.site.show();
        let (ask, showing) = asked.map_err(fault("identity: asking for a passkey"))?;
        self.keep(ask, Asked::Installs(showing, wanted), now)
    }

    /// The person's own passkey answered: it is installed, or said why not.
    pub fn install(
        &mut self,
        with: &mut With<'_>,
        person: &Id,
        (question, answer): (&str, &str),
        now: i64,
    ) -> Result<Installs, Refused> {
        let Asked::Installs(showing, wanted) = self.take(question, now)? else {
            return Err(Refused::NotRecognised);
        };
        let login = self.logins.login_of(KERNEL, person.as_str());
        let login = login.map_err(fault(LOGINS))?;
        let login = login.ok_or(Refused::NotRecognised)?;
        self.prove(with, (showing, answer), Some(&login), now)?;
        let still = self.wanted(with, person, (&wanted.module, &wanted.version))?;
        if still != wanted {
            return Err(Refused::Changed);
        }
        let key = identifier().map_err(fault("identity: an identifier"))?;
        let key = Some(key.as_str().to_owned());
        if let Some(draft) = &wanted.draft {
            let of = (with.graph, with.sets, with.clock);
            let asks = (draft, key);
            let done = door_8::freeze_and_install(with.kernel, of, with.drafts, person, asks);
            return became(done);
        }
        let asks = Installing {
            person: person.clone(),
            module: wanted.module,
            version: wanted.version,
            request_key: key,
        };
        let done = door_9::install(with.kernel, with.graph, with.sets, with.clock, &asks);
        became(done)
    }
}

/// What is told of it.
fn became(done: Result<door_9::Installed, NotInstalled>) -> Result<Installs, Refused> {
    match done {
        Ok(_) => Ok(Installs::Done),
        Err(NotInstalled::Error(_)) => Err(Refused::Fault("identity: installing a module")),
        Err(NotInstalled::Refused(a)) if matches!(*a, Answer::Fault(Fault::RecordingUnknown)) => {
            Err(Refused::Unknown("identity: a module's installing"))
        }
        Err(NotInstalled::Refused(a)) if !matches!(*a, Answer::Rejected(_)) => {
            Err(Refused::Fault("identity: installing a module"))
        }
        Err(why) => Ok(Installs::Not(said(&why))),
    }
}
