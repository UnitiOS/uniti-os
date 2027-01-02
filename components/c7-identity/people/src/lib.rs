//! C7 — Identity: **a person comes in**: with an invitation, by which they
//! register a passkey; with a passkey, by which a session begins; with a
//! session, by which each request is known as theirs. And the founding that
//! gives the first invitation.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c7-identity.md`,
//! "Who comes", points 2, 4, 8, 9; "The life of an identity", points 1 and 2,
//! and its numbers (D-391); "Its doors", 1, 8, 10, 13.
//!
//! - **A refusal says nothing of why**: no such invitation, one used, and one
//!   too old are answered alike, and so is every passkey not proved.
//! - **A passkey logs in only once its registering is recorded** (D-344): it
//!   is kept waiting first, so that after a crash it is carried out
//!   ([`People::catch_up`]).
//! - A question to a browser is answered once, within five minutes, and is
//!   kept in memory alone.
//!
//! - **An act that grants access is confirmed** with a passkey, on identity's
//!   own page, bound to what was shown ([`confirming`]).
//!
//! - **A person's own passkeys**: seen, added to, and revoked ([`passkeys`]).
//!
//! - **An agent comes in with a token**, for one task ([`agents`]).
//!
//! - **A person allows a client**, on a page of its own ([`allowing`]).
//!
//! *Not yet:* ending a login; until then the doors in let in no one whose
//! membership has ended.

mod agents;
mod allowing;
mod approving;
mod confirming;
#[cfg(any(test, feature = "trial"))]
mod example;
mod founding;
mod modules;
mod passkeys;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::Path;

use identity_clients::{Client, Server};
use identity_logins::{Logins, Waiting};
use identity_passkey::{Making, Showing, Site, Whose};
use kernel::{Id, Kernel};
use model_store::ModelStore;
use module_lifecycle::{Drafts, Sets};
use reactions_and_clock::Clock;
use read_gate::{Releases, door_8};
use write_gate::door_1::{After, By, Call, Content, One, Part, Sent, identifier, submit};
use write_gate::{Answer, Fault};

use confirming::Awaiting;

pub use agents::{Agent, NotGiven, Published};
pub use allowing::{Allowed, Comes, Until, Wants};
pub use confirming::{Done, STATED, Shown, Stands, Words, confirms};
#[cfg(any(test, feature = "trial"))]
pub use example::{Corrected, Proposed, example};
#[cfg(any(test, feature = "trial"))]
pub use founding::trial;
pub use founding::{Founded, Founding, NotFounded, found};
pub use identity_clients::{Address, Error as OAuthError, Goes, NotFit, SCOPE, Wrong};
pub use identity_logins::{Held, Token};
pub use modules::{Drafted, Installs, Module};

const REGISTER: &str = "uniti-base/system/register_passkey";
/// Where these facts come from (FACT-19).
const SOURCE: &str = "identity";

/// How long a question waits for its answer, and how many wait at once: the
/// oldest makes room, so that asking without end fills no memory. More than one
/// address may ask in that time (50 a second, at the doors), so that no one
/// machine pushes out what others are about to answer.
const ANSWERED_WITHIN: i64 = 5 * 60;
const WAITING_AT_ONCE: usize = 20_000;

/// Why one did not come in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// No valid invitation, passkey, or session.
    NotRecognised,
    /// Failed too often: to be tried again after so many seconds.
    Slowed(i64),
    /// Not what a browser answers.
    NotReadable,
    /// The reason given is longer than so many bytes.
    TooLong(usize),
    /// Nothing awaits this person's confirmation there, or no longer.
    NotThere,
    /// A part of what is confirmed is closed to the person (D-178).
    Closed,
    /// It is no longer what was shown.
    Changed,
    /// A fault of the system; nothing recorded. Which part, for the
    /// operator, never its words (D-230).
    Fault(&'static str),
    /// A fault, and it is not known whether the passkey was registered.
    Unknown(&'static str),
}

/// What a browser is asked: its number, and the question as JSON.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub question: String,
    pub ask: String,
}

/// Who a request is of.
#[derive(Clone, PartialEq, Eq)]
pub struct Recognised {
    /// The person, in the kernel asked.
    pub person: Id,
    /// The session's new value, to be shown from now on.
    pub renewed: Option<String>,
}

/// Never the value: whoever holds it is let in.
impl fmt::Debug for Recognised {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let renewed = self.renewed.is_some();
        let mut of = f.debug_struct("Recognised");
        of.field("person", &self.person).field("renewed", &renewed);
        of.finish()
    }
}

/// The files of identity's pages, as they were built.
#[derive(Clone, Debug)]
pub struct Pages {
    pub page: Vec<u8>,
    pub script: Vec<u8>,
    pub style: Vec<u8>,
    /// The confirmation page; its style is the same.
    pub confirm_page: Vec<u8>,
    pub confirm_script: Vec<u8>,
    /// The page of a person's own passkeys; its style is the same.
    pub passkeys_page: Vec<u8>,
    pub passkeys_script: Vec<u8>,
    /// The page of the modules there are; its style is the same.
    pub modules_page: Vec<u8>,
    pub modules_script: Vec<u8>,
    /// The page "allow this client"; its style is the same.
    pub allow_page: Vec<u8>,
    pub allow_script: Vec<u8>,
}

/// What identity needs of the others to record and to read.
pub struct With<'a> {
    pub kernel: &'a mut Kernel,
    pub graph: &'a ModelStore,
    pub sets: &'a Sets<'a>,
    pub drafts: &'a Drafts,
    pub clock: &'a Clock,
    pub releases: &'a mut Releases,
}

enum Asked {
    Shows(Showing),
    Makes {
        making: Making,
        by: Right,
        login: String,
        owner: String,
    },
    /// The person's own, before they add one: their login.
    Adds {
        showing: Showing,
        login: String,
    },
    /// An act, by its link, and the fingerprint of what was shown of it.
    Confirms {
        showing: Showing,
        act: String,
        shown: String,
    },
    /// A version of a module, as it was shown.
    Installs(Showing, modules::Wanted),
    /// A client, as it was shown.
    Allows(Showing, Box<allowing::Touch>),
}

/// By what right a passkey is made. It is never printed: one holds a secret.
#[derive(Clone, PartialEq, Eq)]
enum Right {
    /// An invitation, by its secret.
    Invitation(String),
    /// One the person just showed, on this device.
    Own,
    /// A link made with it for another device, by its fingerprint.
    Link(String),
}

/// Those who come to one organisation.
pub struct People {
    logins: Logins,
    server: Server,
    /// Those known in advance, by their identifiers.
    clients: BTreeMap<String, Client>,
    site: Site,
    pages: Pages,
    asked: HashMap<String, (i64, Asked)>,
    awaiting: HashMap<String, Awaiting>,
    links: HashMap<String, passkeys::Link>,
}

/// *Not yet:* a login mapped in more than one kernel; the kernel asked is
/// then chosen by the address (D-343).
pub(crate) const KERNEL: &str = "kernel";

fn fault<E>(what: &'static str) -> impl FnOnce(E) -> Refused {
    move |_| Refused::Fault(what)
}

const LOGINS: &str = "identity: the store of logins";

/// The handle a device is given for an owner, as bytes.
fn handle(owner: &str) -> Option<[u8; 16]> {
    let mut out = [0; 16];
    if owner.len() != 32 || !owner.is_ascii() {
        return None;
    }
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&owner[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

fn written(handle: [u8; 16]) -> String {
    handle.iter().map(|b| format!("{b:02x}")).collect()
}

impl People {
    /// Those of the organisation kept in `folder`, at its `address`.
    pub fn open(folder: &Path, address: &str, pages: Pages) -> Result<People, String> {
        Ok(People {
            logins: Logins::open(folder).map_err(|e| format!("the logins: {e}"))?,
            server: Server::new(address).ok_or_else(|| {
                format!("{address}: people log in over https, or at http://localhost in a trial")
            })?,
            clients: BTreeMap::new(),
            site: Site::new(address).map_err(|e| format!("{address}: {e:?}"))?,
            pages,
            asked: HashMap::new(),
            awaiting: HashMap::new(),
            links: HashMap::new(),
        })
    }

    pub fn pages(&self) -> &Pages {
        &self.pages
    }

    /// The person a session is of (door 1).
    pub fn recognise(&mut self, session: &str, now: i64) -> Result<Recognised, Refused> {
        let found = self.logins.session(session, now).map_err(fault(LOGINS))?;
        let found = found.ok_or(Refused::NotRecognised)?;
        Ok(Recognised {
            person: self.person(&found.login)?,
            renewed: found.renewed,
        })
    }

    fn person(&self, login: &str) -> Result<Id, Refused> {
        let entity = self.logins.entity(login, KERNEL).map_err(fault(LOGINS))?;
        let entity = entity.ok_or(Refused::NotRecognised)?;
        Id::parse(&entity).ok_or(Refused::Fault("identity: a login of no entity"))
    }

    fn keep(&mut self, ask: String, asked: Asked, now: i64) -> Result<Question, Refused> {
        // A clock set back does not leave a question open for ever.
        let open = |until: i64| until > now && until <= now + ANSWERED_WITHIN;
        self.asked.retain(|_, (until, _)| open(*until));
        if self.asked.len() >= WAITING_AT_ONCE {
            let oldest = self.asked.iter().min_by_key(|(_, (until, _))| *until);
            if let Some(oldest) = oldest.map(|(k, _)| k.clone()) {
                self.asked.remove(&oldest);
            }
        }
        let question = identity_logins::opaque().map_err(fault(LOGINS))?;
        let until = now + ANSWERED_WITHIN;
        self.asked.insert(question.clone(), (until, asked));
        Ok(Question { question, ask })
    }

    /// Answered once: whatever comes of it, it is asked no more.
    fn take(&mut self, question: &str, now: i64) -> Result<Asked, Refused> {
        let found = self.asked.remove(question);
        let open = |until: i64| until > now && until <= now + ANSWERED_WITHIN;
        let found = found.filter(|(until, _)| open(*until));
        found.map(|(_, asked)| asked).ok_or(Refused::NotRecognised)
    }

    /// Asks a browser for a passkey of this organisation (door 8).
    pub fn ask(&mut self, now: i64) -> Result<Question, Refused> {
        let asked = self.site.show();
        let (ask, showing) = asked.map_err(fault("identity: asking for a passkey"))?;
        self.keep(ask, Asked::Shows(showing), now)
    }

    /// A passkey shown: the value of the session that begins.
    pub fn answer(
        &mut self,
        with: &mut With<'_>,
        (question, answer): (&str, &str),
        now: i64,
    ) -> Result<String, Refused> {
        let Asked::Shows(showing) = self.take(question, now)? else {
            return Err(Refused::NotRecognised);
        };
        let login = self.prove(with, (showing, answer), None, now)?;
        self.logins.begin(&login, now).map_err(fault(LOGINS))
    }

    /// Whose passkey answered a question, proved; counted where it was not.
    /// `only`: the login it must be of.
    fn prove(
        &mut self,
        with: &mut With<'_>,
        (showing, answer): (Showing, &str),
        only: Option<&str>,
        now: i64,
    ) -> Result<String, Refused> {
        let whose = self.site.whose(answer);
        let (owner, credential) = whose.map_err(|_| Refused::NotReadable)?;
        let owner = written(owner);
        let login = self.logins.owner(&owner).map_err(fault(LOGINS))?;
        let login = login.ok_or(Refused::NotRecognised)?;
        if only.is_some_and(|only| only != login) {
            return Err(Refused::NotRecognised);
        }
        let wait = self.logins.held_back(&login, now).map_err(fault(LOGINS))?;
        if let Some(wait) = wait {
            return Err(Refused::Slowed(wait));
        }
        // What waits of the others keeps this one from nothing.
        let settled = self.settle(with, Some(&login));
        let key = self.logins.key(&owner, &credential);
        let proved = match key.map_err(fault(LOGINS))? {
            Some(key) => self.site.shown(answer, showing, &key).ok(),
            None => {
                settled?;
                None
            }
        };
        let Some(changed) = proved else {
            self.logins.failed(&login, now).map_err(fault(LOGINS))?;
            return Err(Refused::NotRecognised);
        };
        let changed = changed.map(|kept| kept.key);
        let used = self.logins.used(&credential, changed.as_deref(), now);
        used.map_err(fault(LOGINS))?;
        self.logins.proved(&login).map_err(fault(LOGINS))?;
        Ok(login)
    }

    /// Logging out: at once (D-391).
    pub fn out(&mut self, session: &str) -> Result<(), Refused> {
        self.logins.end(session).map_err(fault(LOGINS))
    }

    /// Asks a browser to make a passkey, for the one an invitation is for
    /// (door 10). The name their device shows is read as themselves, and not
    /// kept (D-343).
    pub fn invited(
        &mut self,
        with: &mut With<'_>,
        secret: &str,
        now: i64,
    ) -> Result<Question, Refused> {
        let invited = self.logins.invited(secret, now).map_err(fault(LOGINS))?;
        let login = invited.ok_or(Refused::NotRecognised)?.login;
        // One made before, not known to be recorded: known first.
        self.settle(with, Some(&login))?;
        let invited = self.logins.invited(secret, now).map_err(fault(LOGINS))?;
        invited.ok_or(Refused::NotRecognised)?;
        self.ask_to_make(with, login, Right::Invitation(secret.to_owned()), now)
    }

    fn ask_to_make(
        &mut self,
        with: &mut With<'_>,
        login: String,
        by: Right,
        now: i64,
    ) -> Result<Question, Refused> {
        let person = self.person(&login)?;
        let reading = door_8::Asked {
            reader: &person,
            on_behalf: door_8::OnBehalf::Themselves,
            now: Some(now),
            t: None,
            r: None,
        };
        let at = (&*with.kernel, with.graph);
        let name = door_8::name(at, (with.sets, with.clock), with.releases, &reading);
        let name = name.map_err(fault("identity: the name a device shows"))?;
        let has = self.logins.credentials(&login).map_err(fault(LOGINS))?;
        let owner = identity_logins::opaque().map_err(fault(LOGINS))?;
        let whose = Whose {
            owner: handle(&owner).ok_or(Refused::Fault(LOGINS))?,
            name: name.as_deref().unwrap_or("Your login"),
            has: &has,
        };
        let made = self.site.make(&whose);
        let (ask, making) = made.map_err(fault("identity: asking to make a passkey"))?;
        let asked = Asked::Makes {
            making,
            by,
            login,
            owner,
        };
        self.keep(ask, asked, now)
    }

    /// A passkey made with an invitation: recorded, kept, and used — the
    /// device asked for its person to make it —, so a session begins.
    pub fn register(
        &mut self,
        with: &mut With<'_>,
        (question, answer): (&str, &str),
        now: i64,
    ) -> Result<String, Refused> {
        let asked = self.take(question, now)?;
        let Asked::Makes {
            making,
            by: Right::Invitation(invitation),
            login,
            owner,
        } = asked
        else {
            return Err(Refused::NotRecognised);
        };
        self.settle(with, Some(&login))?;
        // Used meanwhile, by another device or tab.
        let invited = self.logins.invited(&invitation, now);
        let invited = invited.map_err(fault(LOGINS))?;
        let invited = invited.filter(|i| i.login == login);
        let invitation = invited.ok_or(Refused::NotRecognised)?.invitation;
        let made = (&making, answer);
        self.keep_made(with, made, (&login, owner), Some(invitation), now)?;
        self.logins.begin(&login, now).map_err(fault(LOGINS))
    }

    /// A passkey a device made, kept and recorded.
    fn keep_made(
        &mut self,
        with: &mut With<'_>,
        (making, answer): (&Making, &str),
        (login, owner): (&str, String),
        invitation: Option<String>,
        now: i64,
    ) -> Result<(), Refused> {
        let made = self.site.made(answer, making).map_err(|e| match e {
            identity_passkey::Error::NotReadable => Refused::NotReadable,
            _ => Refused::NotRecognised,
        })?;
        let own = || identifier().map_err(fault("identity: an identifier"));
        let waiting = Waiting {
            handle: identity_logins::opaque().map_err(fault(LOGINS))?,
            login: login.to_owned(),
            owner,
            credential: made.credential,
            key: made.key,
            request_key: own()?.as_str().to_owned(),
            invitation,
            entity: own()?.as_str().to_owned(),
            made: now,
        };
        self.logins.wait(&waiting).map_err(fault(LOGINS))?;
        self.carry_out(with, &waiting, false)
    }

    /// Records the registering of a passkey that waits; it logs in once
    /// recorded, and never was where refused. `again`: it was submitted
    /// before, and may be recorded already, whatever fails now.
    fn carry_out(&mut self, with: &mut With<'_>, of: &Waiting, again: bool) -> Result<(), Refused> {
        let person = self.person(&of.login)?;
        let handle = Part::Value(kernel::Value::Text {
            text: of.handle.clone(),
            lang: None,
        });
        let passkey = One {
            id: Id::parse(&of.entity),
            given: [("handle".to_owned(), handle)].into(),
            ..One::default()
        };
        let invitation = of.invitation.as_deref().map(|i| One {
            id: Id::parse(i),
            ..One::default()
        });
        let entities = [
            ("passkey".to_owned(), vec![passkey]),
            ("invitation".to_owned(), invitation.into_iter().collect()),
        ];
        let kind = (REGISTER, entities.into());
        let sent = own_act(person, &of.request_key, None, kind);
        match submitted(with, sent) {
            Answer::Recorded(_) | Answer::First { .. } => {
                let live = self.logins.live(&of.handle);
                live.map_err(|_| Refused::Unknown(LOGINS))
            }
            Answer::Rejected(_) => {
                self.logins.forget(&of.handle).map_err(fault(LOGINS))?;
                Err(Refused::NotRecognised)
            }
            Answer::Fault(Fault::RecordingUnknown) => Err(Refused::Unknown(
                "identity: not known if registering was recorded",
            )),
            // Never so by itself: what became of the key is not touched.
            Answer::KeyReused => Err(Refused::Unknown(
                "identity: the key of a registering was used for something else",
            )),
            // Not recorded this time: the person may begin again.
            Answer::Fault(_)
            | Answer::NotTried
            | Answer::Door(_)
            | Answer::AsWritten
            | Answer::TooManyWays => {
                if !again {
                    self.logins.forget(&of.handle).map_err(fault(LOGINS))?;
                }
                Err(Refused::Fault("identity: registering was not recorded"))
            }
        }
    }

    /// When the system starts: what was broken off is carried out (D-344),
    /// under its first key, so that it is recorded once.
    pub fn catch_up(&mut self, with: &mut With<'_>) -> Result<(), Refused> {
        // Neither keeps the other from it.
        let allowed = self.settle_allowing(with, None);
        self.settle(with, None).and(allowed)
    }

    /// What waits, of one login or of all, is recorded or never was.
    fn settle(&mut self, with: &mut With<'_>, login: Option<&str>) -> Result<(), Refused> {
        let waiting = self.logins.waiting().map_err(fault(LOGINS))?;
        let of = |w: &Waiting| login.is_none_or(|l| l == w.login);
        for of in waiting.into_iter().filter(of) {
            match self.carry_out(with, &of, true) {
                Ok(()) | Err(Refused::NotRecognised) => {}
                Err(why) => return Err(why),
            }
        }
        self.settle_revoking(with, login)
    }
}

/// An act of identity's own, under a request key of its own.
fn own_act(
    actor: Id,
    request_key: &str,
    reason: Option<String>,
    (kind, entities): (&str, BTreeMap<String, Vec<One>>),
) -> Sent {
    Sent {
        actor,
        task: None,
        approver: None,
        source: SOURCE.to_owned(),
        request_key: Some(request_key.to_owned()),
        name: None,
        reason,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Call(Call {
            kind: kind.to_owned(),
            valid: None,
            entities,
        }),
    }
}

fn submitted(with: &mut With<'_>, sent: Sent) -> Answer {
    let mut answers = submit(
        with.kernel,
        with.graph,
        with.sets,
        with.clock,
        &By::Identity,
        &[sent],
        After::Stop,
    );
    let answer = answers.pop();
    answer.unwrap_or(Answer::Fault(Fault::RecordingUnknown))
}
