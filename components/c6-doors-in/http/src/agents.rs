//! **How an agent's client comes in** (F-73, F-74): it sends a person to the
//! page "allow this client", of identity (C7, door 9), and exchanges the code
//! it is given for a token (door 7). **Its agent then comes with that token,
//! at `/mcp`** (door 1): who it is, for whom, and under which task are the
//! token's alone, and nothing the agent sends says so (F-72).

use std::time::Instant;

use doors_in_shape::mcp::{self, Heard, Told, What};
use doors_in_shape::tools::{FIND, SEARCH};
use doors_in_shape::{Refusal, agents as shape, reading};
use identity::Refused;
use identity::door_1::{self, Address, Agent};
use identity::door_7::{self, NotGiven, OAuthError};
use identity::door_9::{self, Allowed};
use kernel::Id;
use read_gate::door_1::OnBehalf;
use shared::json::Json;

use crate::acting::MayAct;
use crate::readings::{Door, Offered, Reader};
use crate::session::Reply;
use crate::{Answered, BEAT, BEAT_OF_SEARCH, Behind, beat, fault, stranger};

/// What an agent is told.
pub(crate) struct Spoken {
    pub told: Told,
    /// What the log says of it.
    pub failed: Option<&'static str>,
    /// When it leaves: on a beat, as a page (F-60).
    pub held: Option<Instant>,
    /// The write gate rejected what it proposed, which is counted (C6, limits
    /// of mechanism).
    pub rejected: bool,
}

impl From<Told> for Spoken {
    fn from(told: Told) -> Spoken {
        Spoken {
            told,
            failed: None,
            held: None,
            rejected: false,
        }
    }
}

/// What only an agent whose task no longer stands is told: 401.
const ENDED: u16 = 401;

/// What the page asks.
#[derive(Clone, Copy)]
pub(crate) enum Allow {
    Show,
    Ask,
    Answer,
}

/// What a client is told in OAuth's own words.
pub(crate) fn no_token(why: OAuthError) -> Answered {
    (shape::no_token(why), None)
}

impl Behind<'_> {
    /// One door for an agent: whose its token is, then what it asks. Why one
    /// is refused is never told: unknown, ended, revoked, and one for
    /// another address are the same.
    pub fn agent<R>(
        &mut self,
        token: &str,
        ask: impl FnOnce(&mut Behind<'_>, &Agent) -> R,
    ) -> Result<R, Refused> {
        let now = self.now();
        let agent = door_1::agent(&self.opened.people, token, Address::Mcp, now)?;
        if !self.is_member(&agent.person)? {
            return Err(Refused::NotRecognised);
        }
        Ok(ask(self, &agent))
    }

    /// Whom the agent of this token acts for, if anybody: for the limits.
    pub fn acts_for(&mut self, token: &str) -> Result<Option<String>, Refused> {
        match self.agent(token, |_, agent| agent.person.as_str().to_owned()) {
            Ok(person) => Ok(Some(person)),
            Err(Refused::NotRecognised) => Ok(None),
            Err(why) => Err(why),
        }
    }

    /// What an agent asks in MCP's words.
    ///
    /// # Errors
    /// Its task has ended, though its token was taken.
    ///
    /// **Whatever acts is a proposal** (F-62), judged by the write gate and
    /// counted as writing: `may` asks its limits, right before it is
    /// submitted.
    pub fn mcp(
        &mut self,
        agent: &Agent,
        (heard, body): (&Heard, &[u8]),
        build: &str,
        (may, request): (MayAct<'_>, u64),
    ) -> Result<Spoken, Refused> {
        let asked = match mcp::read(heard, body) {
            Ok(Some(asked)) => asked,
            Ok(None) => return Ok(mcp::nothing().into()),
            Err(told) => return Ok(told.into()),
        };
        // Once it is read, as a page.
        let began = Instant::now();
        let (name, given) = match &asked.what {
            What::Speaks => return Ok(asked.speaks(build).into()),
            What::Ping => return Ok(asked.pong(build).into()),
            What::List => (None, Ok(&Json::Object(Vec::new()))),
            What::Call { name, arguments } => (Some(name.as_str()), arguments.as_ref()),
        };
        // The task is the login's, and never what is sent (F-72).
        let by = Reader {
            is: &agent.agent,
            on_behalf: OnBehalf::Task(&agent.task),
            now: self.now(),
            task: Some((&agent.task, agent.until, &agent.person)),
        };
        let mut rejected = false;
        let offered = self.offered(&by, request);
        let in_part = offered.as_ref().ok().and_then(|o| o.failed);
        let (told, failed) = match (offered, name) {
            (Ok(offered), None) => (asked.listed(&offered.tools().listed(), build), None),
            // Its task has ended, as is recorded: told as the door tells it,
            // by the list and by a call alike (F-94, 5).
            (Err(((ENDED, _), _)), _) => return Err(Refused::NotRecognised),
            (Err(((status, why), failed)), None) => (asked.refused(status, &why), failed),
            (offered, Some(name)) => {
                let answered = match offered {
                    Ok(offered) => {
                        let door = offered.called(name);
                        door.map(|door| match door {
                            Door::Act(_) | Door::Propose => {
                                let of = (&offered, &door, given);
                                let told = self.acts((agent, &by), of, may, request);
                                rejected = doors_in_shape::rejected(&told.0.1);
                                told
                            }
                            door => self.reading(&by, (&offered, &door), given, request),
                        })
                    }
                    Err(why) => Some(why),
                };
                match answered {
                    Some(((ENDED, _), _)) => return Err(Refused::NotRecognised),
                    Some(((200, told), failed)) if name == FIND => {
                        (asked.found(&told, build), failed)
                    }
                    Some(((status, told), failed)) => (asked.told((status, &told), build), failed),
                    None => (asked.no_tool(), None),
                }
            }
        };
        let of = match name {
            Some(SEARCH) => BEAT_OF_SEARCH,
            _ => BEAT,
        };
        Ok(Spoken {
            told,
            failed: failed.or(in_part),
            held: Some(began + beat(of, began.elapsed())),
            rejected,
        })
    }

    /// A kind of action, by its own name or by the joint way.
    fn acts(
        &mut self,
        who: (&Agent, &Reader<'_>),
        (offered, door, given): (&Offered, &Door, Result<&Json, &Refusal>),
        may: MayAct<'_>,
        request: u64,
    ) -> Answered {
        let kind = match door {
            Door::Act(kind) => return self.propose(who, (kind, given), may, request),
            _ => given.map_err(Clone::clone).and_then(reading::proposes),
        };
        match kind {
            Ok((kind, with)) if offered.tools().may_call(&kind) => {
                self.propose(who, (&kind, Ok(&with)), may, request)
            }
            Ok(_) => (reading::not_there(), None),
            Err(r) => (doors_in_shape::refused(&r, request), None),
        }
    }

    /// The page "allow this client", for the person logged in.
    pub fn allow(&mut self, who: &Id, door: Allow, body: &[u8], request: u64) -> Answered {
        let now = self.now();
        let (i, mut with) = self.identity();
        let read = |r: Refusal| (doors_in_shape::refused(&r, request), None);
        let told = match door {
            Allow::Show => match shape::asks(body) {
                Ok(asks) => {
                    let comes = door_9::shown(i, &mut with, (who, &asks), now);
                    comes.map(|comes| shape::comes(&comes))
                }
                Err(r) => return read(r),
            },
            Allow::Ask => match shape::allows(body) {
                Ok(of) => {
                    let shown = (of.shown.as_str(), of.until);
                    let asked = door_9::ask(i, &mut with, (who, &of.asks), shown, now);
                    asked.map(|q| doors_in_shape::asked(&q.question, &q.ask))
                }
                Err(r) => return read(r),
            },
            Allow::Answer => match doors_in_shape::answered(body) {
                Ok(a) => {
                    let of = (a.question.as_str(), a.answer.as_str());
                    match door_9::allow(i, &mut with, who, of, now) {
                        Ok(Allowed::To(to)) => Ok(shape::allowed(&to)),
                        Ok(Allowed::Refused(answer)) => {
                            return self.told(who, &answer, request);
                        }
                        Err(why) => Err(why),
                    }
                }
                Err(r) => return read(r),
            },
        };
        match told {
            Ok(told) => (told, None),
            Err(why) => {
                // As at logging in (D-220).
                let tried = match (door, &why) {
                    (Allow::Answer, Refused::NotRecognised) => {
                        Some("allowing: a passkey not proved")
                    }
                    (Allow::Answer, Refused::Slowed(_)) => Some("allowing: a passkey slowed"),
                    _ => None,
                };
                let (answer, failed) = stranger(why, request);
                (answer, failed.or(tried))
            }
        }
    }

    /// A code for its token: asked by a client, which nobody is behind.
    pub fn token(&mut self, body: &[u8], request: u64) -> Reply {
        let now = self.now();
        let Ok(form) = std::str::from_utf8(body) else {
            return no_token(OAuthError::InvalidRequest).into();
        };
        match door_7::exchange(&mut self.opened.people, form, now) {
            Ok(token) => Reply {
                written: Some(shape::token(&token)),
                ..Reply::from(((200, Json::Object(Vec::new())), None))
            },
            Err(NotGiven::Told(why)) => no_token(why).into(),
            Err(NotGiven::Fault(what)) => fault(what, request).into(),
        }
    }
}
