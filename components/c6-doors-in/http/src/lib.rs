//! C6 — Doors in: **the one edge of the network**, over HTTP with JSON, as
//! far as slice 2 of stage 1: a trial on the local machine.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c6-doors-in.md`,
//! "Concept and boundaries", "Writing in", "Reading out"; §2, paths 1 and 7.
//! The exact writing of the doors is F-50.
//!
//! | Door | Is |
//! |---|---|
//! | `GET /health` | `ok <build>` |
//! | `GET /`, `GET /shell/…` | The web shell's files (C14): a client of the doors below, as any other |
//! | `POST /api/page` | A request for a page (D-291), to presentation |
//! | `POST /api/action/<address>` | One action of the kind at that address, to the write gate |
//!
//! **There is no login yet** (slice 3): whoever reaches the doors of a trial
//! is taken for its founder. So a trial is served **to this machine alone** —
//! a listener on any other address is refused —, over a **test kernel**, and
//! a page of another site, open in the same browser, reaches nothing: a
//! request says the name of this machine, and comes from no other origin.
//!
//! *Not yet*, before a door opens to the outside (slice 3): who comes, the
//! limits of rate, and the time a caller may take to send a request.

mod edge;

use std::fmt::Display;
use std::net::TcpListener;

use doors_in_shape::{Asked, Code, Refusal};
use kernel::{Id, Kernel};
use model_store::ModelStore;
use module_lifecycle::Sets;
use module_lifecycle::door_2::{Founding, NotBorn, trial as found};
use presentation::door_1::{self as pages, compose};
use reactions_and_clock::Clock;
use read_gate::{Releases, door_1::Asked as Reading, door_4};
use shared::json::Json;
use write_gate::door_1::{After, By, CONFIRMED, FOUND, submit};
use write_gate::{Answer, Fault};

/// What the program opened, for a trial.
pub struct Opened {
    /// A test kernel just made, not born.
    pub kernel: Kernel,
    pub graph: &'static ModelStore,
    pub sets: Sets<'static>,
    pub clock: Clock,
    pub releases: Releases,
}

#[derive(Debug)]
pub enum Error {
    /// A trial has no login: it is never served to the network.
    NotThisMachine,
    NotBorn(NotBorn),
    Network(std::io::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotThisMachine => {
                f.write_str("a trial is served to this machine alone: it has no login yet")
            }
            Error::NotBorn(e) => write!(f, "the trial organisation was not born: {e:?}"),
            Error::Network(e) => write!(f, "the network: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// The organisation a trial is made with.
pub struct Trial {
    pub organisation: String,
    /// Its offset, as `+07:00`.
    pub time_zone: String,
    pub founder: String,
    pub email: Option<String>,
    /// `owner/module@version`: the birth package, and what is tried.
    pub application: String,
    pub shell: Shell,
}

/// The web shell as it was built (C14): handed on as it is, never read.
pub struct Shell {
    pub page: Vec<u8>,
    pub script: Vec<u8>,
    pub style: Vec<u8>,
    pub icon: Vec<u8>,
}

/// Everything behind the doors, for the one organisation of a trial.
pub(crate) struct Behind {
    opened: Opened,
    /// Who reads and acts: the founder. Identity's to say from slice 3.
    who: Id,
}

/// Where facts come from (FACT-19): a label of the system's, never a
/// person's writing (F-31).
const SOURCE: &str = "trial";
const LANGUAGE: &str = "en";

/// Founds the trial organisation, and serves it until the program ends.
pub fn trial(
    listener: TcpListener,
    build: &'static str,
    mut opened: Opened,
    of: &Trial,
) -> Result<(), Error> {
    let at = listener.local_addr().map_err(Error::Network)?;
    if !at.ip().is_loopback() {
        return Err(Error::NotThisMachine);
    }
    let founding = Founding {
        name: of.organisation.clone(),
        time_zone: of.time_zone.clone(),
        founder_name: of.founder.clone(),
        founder_email: of.email.clone(),
        shell: format!("http://localhost:{}/", at.port()),
    };
    let born = found(
        &mut opened.kernel,
        opened.graph,
        &opened.sets,
        &opened.clock,
        &founding,
        &of.application,
    )
    .map_err(Error::NotBorn)?;
    eprintln!("uniti: open {}", founding.shell);
    let behind = Behind {
        opened,
        who: born.founder,
    };
    edge::serve(listener, build, behind, &of.shell).map_err(Error::Network)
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
    (answer, Some("action: broken off behind the doors"))
}

fn unread(why: &str, request: u64) -> Answered {
    let refusal = Refusal {
        code: Code::NotReadable,
        why: why.into(),
    };
    (doors_in_shape::refused(&refusal, request), None)
}

/// Whether there is no door for a kind: an act of identity is made on the
/// system's own pages (F-26), and an organisation is founded once.
fn no_door(kind: &str) -> bool {
    kind == FOUND || CONFIRMED.contains(&kind)
}

impl Behind {
    /// Path 7 of §2: a page, composed for its reader.
    pub fn page(&mut self, body: &[u8], request: u64) -> Answered {
        let Asked { page, after } = match doors_in_shape::page(body) {
            Ok(asked) => asked,
            Err(r) => return (doors_in_shape::refused(&r, request), None),
        };
        let o = &mut self.opened;
        let mut no_door = vec![FOUND];
        no_door.extend(CONFIRMED);
        let asked = pages::Asked {
            reader: &self.who,
            page: page.as_ref(),
            after: after.as_ref(),
            language: LANGUAGE,
            no_door: &no_door,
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
    pub fn action(&mut self, kind: &str, body: &[u8], request: u64) -> Answered {
        if no_door(kind) {
            return unread("there is no door for this kind of action", request);
        }
        let sent = match doors_in_shape::action(kind, body, &self.who, SOURCE) {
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
        let failed = match &answer {
            Answer::Fault(Fault::System(_)) => Some("action: the write gate"),
            Answer::Fault(Fault::WritingClosed) => Some("action: writing is closed"),
            Answer::Fault(Fault::RecordingUnknown) => Some("action: not known if recorded"),
            _ => None,
        };
        let mentions = doors_in_shape::mentions(&answer);
        let reading = Reading {
            reader: &self.who,
            now: None,
            t: None,
            r: None,
        };
        let at = (&o.kernel, o.graph);
        // What cannot be judged is closed: the outcome itself is told all the
        // same, for it may be recorded already.
        let (open, unjudged) = match mentions.is_empty() {
            true => (Vec::new(), None),
            false => match door_4::told(at, (&o.sets, &o.clock), &reading, &mentions) {
                Ok(open) => (open, None),
                Err(_) => (Vec::new(), Some("action: the read gate, for its answer")),
            },
        };
        let answered = doors_in_shape::answer(&answer, &open, LANGUAGE, request);
        (answered, failed.or(unjudged))
    }
}
