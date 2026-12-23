//! **A person's own passkeys** (the life of an identity, points 2 and 3;
//! F-55): seen, added to with one they have, and revoked.
//!
//! - **Adding one needs one already registered, shown at that moment**: a
//!   session alone, held by another, would become a login of their own.
//! - **A passkey being revoked opens nothing**, from before its revoking is
//!   submitted: so what is not known to be recorded is closed, and carried
//!   out at the next start, under its first key.
//! - Recorded, it is not kept, and **every session of its login ends**.

use kernel::Id;
use write_gate::door_1::{One, identifier};
use write_gate::{Answer, Fault};

use identity_logins::{Held, Revoking};

use crate::confirming::REVOKE;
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
        self.keep_made(with, (&making, answer), (&login, owner), None, now)
    }

    /// The revoking of these, confirmed by `actor`, kept before anything is
    /// submitted: from now on they open nothing.
    pub(crate) fn begin_revoking(
        &mut self,
        (login, held): (&str, Vec<Held>),
        actor: &Id,
        reason: Option<&String>,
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
            });
        }
        self.logins.revoke(&all).map_err(fault(LOGINS))?;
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
    /// or a fault stopped it, it waits, closed.
    pub(crate) fn carry_out_revoking(&mut self, with: &mut With<'_>, of: &Revoking) -> Answer {
        let broken = |what: &str| Answer::Fault(Fault::System(what.to_owned()));
        let Some(actor) = Id::parse(&of.actor) else {
            return broken("a revoking of no person");
        };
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
            _ => Ok(()),
        };
        match kept {
            Ok(()) => answer,
            // Carried out at the next chance; told as not known until then.
            Err(_) => Answer::Fault(Fault::RecordingUnknown),
        }
    }

    pub(crate) fn settle_revoking(
        &mut self,
        with: &mut With<'_>,
        login: Option<&str>,
    ) -> Result<(), Refused> {
        let all = self.logins.revoking().map_err(fault(LOGINS))?;
        let of = |r: &Revoking| login.is_none_or(|l| l == r.login);
        for of in all.into_iter().filter(of) {
            match self.carry_out_revoking(with, &of) {
                Answer::Recorded(_) | Answer::First { .. } | Answer::Rejected(_) => {}
                Answer::Fault(Fault::RecordingUnknown) => {
                    let what = "identity: not known if revoking was recorded";
                    return Err(Refused::Unknown(what));
                }
                _ => return Err(Refused::Fault("identity: revoking was not recorded")),
            }
        }
        Ok(())
    }
}
