//! **The page "allow this client"** (door 9; C7, "Agents and outside
//! systems", point 1; F-74): a client sends a person here, and the person
//! says whether its agent may work for them, and until when.
//!
//! 1. What the client asks is read from the address it sent them with, each
//!    time anew: nothing is kept of a page that was only looked at. What is
//!    wrong with the client, or with where it returns, leads nowhere.
//! 2. A touch of their passkey answers a question made for **exactly what was
//!    shown**, and for the end they chose.
//! 3. The client allowed waits, is recorded through the write gate, and is
//!    known from then on; after a crash it is carried out at the next start,
//!    without a code (D-344).
//!    One that the kernel knows, and the store of logins does not, is found
//!    there by its identifier, once the person confirmed (F-86).
//! 4. **While its task lives, it goes on with that one**, until the end that
//!    stands: nothing is recorded anew.
//!
//! *Not yet:* a workflow; an advance approval for the one task.

use std::fmt;

use identity_clients::{Asked as Request, Error, Goes, Refused as NotAsked, Wrong, asked};
use identity_logins::{Allowing, Allows, Bound, Client};
use kernel::{Id, Value};
use read_gate::door_6;
use shared::canonical::fingerprint;
use shared::json::Json;
use shared::written::write_instant;
use write_gate::door_1::{One, Part, Sent, identifier};
use write_gate::{Answer, Fault};

use crate::confirming::name;
use crate::{Asked, KERNEL, LOGINS, People, Question, Refused, With, fault, own_act, submitted};

const ALLOW: &str = "uniti-base/system/allow_client";

const HOUR: i64 = 60 * 60;
const DAY: i64 = 24 * HOUR;
/// How long a client may be allowed for, the first unless another is chosen;
/// never longer than the last (F-74, point 1).
const LIVES: [i64; 4] = [8 * HOUR, DAY, 7 * DAY, 30 * DAY];

/// What comes of a client sending a person here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Comes {
    Wants(Wants),
    /// Told here, and it leads nowhere.
    Nowhere(Wrong),
    /// Told here; the person may go back with it, to that address.
    Back(Error, String),
}

/// What the page shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wants {
    pub organisation: String,
    /// For whom it would work: who is logged in.
    pub person: String,
    /// What the client calls itself: its own claim.
    pub name: Option<String>,
    /// The host it is known by.
    pub host: String,
    pub goes: Goes,
    /// It returns to other places than when this person last allowed it.
    pub changed: bool,
    pub until: Until,
    /// Where the person goes who does not allow it.
    pub denied: String,
    /// Of all of it, and of what was asked.
    pub fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Until {
    /// The person says which of these.
    Chosen(Vec<i64>),
    /// They allowed it before, until then.
    Stands(i64),
}

/// What came of allowing.
#[derive(Clone, PartialEq)]
pub enum Allowed {
    /// The address to go to, with a code.
    To(String),
    /// The write gate's refusal, not yet filtered for who reads it.
    Refused(Answer),
}

/// Never the address: a code is in it.
impl fmt::Debug for Allowed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Allowed::To(_) => f.write_str("To(..)"),
            Allowed::Refused(answer) => f.debug_tuple("Refused").field(answer).finish(),
        }
    }
}

/// A question to the person's device, and what it is about.
pub(crate) struct Touch {
    pub login: String,
    request: Request,
    until: i64,
    shown: String,
}

fn text(of: &str) -> Part {
    Part::Value(Value::Text {
        text: of.to_owned(),
        lang: None,
    })
}

impl People {
    /// What the page shows of what a client asks (door 9), read at this
    /// moment. `query`: of the address the client sent the person with.
    pub fn to_allow(
        &mut self,
        with: &mut With<'_>,
        (person, query): (&Id, &str),
        now: i64,
    ) -> Result<Comes, Refused> {
        let known = |identifier: &str| self.clients.get(identifier);
        let request = match asked(&self.server, known, query) {
            Ok(request) => request,
            Err(NotAsked::Here(wrong)) => return Ok(Comes::Nowhere(wrong)),
            Err(NotAsked::Back(error, to)) => return Ok(Comes::Back(error, to)),
        };
        // Where this fails, what is shown is of before it; who has a task that
        // lives goes on all the same.
        let _ = self.settle_allowing(with, Some(&request.client.identifier));
        let shown = self.shows(with, (person, &request), now)?;
        Ok(Comes::Wants(shown))
    }

    fn shows(
        &self,
        with: &mut With<'_>,
        (person, request): (&Id, &Request),
        now: i64,
    ) -> Result<Wants, Refused> {
        let reading = reading(person, now);
        let at = (&*with.kernel, with.graph);
        let from = (with.sets, with.clock);
        let read = door_6::confirmation(at, from, with.releases, &reading, ALLOW, &[], &[]);
        let read = read.map_err(fault("identity: who allows a client"))?;
        let read = read.ok_or(Refused::Closed)?;
        let client = &request.client;
        let of = (KERNEL, client.identifier.as_str());
        let login = self.own(person)?;
        let returned = self.logins.returned(&login, of).map_err(fault(LOGINS))?;
        let task = self.logins.task(&login, of, now).map_err(fault(LOGINS))?;
        let mut shown = Wants {
            organisation: name(&read.organisation),
            person: name(&read.person),
            name: client.name.clone(),
            host: client.host(),
            goes: request.goes(),
            changed: returned.is_some_and(|before| before != client.returning()),
            until: match task {
                Some(task) => Until::Stands(task.until),
                None => Until::Chosen(LIVES.map(|of| now + of).into()),
            },
            denied: request.denied(&self.server),
            fingerprint: String::new(),
        };
        let address = self.server.address(request.address);
        shown.fingerprint = printed(person, (request, &address), &shown);
        Ok(shown)
    }

    /// Asks for the touch that allows what was shown. `until`: the end the
    /// person chose, where none stands.
    pub fn ask_to_allow(
        &mut self,
        with: &mut With<'_>,
        (person, query): (&Id, &str),
        (shown, until): (&str, Option<i64>),
        now: i64,
    ) -> Result<Question, Refused> {
        let known = |identifier: &str| self.clients.get(identifier);
        let request = asked(&self.server, known, query).map_err(|_| Refused::Changed)?;
        let is = self.shows(with, (person, &request), now)?;
        let until = match (&is.until, until) {
            (Until::Stands(until), None) => *until,
            (Until::Chosen(_), Some(until)) if may_last(until, now) => until,
            _ => return Err(Refused::Changed),
        };
        if is.fingerprint != shown {
            return Err(Refused::Changed);
        }
        let login = self.own(person)?;
        let asked = self.site.show();
        let (ask, showing) = asked.map_err(fault("identity: asking for a passkey"))?;
        let touch = Touch {
            login,
            request,
            until,
            shown: is.fingerprint,
        };
        self.keep(ask, Asked::Allows(showing, Box::new(touch)), now)
    }

    /// The person's own passkey answered: the client is allowed, and the
    /// browser goes back to it with a code.
    pub fn allow(
        &mut self,
        with: &mut With<'_>,
        person: &Id,
        (question, answer): (&str, &str),
        now: i64,
    ) -> Result<Allowed, Refused> {
        let Asked::Allows(showing, touch) = self.take(question, now)? else {
            return Err(Refused::NotRecognised);
        };
        let Touch {
            login,
            request,
            until,
            shown,
        } = *touch;
        if self.own(person)? != login {
            return Err(Refused::NotRecognised);
        }
        self.prove(with, (showing, answer), Some(&login), now)?;
        // What waits of this client, whoever's, is known first: whether it
        // is a new one rests on it. Not where nothing is to be recorded.
        let settled = self.settle_allowing(with, Some(&request.client.identifier));
        let is = self.shows(with, (person, &request), now)?;
        if let Until::Chosen(_) = is.until {
            settled?;
        }
        if is.fingerprint != shown || until <= now {
            return Err(Refused::Changed);
        }
        let known = self.known(with, (person, &request), now)?;
        let allowing = allowing_of(&login, (&request, known), until)?;
        let allows = self.logins.allow(&allowing, now).map_err(fault(LOGINS))?;
        let task = match allows {
            Allows::GoesOn(task) => task.task,
            Allows::Waits => match self.carry_out_allowing(with, &allowing, Some(now))? {
                refused @ Answer::Rejected(_) => return Ok(Allowed::Refused(refused)),
                _ => allowing.task,
            },
            Allows::Another => {
                let waits = "identity: another allowing of this client waits";
                return Err(Refused::Fault(waits));
            }
        };
        let bound = Bound {
            address: self.server.address(request.address),
            back: request.back.clone(),
            challenge: request.challenge.clone(),
        };
        // The client is allowed; asked again, it is given its code.
        let code = self.logins.give(KERNEL, &task, &bound, now);
        let code = code.map_err(|_| Refused::Unknown(LOGINS))?;
        Ok(Allowed::To(request.allowed(&self.server, &code)))
    }

    /// The client, where it is recorded already: as the store of logins knows
    /// it, or else as the kernel does, by its identifier (F-86).
    fn known(
        &mut self,
        with: &mut With<'_>,
        (person, request): (&Id, &Request),
        now: i64,
    ) -> Result<Option<Client>, Refused> {
        let identifier = &request.client.identifier;
        let known = self.logins.client(KERNEL, identifier);
        if let Some(known) = known.map_err(fault(LOGINS))? {
            return Ok(Some(known));
        }
        let reading = reading(person, now);
        let at = (&*with.kernel, with.graph);
        let from = (with.sets, with.clock);
        let found = door_6::client(at, from, with.releases, &reading, identifier);
        let found = found.map_err(fault("identity: a client recorded before"))?;
        let Some((client, agent)) = found else {
            return Ok(None);
        };
        let of = Client {
            client: client.as_str().to_owned(),
            agent: agent.as_str().to_owned(),
        };
        let learnt = self.logins.learns(KERNEL, identifier, &of);
        // Known here by another identifier, it is not taken for this one: it
        // goes on as a new client would, and the write gate says why not.
        Ok(learnt.map_err(fault(LOGINS))?.then_some(of))
    }

    /// Recorded, it is allowed. **Whatever else the write gate answers, it
    /// never was**, so that it holds up nobody: of one submitted before, the
    /// gate looks for its key first. Only where the gate itself failed does it
    /// wait on, unless it was not recorded at the first try. `now`: of a first
    /// try; without, it was submitted before.
    pub(crate) fn carry_out_allowing(
        &mut self,
        with: &mut With<'_>,
        of: &Allowing,
        now: Option<i64>,
    ) -> Result<Answer, Refused> {
        let sent = sent(self.person(&of.login)?, of);
        let answer = sent.map_or(Answer::NotTried, |sent| submitted(with, sent));
        match &answer {
            Answer::Recorded(_) | Answer::First { .. } => {
                // Which tasks ended is asked where the time is known.
                let kept = self
                    .logins
                    .allowed(&of.request_key, now.unwrap_or(i64::MIN));
                kept.map_err(|_| Refused::Unknown(LOGINS))?;
                return Ok(answer);
            }
            Answer::Fault(Fault::RecordingUnknown) => {
                let waits = "identity: not known if allowing was recorded";
                return Err(Refused::Unknown(waits));
            }
            Answer::Fault(_) if now.is_none() => {
                return Err(Refused::Fault("identity: an allowing waits"));
            }
            _ => {}
        }
        let never = self.logins.not_allowed(&of.request_key);
        never.map_err(fault(LOGINS))?;
        match answer {
            Answer::Rejected(_) => Ok(answer),
            _ => Err(Refused::Fault("identity: allowing was not recorded")),
        }
    }

    /// What waits, of one client or of all, is recorded or never was. One
    /// that cannot be yet keeps no other from it.
    pub(crate) fn settle_allowing(
        &mut self,
        with: &mut With<'_>,
        identifier: Option<&str>,
    ) -> Result<(), Refused> {
        let all = self.logins.allowing().map_err(fault(LOGINS))?;
        let of = |a: &Allowing| identifier.is_none_or(|i| i == a.identifier);
        let mut settled = Ok(());
        for of in all.into_iter().filter(of) {
            let carried = self.carry_out_allowing(with, &of, None);
            settled = settled.and(carried.map(drop));
        }
        settled
    }
}

pub(crate) fn reading(person: &Id, now: i64) -> door_6::Asked<'_> {
    door_6::Asked {
        reader: person,
        on_behalf: door_6::OnBehalf::Themselves,
        now: Some(now),
        t: None,
        r: None,
    }
}

/// Its entities are those known, or chosen here (D-344).
fn allowing_of(
    login: &str,
    (request, known): (&Request, Option<Client>),
    until: i64,
) -> Result<Allowing, Refused> {
    let new = || {
        let new = identifier().map_err(fault("identity: an identifier"))?;
        Ok(new.as_str().to_owned())
    };
    let client = &request.client;
    // One that calls itself nothing is told by its host.
    let named = || client.name.clone().unwrap_or_else(|| client.host());
    let name = known.is_none().then(named);
    let (entity, agent) = match known {
        Some(known) => (known.client, known.agent),
        None => (new()?, new()?),
    };
    Ok(Allowing {
        request_key: new()?,
        login: login.to_owned(),
        kernel: KERNEL.to_owned(),
        identifier: client.identifier.clone(),
        client: entity,
        agent,
        name,
        returns: client.returning(),
        task: new()?,
        until,
    })
}

/// The act of allowing, written alike each time it is submitted; `None`: of
/// no entity, or no instant.
pub(crate) fn sent(person: Id, of: &Allowing) -> Option<Sent> {
    let one = |id: &str, new, given: Vec<(&str, Part)>| {
        let given = given.into_iter().map(|(k, v)| (k.to_owned(), v));
        Some(vec![One {
            id: Some(Id::parse(id)?),
            new,
            given: given.collect(),
            ..One::default()
        }])
    };
    let (mut client, mut agent) = (Vec::new(), Vec::new());
    if let Some(name) = &of.name {
        let identifier = ("identifier", text(&of.identifier));
        client = vec![("client_name", text(name)), identifier];
        agent = vec![("agent_name", text(name))];
    }
    let until = Part::Value(Value::Instant(write_instant(of.until, 0)?));
    let new = of.name.is_some();
    let entities = [
        ("client".to_owned(), one(&of.client, new, client)?),
        ("agent".to_owned(), one(&of.agent, new, agent)?),
        (
            "task".to_owned(),
            one(&of.task, false, vec![("lives_until", until)])?,
        ),
    ];
    let act = (ALLOW, entities.into());
    Some(own_act(person, &of.request_key, None, act))
}

/// Whether a client may be allowed until then, chosen a while ago.
fn may_last(until: i64, now: i64) -> bool {
    until > now && until <= now + LIVES[LIVES.len() - 1]
}

/// Of what the page shows, but the ends to choose from, which go on with
/// the clock: the one chosen is kept beside it. `address`: what the token is
/// for.
fn printed(person: &Id, (request, address): (&Request, &str), of: &Wants) -> String {
    let stands = match of.until {
        Until::Stands(until) => until.to_string(),
        Until::Chosen(_) => String::new(),
    };
    let client = &request.client;
    let all = [
        ALLOW,
        person.as_str(),
        &of.organisation,
        &of.person,
        &client.identifier,
        client.name.as_deref().unwrap_or_default(),
        &client.returning(),
        &request.back,
        request.state.as_deref().unwrap_or_default(),
        &request.challenge,
        address,
        if of.changed { "changed" } else { "" },
        &stands,
        &of.denied,
    ];
    let all = all.map(|s| Json::Text(s.to_owned()));
    fingerprint(&Json::List(all.into()))
}
