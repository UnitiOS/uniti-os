//! C6 — Doors in: **the one edge of the network**, over HTTP with JSON, as
//! far as slice 2 of stage 1: a trial on the local machine, or an organisation
//! at its own address ([`reached`]).
//!
//! Specification (v1.0.6): `specification/spec/3-components/c6-doors-in.md`,
//! "Concept and boundaries", "Writing in", "Reading out"; §2, paths 1 and 7.
//! The exact writing of the doors is F-50.
//!
//! | Door | Is |
//! |---|---|
//! | `GET /health` | `ok <build>` |
//! | `GET /`, `GET /shell/…` | The web shell's files (C14): a client of the doors below, as any other |
//! | `GET /login`, `GET /login/…` | Identity's login page (C7), apart from the shell |
//! | `POST /login/ask`, `/login/answer` | A passkey asked for, and shown |
//! | `POST /login/invited`, `/login/register` | An invitation shown, and a passkey made with it |
//! | `POST /login/out` | Logging out |
//! | `GET /.well-known/oauth-authorization-server` | Who gives agents their tokens here (F-73), of identity (C7) |
//! | `GET /.well-known/oauth-protected-resource`, also with `/mcp` | For each address a token may be for, the same |
//! | `GET /authorize`, `GET /authorize/allow.js` | Identity's page "allow this client", to which a client sends a person (F-74) |
//! | `POST /authorize/show`, `/authorize/ask`, `/authorize/answer` | What it asks, a passkey asked for, and shown |
//! | `POST /token` | A client's code → its agent's token, in OAuth's own words |
//! | `POST /mcp` | An agent, with its token (F-73), in the words of MCP (F-84): `MCP.md` beside this crate. *Not opened by the program yet* |
//! | `GET /modules`, `GET /modules/modules.js` | Identity's page of the modules there are (F-98) |
//! | `POST /modules/list`, `/modules/ask`, `/modules/install` | Those there are; a passkey asked for, and shown: one is installed |
//! | `POST /api/drafts`, `/api/drafts/open`, `/api/drafts/step` | The modules the organisation makes for itself: every draft, one, and one step of it (F-101) |
//! | `GET /passkeys`, `GET /passkeys/passkeys.js` | Identity's page of a person's own passkeys |
//! | `POST /passkeys/list`, `/passkeys/ask`, `/passkeys/shown`, `/passkeys/add` | Those they have; one asked for, and shown; another made |
//! | `POST /passkeys/link`; `/login/linked`, `/login/added` | In its place, a link for another device; opened there, and a passkey made |
//! | `GET /confirm`, `GET /confirm/confirm.js` | Identity's confirmation page |
//! | `POST /api/confirm/<address>` | An act to confirm, asked by a client → a link to that page |
//! | `POST /confirm/show`, `/confirm/ask`, `/confirm/answer` | What is confirmed, a passkey asked for, and shown |
//! | `POST /api/page` | A request for a page (D-291), to presentation |
//! | `POST /api/action/<address>` | One action of the kind at that address, to the write gate |
//!
//! **No request without an identity** (D-174, point 8), but the pages, and
//! what OAuth requires to be published: who comes is asked of identity for each, from the session its browser keeps
//! ([`session`]), and never read from what is sent.
//!
//! A trial is served **to this machine alone** — a listener on any other
//! address is refused —, and a page of another site, open in the same
//! browser, reaches nothing: a request says the name of this machine, and
//! comes from no other origin.
//!
//! **Too much, or too slow, is refused before anything behind the doors is
//! asked** (D-199): [`limits`], [`connection`]. **After a fault, what is
//! behind the doors is opened again by itself**: [`line`].

mod acting;
mod agents;
mod connection;
mod edge;
mod limits;
mod line;
mod reached;
mod readings;
mod session;

use std::fmt::Display;
use std::net::TcpListener;
use std::time::{Duration, Instant};

use doors_in_shape::{Asked, Code, Drafting, FACTS, Refusal};
use identity::{People, Refused, With, door_1, door_7, door_8, door_10, door_11, door_12};
use kernel::{Id, Kernel};
use model_store::ModelStore;
use model_store::door_1::{At, SetResolver};
use module_lifecycle::{Drafts, Sets, door_6};
use presentation::door_1::{self as pages, compose};
use reactions_and_clock::{Clock, door_1 as clock};
use read_gate::door_1::{Asked as Reading, Cell, OnBehalf, Shown, Value, one};
use read_gate::{Releases, door_4};
use shared::json::Json;
use write_gate::door_1::{After, By, CONFIRMED, FOUND, submit};
use write_gate::{Answer, Fault};

pub use line::Again;
use reached::Reached;
use session::{Reply, Session, Who};

/// What the program opened: the one organisation it serves.
pub struct Opened<'a> {
    pub kernel: Kernel,
    pub graph: &'a ModelStore,
    pub sets: Sets<'a>,
    pub drafts: Drafts,
    pub clock: Clock,
    pub releases: Releases,
    pub people: People,
}

#[derive(Debug)]
pub enum Error {
    /// Nothing is served to the network but by a proxy on this machine.
    NotThisMachine,
    /// An organisation is reached over HTTPS, by a name.
    NotAnAddress,
    /// What it holds cannot be read: which part, never its words (D-230).
    NotReady(&'static str),
    Network(std::io::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotThisMachine => f.write_str("it is served to this machine alone"),
            Error::NotAnAddress => {
                f.write_str("an organisation's address is https:// and its name")
            }
            Error::NotReady(part) => write!(f, "{part} cannot be read"),
            Error::Network(e) => write!(f, "the network: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// The web shell as it was built (C14): handed on as it is, never read.
pub struct Shell {
    pub page: Vec<u8>,
    pub script: Vec<u8>,
    pub style: Vec<u8>,
    pub icon: Vec<u8>,
}

/// Everything behind the doors, for the one organisation of a trial.
pub(crate) struct Behind<'a> {
    opened: Opened<'a>,
    again: &'a dyn Again,
    stuck: bool,
    /// Where facts come from (FACT-19): a label of the system's, never a
    /// person's writing (F-31).
    source: &'static str,
}

/// An agent proposes, and what it proposes is no part of a form (slice 4).
const PROPOSE: &str = "uniti-base/approvals/propose";

/// What a person makes on identity's page of their own passkeys (F-55).
const REGISTER_PASSKEY: &str = "uniti-base/system/register_passkey";
const LANGUAGE: &str = "en";
/// Whoever is no member, or no longer, does not come in.
const IS_MEMBER: &str = "uniti-base/permissions/is_member";

/// Whether agents are let in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agents {
    /// Nor is any allowed, or given a token.
    NotAtAll,
    /// `/mcp` is a door that is not there.
    NoDoor,
    AtMcp,
}

/// Serves a trial organisation until the program ends; `again`: how it is
/// opened again after a fault. **What stands behind the doors runs on the
/// caller's own thread**, which the program gives the room the deepest
/// answer takes (F-39).
pub fn trial(
    listener: TcpListener,
    build: &'static str,
    opened: Opened<'_>,
    again: &dyn Again,
    (shell, agents): (&Shell, Agents),
) -> Result<(), Error> {
    let port = listener.local_addr().map_err(Error::Network)?.port();
    let by = (Reached::Here(port), agents, "trial");
    serve(listener, build, opened, again, (shell, by))
}

/// Serves the organisation itself, as [`trial`], at its `address`: `https://`
/// and a name, to which a proxy on this machine answers, and hands on what it
/// is asked. *Not yet:* any agent let in (B-25).
pub fn organisation(
    listener: TcpListener,
    build: &'static str,
    opened: Opened<'_>,
    again: &dyn Again,
    (shell, address): (&Shell, &str),
) -> Result<(), Error> {
    let at = Reached::at(address).ok_or(Error::NotAnAddress)?;
    // A build that cannot read what an organisation uses is not healthy, and
    // is not kept (D-306, point 3): so this is asked before it says it is.
    match opened.sets.set(&opened.kernel, At::Current) {
        Ok(Some(_)) => {}
        Ok(None) => return Err(Error::NotReady("what is installed: nothing")),
        Err(_) => return Err(Error::NotReady("what is installed")),
    }
    let by = (at, Agents::NotAtAll, "web");
    serve(listener, build, opened, again, (shell, by))
}

fn serve(
    listener: TcpListener,
    build: &'static str,
    opened: Opened<'_>,
    again: &dyn Again,
    (shell, (reached, agents, source)): (&Shell, (Reached, Agents, &'static str)),
) -> Result<(), Error> {
    let at = listener.local_addr().map_err(Error::Network)?;
    if !at.ip().is_loopback() {
        return Err(Error::NotThisMachine);
    }
    let login = door_8::pages(&opened.people).clone();
    let published = door_7::published(&opened.people);
    let (line, jobs) = std::sync::mpsc::channel();
    std::thread::scope(|on| {
        let files = (shell, &login, &published);
        let edge = on.spawn(move || edge::serve(listener, build, line, files, (reached, agents)));
        line::run(opened, (again, source), &jobs);
        match edge.join() {
            Ok(served) => served.map_err(Error::Network),
            Err(fault) => std::panic::resume_unwind(fault),
        }
    })
}

/// An answer, and what the operator's log says of it: which part failed,
/// never the words of the failure, which may hold a value (D-230).
pub(crate) type Answered = ((u16, Json), Option<&'static str>);

fn fault(failed: &'static str, request: u64) -> Answered {
    let refusal = Refusal {
        code: Code::SystemError,
        why: "a fault of the system; it may be asked again".into(),
    };
    (doors_in_shape::refused(&refusal, request), Some(failed))
}

/// An action whose carrying out was broken off: it may be recorded, so it is
/// never told as not recorded (F-32).
fn unknown(request: u64) -> Answered {
    let why = "it is not known whether this was recorded; send it again with the same key";
    let refusal = Refusal {
        code: Code::RecordingUnknown,
        why: why.into(),
    };
    let answer = doors_in_shape::refused(&refusal, request);
    (
        answer,
        Some("action: broken off, or not open, behind the doors"),
    )
}

/// An act of identity, broken off: its page is looked at again, for the act
/// itself may be gone (F-59).
fn unknown_act(request: u64) -> Answered {
    let failed = "identity: broken off, or not open, behind the doors";
    stranger(Refused::Unknown(failed), request)
}

fn refused(code: Code, why: impl Into<String>, request: u64) -> Answered {
    let refusal = Refusal {
        code,
        why: why.into(),
    };
    (doors_in_shape::refused(&refusal, request), None)
}

fn unread(why: &str, request: u64) -> Answered {
    refused(Code::NotReadable, why, request)
}

/// What identity refused, told as the doors tell it.
fn stranger(of: Refused, request: u64) -> Answered {
    match of {
        Refused::NotRecognised => {
            let why = "this is not recognised, or no longer";
            refused(Code::NotRecognised, why, request)
        }
        Refused::Slowed(wait) => {
            let why = format!("it failed too often; try again in {wait} s");
            refused(Code::Slowed(wait), why, request)
        }
        Refused::NotReadable => unread("this is no answer of a passkey", request),
        Refused::TooLong(most) => {
            let why = format!("the reason holds at most {most} bytes, to be read on one page");
            refused(Code::TooLarge, why, request)
        }
        Refused::NotThere => (doors_in_shape::closed(), None),
        Refused::Closed => {
            let why = "a part of this is closed to you, so you cannot confirm it";
            refused(Code::ConfirmationClosed, why, request)
        }
        Refused::Changed => {
            let why = "this is no longer what you were shown; look at it again";
            refused(Code::ConfirmationChanged, why, request)
        }
        Refused::Fault(what) => fault(what, request),
        Refused::Unknown(what) => {
            let why =
                "it is not known whether this was recorded; look at it again in a little while";
            let (answer, _) = refused(Code::RecordingUnknown, why, request);
            (answer, Some(what))
        }
    }
}

/// **A page is answered on a beat** (F-60, decided by the system's owner):
/// how long it took would tell of what is closed to the one who asks — how
/// much refers to a person, or, on the longer beat of a search, that
/// something holds the words. The beat is counted from where its work began,
/// so that what else was waited for does not move it; it is waited for beside
/// the line, where nobody else waits with it.
const BEAT: Duration = Duration::from_millis(50);
const BEAT_OF_SEARCH: Duration = Duration::from_millis(250);

/// The first of these beats not before `worked`.
fn beat(of: Duration, worked: Duration) -> Duration {
    let beats = worked.as_micros().div_ceil(of.as_micros()).max(1);
    of * u32::try_from(beats).unwrap_or(u32::MAX)
}

/// Whether there is no door for a kind: an act of identity is made on the
/// system's own pages (F-26), and an organisation is founded once.
fn no_door(kind: &str) -> bool {
    kind == FOUND || CONFIRMED.contains(&kind)
}

/// The doors of the login page.
#[derive(Clone, Copy)]
pub(crate) enum Login {
    Ask,
    Answer,
    Invited,
    Register,
    Linked,
    Added,
}

/// What the confirmation page asks.
#[derive(Clone, Copy)]
pub(crate) enum Confirm {
    Show,
    Ask,
    Answer,
}

/// What the page of a person's own passkeys asks.
#[derive(Clone, Copy)]
pub(crate) enum Own {
    List,
    Ask,
    Shown,
    Add,
    Link,
}

/// What is asked of the drafts.
#[derive(Clone, Copy)]
pub(crate) enum OfDrafts {
    All,
    Open,
    Step,
}

/// What the page of the modules asks.
#[derive(Clone, Copy)]
pub(crate) enum Modules {
    List,
    Ask,
    Install,
}

enum Told {
    Question(identity::Question),
    Session(String),
}

impl Behind<'_> {
    /// Before an answer goes: whether the kernel can go on as it is.
    pub fn look(&mut self) {
        self.stuck = self.again.stuck(&self.opened.kernel);
    }

    fn now(&self) -> i64 {
        clock::instant(&self.opened.clock)
    }

    fn identity(&mut self) -> (&mut People, With<'_>) {
        let o = &mut self.opened;
        let with = With {
            kernel: &mut o.kernel,
            graph: o.graph,
            sets: &o.sets,
            drafts: &o.drafts,
            clock: &o.clock,
            releases: &mut o.releases,
        };
        (&mut o.people, with)
    }

    /// Whose the sessions shown are, and by which of them. A page of another
    /// port of this machine can put a cookie of the same name beside ours: it
    /// is passed over, unless it is a session too; then it is not known who
    /// is meant.
    fn recognise(
        &mut self,
        shown: &session::Shown,
    ) -> Result<(door_1::Recognised, String), Refused> {
        let now = self.now();
        let mut found = Err(Refused::NotRecognised);
        for value in &shown.sessions {
            match (
                door_1::recognise(&mut self.opened.people, value, now),
                &found,
            ) {
                (Err(Refused::NotRecognised), _) => {}
                (Ok(_), Ok(_)) => return Err(Refused::NotRecognised),
                (Ok(who), _) => found = Ok((who, value.clone())),
                (Err(why), _) => found = Err(why),
            }
        }
        found
    }

    /// Whether someone is a member at this moment: **one whose membership has
    /// ended does not log in, and what they have open ends at their next
    /// request** (B-25). Asked here and not by identity, which reads no content;
    /// of the read gate, by which everyone reads this of themselves. Not
    /// known, they do not come in either. *Until ending a login is an act of
    /// its own* (stage 3).
    pub(crate) fn is_member(&mut self, who: &Id) -> Result<bool, Refused> {
        let o = &mut self.opened;
        let at = (&o.kernel, o.graph);
        let reading = Self::as_themselves(who);
        let of = (who, Some(&[IS_MEMBER][..]));
        let read = one(
            at,
            (&o.sets, &o.clock),
            &mut o.releases,
            &reading,
            of.0,
            of.1,
        );
        let read = read.map_err(|_| Refused::Fault("login: whether they are a member"))?;
        let cell = read.of.and_then(|mut e| e.properties.remove(IS_MEMBER));
        match cell {
            Some(Cell::Shown(Shown::Value(Value::YesNo(is)))) => Ok(is),
            Some(Cell::Failed) => Err(Refused::Fault("login: whether they are a member")),
            _ => Ok(false),
        }
    }

    /// Those who come with these sessions come no more.
    fn ended(&mut self, sessions: &[String]) -> Refused {
        let people = &mut self.opened.people;
        let ended = sessions.iter().try_for_each(|v| door_8::out(people, v));
        ended.err().unwrap_or(Refused::NotRecognised)
    }

    /// The person, their session, and the new value of it, if any.
    pub fn whose(&mut self, shown: &session::Shown) -> Option<(String, String, Option<String>)> {
        let (who, session) = self.recognise(shown).ok()?;
        Some((who.person.as_str().to_owned(), session, who.renewed))
    }

    /// One door for a person: who comes first, then what they ask.
    pub fn person<R: Into<Reply>>(
        &mut self,
        shown: &session::Shown,
        request: u64,
        ask: impl FnOnce(&mut Behind<'_>, &Id) -> R,
    ) -> Reply {
        let counted = |(who, _): &(door_1::Recognised, String)| {
            shown.counted.as_deref() == Some(who.person.as_str())
        };
        let found = self.recognise(shown).and_then(|f| {
            // Nobody acts whom the limits did not count.
            counted(&f).then_some(f).ok_or(Refused::NotRecognised)
        });
        let found = found.and_then(|f| match self.is_member(&f.0.person)? {
            true => Ok(f),
            false => Err(self.ended(&shown.sessions)),
        });
        let (who, session) = match found {
            Ok(found) => found,
            Err(why) => {
                let who = match why {
                    Refused::NotRecognised => Who::Nobody,
                    _ => Who::NotAsked,
                };
                let reply = Reply::from(stranger(why, request));
                return Reply { who, ..reply };
            }
        };
        // A page drawn for one person never acts as another, who logged in
        // meanwhile in the same browser.
        let meant = shown.person.as_deref();
        let answered = if meant.is_some_and(|p| p != who.person.as_str()) {
            let why = "another person is logged in here now";
            refused(Code::NotRecognised, why, request).into()
        } else {
            ask(self, &who.person).into()
        };
        Reply {
            session: who.renewed.map(Session::Is),
            who: Who::Person(who.person.as_str().to_owned(), session),
            ..answered
        }
    }

    /// Identity's own pages: nobody is known yet.
    pub fn login(
        &mut self,
        door: Login,
        shown: &session::Shown,
        body: &[u8],
        request: u64,
    ) -> Reply {
        let now = self.now();
        let (i, mut with) = self.identity();
        let read = |r: Refusal| Reply::from((doors_in_shape::refused(&r, request), None));
        let told = match door {
            Login::Ask => door_8::ask(i, now).map(Told::Question),
            Login::Answer => match doors_in_shape::answered(body) {
                Ok(a) => {
                    let of = (a.question.as_str(), a.answer.as_str());
                    door_8::answer(i, &mut with, of, now).map(Told::Session)
                }
                Err(r) => return read(r),
            },
            Login::Invited => match doors_in_shape::invitation(body) {
                Ok(secret) => door_10::invited(i, &mut with, &secret, now).map(Told::Question),
                Err(r) => return read(r),
            },
            Login::Linked => match doors_in_shape::link(body) {
                Ok(secret) => door_10::linked(i, &mut with, &secret, now).map(Told::Question),
                Err(r) => return read(r),
            },
            Login::Added => match doors_in_shape::answered(body) {
                Ok(a) => {
                    let of = (a.question.as_str(), a.answer.as_str());
                    door_10::add_there(i, &mut with, of, now).map(Told::Session)
                }
                Err(r) => return read(r),
            },
            Login::Register => match doors_in_shape::answered(body) {
                Ok(a) => {
                    let of = (a.question.as_str(), a.answer.as_str());
                    door_10::register(i, &mut with, of, now).map(Told::Session)
                }
                Err(r) => return read(r),
            },
        };
        let told = told.and_then(|told| match told {
            Told::Session(value) => self.begun(value, now),
            asked => Ok(asked),
        });
        match told {
            Ok(Told::Question(q)) => (doors_in_shape::asked(&q.question, &q.ask), None).into(),
            Ok(Told::Session(value)) => {
                // The one this browser had before ends with it.
                let i = &mut self.opened.people;
                let ended = shown.sessions.iter().try_for_each(|v| door_8::out(i, v));
                let failed = ended.err().map(|_| "login: ending the session before");
                let who = door_1::recognise(i, &value, now).ok();
                Reply {
                    answered: (doors_in_shape::logged(true), failed),
                    who: who.map_or(Who::NotAsked, |who| {
                        Who::Person(who.person.as_str().to_owned(), value.clone())
                    }),
                    session: Some(Session::Is(value)),
                    held: None,
                    written: None,
                }
            }
            Err(why) => {
                // Every failed passkey is in the log, and nothing of whose
                // (D-220): somebody may be trying to get in.
                let tried = match (door, &why) {
                    (Login::Answer, Refused::NotRecognised) => Some("login: a passkey not proved"),
                    (Login::Answer, Refused::Slowed(_)) => Some("login: a passkey slowed"),
                    (Login::Linked | Login::Added, Refused::NotRecognised) => {
                        Some("login: a link for another device not known")
                    }
                    (_, Refused::NotRecognised) => Some("login: an invitation not known"),
                    _ => None,
                };
                let (answer, failed) = stranger(why, request);
                (answer, failed.or(tried)).into()
            }
        }
    }

    /// A session just begun, where it is a member's.
    fn begun(&mut self, session: String, now: i64) -> Result<Told, Refused> {
        let who = door_1::recognise(&mut self.opened.people, &session, now)?;
        match self.is_member(&who.person) {
            Ok(true) => Ok(Told::Session(session)),
            Ok(false) => Err(self.ended(&[session])),
            Err(why) => {
                self.ended(&[session]);
                Err(why)
            }
        }
    }

    /// At once; and told so also where there was no session.
    pub fn out(&mut self, shown: &session::Shown, request: u64) -> Reply {
        let people = &mut self.opened.people;
        let mut all = shown.sessions.iter();
        match all.try_for_each(|v| door_8::out(people, v)) {
            Ok(()) => Reply {
                answered: (doors_in_shape::logged(false), None),
                session: Some(Session::Ended),
                who: Who::Nobody,
                held: None,
                written: None,
            },
            Err(why) => stranger(why, request).into(),
        }
    }

    /// Path 7 of §2: a page, composed for its reader.
    pub fn page(&mut self, who: &Id, body: &[u8], request: u64) -> Reply {
        let asked = match doors_in_shape::page(body) {
            Ok(asked) => asked,
            Err(r) => return (doors_in_shape::refused(&r, request), None).into(),
        };
        // Once it is read: a long request would move the beat.
        let began = Instant::now();
        let mut reply = Reply::from(self.composed(who, &asked, request));
        let of = match asked.search {
            Some(_) => BEAT_OF_SEARCH,
            None => BEAT,
        };
        reply.held = Some(began + beat(of, began.elapsed()));
        reply
    }

    fn composed(&mut self, who: &Id, asked: &Asked, request: u64) -> Answered {
        let o = &mut self.opened;
        let (confirmed, mut no_door): (Vec<&str>, Vec<&str>) =
            CONFIRMED.into_iter().partition(|k| door_11::confirms(k));
        no_door.extend([FOUND, PROPOSE]);
        let asked = pages::Asked {
            reader: who,
            page: asked.page.as_ref(),
            after: asked.after.as_ref(),
            search: asked.search.as_deref(),
            language: LANGUAGE,
            no_door: &no_door,
            confirmed: &confirmed,
            stated: &door_11::STATED,
            own: &[(REGISTER_PASSKEY, pages::Own::AddPasskey)],
        };
        let at = (&o.kernel, o.graph);
        let composed = compose(at, (&o.sets, &o.clock), &mut o.releases, &asked);
        match composed {
            Ok(page) => ((200, page.to_json()), None),
            Err(pages::Error::NotThere) => (doors_in_shape::closed(), None),
            Err(pages::Error::NoForm) => {
                unread("there is no form for this kind of action", request)
            }
            Err(pages::Error::NotAsked(why)) => unread(why, request),
            Err(pages::Error::NotBorn) => fault("page: nothing is installed", request),
            Err(pages::Error::Read(_)) => fault("page: the read gate", request),
            Err(pages::Error::Model(_)) => fault("page: the graph", request),
        }
    }

    /// Path 1 of §2: one action, to the write gate; its answer, through the
    /// read gate, back.
    pub fn action(&mut self, who: &Id, kind: &str, body: &[u8], request: u64) -> Answered {
        if no_door(kind) {
            return unread("there is no door for this kind of action", request);
        }
        let sent = match doors_in_shape::action(kind, body, (who, self.source), FACTS) {
            Ok(sent) => sent,
            Err(r) => return (doors_in_shape::refused(&r, request), None),
        };
        let o = &mut self.opened;
        let mut answers = submit(
            &mut o.kernel,
            o.graph,
            &o.sets,
            &o.clock,
            &By::Doors,
            &[sent],
            After::Stop,
        );
        let Some(answer) = answers.pop() else {
            return unknown(request);
        };
        self.told(who, &answer, request)
    }

    /// A client asks where a person confirms an act: a link, no secret.
    pub fn confirm_at(&mut self, who: &Id, kind: &str, body: &[u8], request: u64) -> Answered {
        if !door_11::confirms(kind) {
            return unread("no act of this kind is confirmed here", request);
        }
        let sent = match doors_in_shape::action(kind, body, (who, self.source), FACTS) {
            Ok(sent) => sent,
            Err(r) => return (doors_in_shape::refused(&r, request), None),
        };
        let now = self.now();
        match door_11::link(&mut self.opened.people, sent, now) {
            Ok(act) => (doors_in_shape::linked(&act), None),
            Err(Refused::NotReadable) => {
                unread("the act holds what its page would not show", request)
            }
            Err(why) => stranger(why, request),
        }
    }

    /// The drafts of the organisation's own modules, for one who may draft
    /// (F-101).
    pub fn drafts(&mut self, who: &Id, door: OfDrafts, body: &[u8], request: u64) -> Answered {
        let o = &self.opened;
        let at = door_6::At {
            kernel: &o.kernel,
            graph: o.graph,
            sets: &o.sets,
            clock: &o.clock,
            drafts: &o.drafts,
        };
        let read = |r: Refusal| (doors_in_shape::refused(&r, request), None);
        let whole = |d: door_6::Draft| {
            let others = door_6::others(at)?;
            Ok(doors_in_shape::draft(&d, &others))
        };
        let told = match door {
            OfDrafts::All => door_6::all(at, who).map(|all| doors_in_shape::drafts(&all)),
            OfDrafts::Open => match doors_in_shape::draft_of(body) {
                Ok(module) => door_6::draft(at, who, &module).and_then(whole),
                Err(r) => return read(r),
            },
            OfDrafts::Step => match doors_in_shape::drafting(body) {
                Ok(Drafting::Begin { label }) => door_6::begin(at, who, &label).and_then(whole),
                Ok(Drafting::Step { module, step }) => {
                    door_6::step(at, who, &module, step).and_then(whole)
                }
                Ok(Drafting::Discard { module }) => {
                    door_6::discard(at, who, &module).map(|()| doors_in_shape::discarded())
                }
                Err(r) => return read(r),
            },
        };
        match told {
            Ok(told) => (told, None),
            Err(door_6::NotMade::Wrong(why)) => (doors_in_shape::not_made(&why), None),
            Err(door_6::NotMade::NoRight) => {
                let why = "Only an administrator makes modules here.";
                (doors_in_shape::not_made(why), None)
            }
            Err(door_6::NotMade::NotThere) => (doors_in_shape::closed(), None),
            Err(door_6::NotMade::Drafts(_)) => fault("drafts: their folder", request),
            Err(door_6::NotMade::Error(_)) => fault("drafts: what is installed", request),
        }
    }

    /// Identity's page of the modules there are, for the person logged in
    /// (F-98).
    pub fn modules(&mut self, who: &Id, door: Modules, body: &[u8], request: u64) -> Answered {
        let now = self.now();
        let (i, mut with) = self.identity();
        let read = |r: Refusal| (doors_in_shape::refused(&r, request), None);
        let told = match door {
            Modules::List => {
                door_12::modules(i, &with, who).map(|all| doors_in_shape::modules(&all))
            }
            Modules::Ask => match doors_in_shape::wanted(body) {
                Ok((module, version)) => {
                    let asked = door_12::ask_to_install(i, &with, who, (&module, &version), now);
                    asked.map(|q| doors_in_shape::asked(&q.question, &q.ask))
                }
                Err(r) => return read(r),
            },
            Modules::Install => match doors_in_shape::answered(body) {
                Ok(a) => {
                    let of = (a.question.as_str(), a.answer.as_str());
                    let done = door_12::install(i, &mut with, who, of, now);
                    done.map(|done| match done {
                        door_12::Installs::Done => doors_in_shape::installed(),
                        door_12::Installs::Not(why) => doors_in_shape::not_installed(&why),
                    })
                }
                Err(r) => return read(r),
            },
        };
        match told {
            Ok(told) => (told, None),
            Err(why) => {
                // As at logging in (D-220).
                let tried = match (door, &why) {
                    (Modules::Install, Refused::NotRecognised) => {
                        Some("installing: a passkey not proved")
                    }
                    (Modules::Install, Refused::Slowed(_)) => Some("installing: a passkey slowed"),
                    _ => None,
                };
                let (answer, failed) = stranger(why, request);
                (answer, failed.or(tried))
            }
        }
    }

    /// Identity's page of their own passkeys, for the person logged in.
    pub fn passkeys(&mut self, who: &Id, door: Own, body: &[u8], request: u64) -> Answered {
        let now = self.now();
        let (i, mut with) = self.identity();
        let given = match door {
            Own::List | Own::Ask => Ok(Default::default()),
            Own::Shown | Own::Add => doors_in_shape::answered(body),
            Own::Link => doors_in_shape::question(body).map(|question| doors_in_shape::Answered {
                question,
                answer: String::new(),
            }),
        };
        let given = match given {
            Ok(given) => given,
            Err(r) => return (doors_in_shape::refused(&r, request), None),
        };
        let of = (given.question.as_str(), given.answer.as_str());
        let asked = |q: identity::Question| doors_in_shape::asked(&q.question, &q.ask);
        let told = match door {
            Own::List => door_10::passkeys(i, who).map(|all| doors_in_shape::passkeys(&all)),
            Own::Ask => door_10::ask(i, who, now).map(asked),
            Own::Shown => door_10::may_add(i, &mut with, who, of, now).map(asked),
            Own::Link => {
                let made = door_10::link(i, who, of.0, now);
                made.map(|secret| doors_in_shape::link_made(&secret))
            }
            Own::Add => {
                let added = door_10::add(i, &mut with, who, of, now);
                added.map(|()| doors_in_shape::added())
            }
        };
        match told {
            Ok(told) => (told, None),
            Err(why) => {
                // As at logging in (D-220).
                let tried = match (door, &why) {
                    (Own::Shown, Refused::NotRecognised) => Some("adding: a passkey not proved"),
                    (Own::Shown, Refused::Slowed(_)) => Some("adding: a passkey slowed"),
                    _ => None,
                };
                let (answer, failed) = stranger(why, request);
                (answer, failed.or(tried))
            }
        }
    }

    /// Whether what is confirmed is revoking a passkey of who confirms it:
    /// nobody is held back from that (F-57).
    pub fn revokes_own(&mut self, who: &Id, body: &[u8]) -> bool {
        let now = self.now();
        let answered = doors_in_shape::answered(body);
        answered.is_ok_and(|a| door_12::revokes_own(self.identity().0, who, &a.question, now))
    }

    /// Identity's confirmation page, for the person logged in.
    pub fn confirm(&mut self, who: &Id, door: Confirm, body: &[u8], request: u64) -> Answered {
        let now = self.now();
        let (i, mut with) = self.identity();
        let read = |r: Refusal| (doors_in_shape::refused(&r, request), None);
        let done = match door {
            Confirm::Show => match doors_in_shape::act(body) {
                Ok(act) => match door_12::shown(i, &mut with, (who, &act), now) {
                    Ok(shown) => {
                        // Why it would be refused now, through the read gate
                        // as any answer of the write gate (D-375).
                        let refused = shown.refused.clone().map(Answer::Rejected);
                        let refused = refused.map(|r| self.told(who, &r, request));
                        let failed = refused.as_ref().and_then(|(_, failed)| *failed);
                        let refused = refused.map(|((_, told), _)| told);
                        let mentions = doors_in_shape::warned(&shown.warnings);
                        let (open, unjudged) = self.open(&Self::as_themselves(who), &mentions);
                        let warned = doors_in_shape::warnings_told(&shown.warnings, &open);
                        let told = doors_in_shape::shown(&shown, refused, warned);
                        return (told, failed.or(unjudged));
                    }
                    Err(why) => Err(why),
                },
                Err(r) => return read(r),
            },
            Confirm::Ask => match doors_in_shape::asks(body) {
                Ok((act, shown)) => match door_12::ask(i, &mut with, who, (&act, &shown), now) {
                    Ok(q) => return (doors_in_shape::asked(&q.question, &q.ask), None),
                    Err(why) => Err(why),
                },
                Err(r) => return read(r),
            },
            Confirm::Answer => match doors_in_shape::answered(body) {
                Ok(a) => door_12::confirm(i, &mut with, who, (&a.question, &a.answer), now),
                Err(r) => return read(r),
            },
        };
        match done {
            Ok(done) => {
                let (answer, failed) = self.told(who, &done.answer, request);
                // Of an approval: what became of the action approved.
                let carried = match &done.answer {
                    Answer::Recorded(r) => r.carried_out.as_deref(),
                    _ => None,
                };
                let carried = carried.map(|of| self.told(who, of, request));
                let failed = failed.or(carried.as_ref().and_then(|(_, failed)| *failed));
                let carried = carried.map(|((_, told), _)| told);
                (doors_in_shape::done(answer, &done, carried), failed)
            }
            Err(why) => {
                // As at logging in (D-220).
                let tried = match (door, &why) {
                    (Confirm::Answer, Refused::NotRecognised) => {
                        Some("confirming: a passkey not proved")
                    }
                    (Confirm::Answer, Refused::Slowed(_)) => Some("confirming: a passkey slowed"),
                    _ => None,
                };
                let (answer, failed) = stranger(why, request);
                (answer, failed.or(tried))
            }
        }
    }

    /// A person, reading for themselves, now.
    fn as_themselves<'r>(who: &'r Id) -> Reading<'r> {
        Reading {
            reader: who,
            on_behalf: OnBehalf::Themselves,
            now: None,
            t: None,
            r: None,
        }
    }

    /// Which of these the reader may be told of. What cannot be judged is
    /// closed, and why goes to the log: the outcome itself is told all the
    /// same, for it may be recorded already.
    fn open(
        &self,
        reading: &Reading<'_>,
        of: &[(&Id, Option<&str>)],
    ) -> (Vec<bool>, Option<&'static str>) {
        if of.is_empty() {
            return (Vec::new(), None);
        }
        let o = &self.opened;
        let at = (&o.kernel, o.graph);
        match door_4::told(at, (&o.sets, &o.clock), reading, of) {
            Ok(open) => (open, None),
            Err(_) => (Vec::new(), Some("action: the read gate, for its answer")),
        }
    }

    /// An answer of the write gate, through the read gate, to who wrote.
    fn told(&self, who: &Id, answer: &Answer, request: u64) -> Answered {
        self.told_to(&Self::as_themselves(who), answer, request)
    }

    fn told_to(&self, reading: &Reading<'_>, answer: &Answer, request: u64) -> Answered {
        let failed = match answer {
            Answer::Fault(Fault::System(_)) => Some("action: the write gate"),
            Answer::Fault(Fault::WritingClosed) => Some("action: writing is closed"),
            Answer::Fault(Fault::RecordingUnknown) => Some("action: not known if recorded"),
            _ => None,
        };
        let mentions = doors_in_shape::mentions(answer);
        let (open, unjudged) = self.open(reading, &mentions);
        let answered = doors_in_shape::answer(answer, &open, LANGUAGE, request);
        (answered, failed.or(unjudged))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_answered_on_a_beat() {
        let of = |us| beat(BEAT_OF_SEARCH, Duration::from_micros(us)).as_millis();
        assert_eq!([0, 1, 14_000, 21_000, 250_000].map(of), [250; 5]);
        assert_eq!([250_001, 500_000].map(of), [500; 2]);
        let of = |us| beat(BEAT, Duration::from_micros(us)).as_millis();
        assert_eq!([0, 9_400, 12_100, 50_001].map(of), [50, 50, 50, 100]);
    }
}
