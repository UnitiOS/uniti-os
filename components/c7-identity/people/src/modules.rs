//! **A module installed, confirmed on the system's own page** (door 12; D-167,
//! F-98): the page names the modules there are; a touch of the person's
//! passkey answers a question made for one version of one of them, and for
//! what was installed then. Whether the person may install, the write gate
//! says.

use kernel::Id;
use module_lifecycle::door_9::{self, Installing, NotInstalled};
use write_gate::door_1::identifier;
use write_gate::{Answer, Fault};

use crate::{Asked, KERNEL, LOGINS, People, Question, Refused, With, fault};

const LANGUAGE: &str = "en";
const MODULES: &str = "identity: the modules there are";

/// A module there is, as the page tells of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    pub module: String,
    /// The last version there is.
    pub version: String,
    pub installed: Option<String>,
    /// What one does with it, in the system's main language where it can.
    pub acts: Vec<String>,
}

/// One version of a module, and the one of it installed when it was asked.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Wanted {
    module: String,
    version: String,
    was: Option<String>,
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

impl People {
    /// The modules there are, each with the version installed.
    pub fn modules(&self, with: &With<'_>) -> Result<Vec<Module>, Refused> {
        let all = door_9::offered(with.kernel, with.graph, with.sets).map_err(fault(MODULES))?;
        let all = all.into_iter().map(|m| Module {
            module: m.module,
            version: m.version,
            installed: m.installed,
            acts: m
                .acts
                .iter()
                .filter_map(|by| by.get(LANGUAGE).or_else(|| by.values().next()).cloned())
                .collect(),
        });
        Ok(all.collect())
    }

    fn wanted(&self, with: &With<'_>, of: (&str, &str)) -> Result<Wanted, Refused> {
        let all = self.modules(with)?;
        let one = all.into_iter().find(|m| (&*m.module, &*m.version) == of);
        let one = one.ok_or(Refused::NotThere)?;
        Ok(Wanted {
            module: one.module,
            version: one.version,
            was: one.installed,
        })
    }

    /// Asks for the touch that installs it.
    pub fn ask_to_install(
        &mut self,
        with: &With<'_>,
        of: (&str, &str),
        now: i64,
    ) -> Result<Question, Refused> {
        let wanted = self.wanted(with, of)?;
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
        if self.wanted(with, (&wanted.module, &wanted.version))? != wanted {
            return Err(Refused::Changed);
        }
        let key = identifier().map_err(fault("identity: an identifier"))?;
        let asks = Installing {
            person: person.clone(),
            module: wanted.module,
            version: wanted.version,
            request_key: Some(key.as_str().to_owned()),
        };
        match door_9::install(with.kernel, with.graph, with.sets, with.clock, &asks) {
            Ok(_) => Ok(Installs::Done),
            Err(NotInstalled::Error(_)) => Err(Refused::Fault("identity: installing a module")),
            Err(NotInstalled::Refused(a))
                if matches!(*a, Answer::Fault(Fault::RecordingUnknown)) =>
            {
                Err(Refused::Unknown("identity: a module's installing"))
            }
            Err(NotInstalled::Refused(a)) if !matches!(*a, Answer::Rejected(_)) => {
                Err(Refused::Fault("identity: installing a module"))
            }
            Err(why) => Ok(Installs::Not(said(&why))),
        }
    }
}
