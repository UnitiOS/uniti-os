//! **A person's own passkeys** (the life of an identity, points 2 and 3;
//! F-55): seen, added to with one they have, and revoked.
//!
//! - **Adding one needs one already registered, shown at that moment**: a
//!   session alone, held by another, would become a login of their own.
//! - **A passkey being revoked opens nothing**, from before its revoking is
//!   submitted, nor does any session its login has, nor a question already
//!   put to it: so what is not known to be recorded is closed, and carried
//!   out at the next start, under its first key.
//! - Recorded, it is not kept, and those sessions end; refused, all is as it
//!   was.
//! - One that follows an invitation is revoked only once that is recorded.

use kernel::{Id, Value};
use write_gate::door_1::{One, Part, identifier};
use write_gate::{Answer, Fault};

use identity_logins::{Held, Revoking};

use crate::confirming::{INVITE, REVOKE};
use crate::{Asked, KERNEL, LOGINS, People, Question, Refused, With};
use crate::{fault, own_act, submitted};

impl People {
    pub(crate) fn own(&self, person: &Id) -> Result<String, Refused> {
        let login = self.logins.login_of(KERNEL, person.as_str());
        login.map_err(fault(LOGINS))?.ok_or(Refused::NotRecognised)
    }

    /// Those the person logs in with, told to nobody else.
    pub fn passkeys(&self, person: &Id) -> Result<Vec<Held>, Refused> {
        let login = self.own(person)?;
        self.logins.held(&login).map_err(fault(LOGINS))
    }

    /// Asks for one they have, before another is made.
    pub fn ask_to_add(&mut self, person: &Id, now: i64) -> Result<Question, Refused> {
        let login = self.own(person)?;
        let asked = self.site.show();
        let (ask, showing) = asked.map_err(fault("identity: asking for a passkey"))?;
        self.keep(ask, Asked::Adds { showing, login }, now)
    }

    /// One they have, shown: asks a device to make another.
    pub fn may_add(
        &mut self,
        with: &mut With<'_>,
        person: &Id,
        (question, answer): (&str, &str),
        now: i64,
    ) -> Result<Question, Refused> {
        let Asked::Adds { showing, login } = self.take(question, now)? else {
            return Err(Refused::NotRecognised);
        };
        if self.own(person)? != login {
            return Err(Refused::NotRecognised);
        }
        self.prove(with, (showing, answer), Some(&login), now)?;
        self.ask_to_make(with, login, None, now)
    }

    /// The one made: recorded, and kept.
    pub fn add(
        &mut self,
        with: &mut With<'_>,
        person: &Id,
        (question, answer): (&str, &str),
        now: i64,
    ) -> Result<(), Refused> {
        let asked = self.take(question, now)?;
        let Asked::Makes {
            making,
            invitation: None,
            login,
            owner,
        } = asked
        else {
            return Err(Refused::NotRecognised);
        };
        // One revoked since, with every other: whoever showed it adds none.
        let has = self.logins.held(&login).map_err(fault(LOGINS))?;
        if self.own(person)? != login || has.is_empty() {
            return Err(Refused::NotRecognised);
        }
        self.settle(with, Some(&login))?;
        self.keep_made(with, (&making, answer), (&login, owner), None, now)
    }

    /// The revoking of these, confirmed by `actor`, kept before anything is
    /// submitted: from now on they open nothing.
    pub(crate) fn begin_revoking(
        &mut self,
        (login, held): (&str, Vec<Held>),
        (actor, reason): (&Id, Option<&String>),
        invitation: Option<(&Id, &str)>,
    ) -> Result<Vec<Revoking>, Refused> {
        let mut all = Vec::new();
        for one in held {
            let key = identifier().map_err(fault("identity: an identifier"))?;
            all.push(Revoking {
                handle: one.handle,
                login: login.to_owned(),
                entity: one.entity,
                request_key: key.as_str().to_owned(),
                actor: actor.as_str().to_owned(),
                reason: reason.cloned(),
                invitation: invitation.map(|(i, key)| (i.as_str().to_owned(), key.to_owned())),
            });
        }
        self.logins.revoke(&all).map_err(fault(LOGINS))?;
        // Whoever showed the one lost a moment ago makes no other with it.
        if !all.is_empty() {
            self.asked.retain(|_, (_, asked)| match asked {
                Asked::Adds { login: of, .. } | Asked::Makes { login: of, .. } => of != login,
                Asked::Shows(_) | Asked::Confirms { .. } => true,
            });
        }
        Ok(all)
    }

    /// They log in as before: nothing was recorded of their revoking.
    pub(crate) fn stay(&mut self, all: &[Revoking]) -> Result<(), Refused> {
        for of in all {
            self.logins.stays(&of.handle).map_err(fault(LOGINS))?;
        }
        Ok(())
    }

    /// Recorded, and carried out; refused, it stays. Where neither is known,
    /// or a fault stopped it, it waits, closed, and may be recorded later: so
    /// it is never told as not recorded.
    pub(crate) fn carry_out_revoking(
        &mut self,
        with: &mut With<'_>,
        of: &Revoking,
    ) -> Result<Answer, Refused> {
        let person = Refused::Unknown("identity: a revoking of no person");
        let actor = Id::parse(&of.actor).ok_or(person)?;
        let one = One {
            id: Id::parse(&of.entity),
            ..One::default()
        };
        let kind = (REVOKE, [("passkey".to_owned(), vec![one])].into());
        let sent = own_act(actor, &of.request_key, of.reason.clone(), kind);
        let answer = submitted(with, sent);
        let kept = match &answer {
            Answer::Recorded(_) | Answer::First { .. } => self.logins.revoked(&of.handle),
            Answer::Rejected(_) => self.logins.stays(&of.handle),
            other => return Err(waits(other)),
        };
        kept.map_err(|_| Refused::Unknown(LOGINS))?;
        Ok(answer)
    }

    /// The invitation a revoking follows, submitted again under its first
    /// key: recorded once. Its link was told to nobody.
    fn invitation_first(
        &mut self,
        with: &mut With<'_>,
        of: &Revoking,
        (invitation, key): &(String, String),
    ) -> Result<Answer, Refused> {
        let broken = || Refused::Fault("identity: an invitation of no person");
        let person = Part::Value(Value::Reference(self.person(&of.login)?));
        let one = One {
            id: Some(Id::parse(invitation).ok_or_else(broken)?),
            given: [("person".to_owned(), person)].into(),
            ..One::default()
        };
        let actor = Id::parse(&of.actor).ok_or_else(broken)?;
        let kind = (INVITE, [("invitation".to_owned(), vec![one])].into());
        let sent = own_act(actor, key, of.reason.clone(), kind);
        Ok(submitted(with, sent))
    }

    pub(crate) fn settle_revoking(
        &mut self,
        with: &mut With<'_>,
        login: Option<&str>,
    ) -> Result<(), Refused> {
        let all = self.logins.revoking().map_err(fault(LOGINS))?;
        let of = |r: &Revoking| login.is_none_or(|l| l == r.login);
        for of in all.into_iter().filter(of) {
            if let Some(invitation) = &of.invitation {
                match self.invitation_first(with, &of, invitation)? {
                    Answer::Recorded(_) | Answer::First { .. } => {}
                    Answer::Rejected(_) => {
                        self.stay(std::slice::from_ref(&of))?;
                        let never = self.logins.uninvite(&invitation.0);
                        never.map_err(fault(LOGINS))?;
                        continue;
                    }
                    other => return Err(waits(&other)),
                }
            }
            self.carry_out_revoking(with, &of)?;
        }
        Ok(())
    }
}

/// It waits, closed; what stopped it, for the operator.
fn waits(answer: &Answer) -> Refused {
    Refused::Unknown(match answer {
        Answer::Fault(Fault::System(_)) => "identity: revoking waits; the write gate failed",
        Answer::Fault(Fault::WritingClosed) => "identity: revoking waits; writing is closed",
        _ => "identity: revoking waits; not known if recorded",
    })
}
