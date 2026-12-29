//! **How an agent's client comes in** (F-73, F-74): it sends a person to the
//! page "allow this client", of identity (C7, door 9), and exchanges the code
//! it is given for a token (door 7). **Its agent then comes with that token,
//! at `/mcp`** (door 1): who it is, for whom, and under which task are the
//! token's alone, and nothing the agent sends says so (F-72).

use doors_in_shape::{Refusal, agents as shape};
use identity::Refused;
use identity::door_1::{self, Address, Agent};
use identity::door_7::{self, NotGiven, OAuthError};
use identity::door_9::{self, Allowed};
use kernel::Id;

use crate::session::Reply;
use crate::{Answered, Behind, fault, stranger};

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

/// *Until MCP is spoken here*, all that is told: whom the token is of.
pub(crate) fn who(of: &Agent) -> Answered {
    (shape::who(of), None)
}

impl Behind<'_> {
    /// One door for an agent: whose its token is, then what it asks. Why one
    /// is refused is never told: unknown, ended, revoked, and one for
    /// another address are the same.
    pub fn agent<R: Into<Reply>>(
        &mut self,
        token: &str,
        request: u64,
        ask: impl FnOnce(&mut Behind<'_>, &Agent) -> R,
    ) -> Reply {
        let now = self.now();
        match door_1::agent(&self.opened.people, token, Address::Mcp, now) {
            Ok(agent) => ask(self, &agent).into(),
            Err(why) => stranger(why, request).into(),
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
                ..Reply::from(((200, shared::json::Json::Object(Vec::new())), None))
            },
            Err(NotGiven::Told(why)) => no_token(why).into(),
            Err(NotGiven::Fault(what)) => fault(what, request).into(),
        }
    }
}
