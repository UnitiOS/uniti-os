//! **A person's own passkeys** (the life of an identity, points 2 and 3;
//! F-55): seen, added to with one they have, and revoked.
//!
//! - **Adding one needs one already registered, shown at that moment**: a
//!   session alone, held by another, would become a login of their own.
//! - **For another device it gives a link**, with that same showing: used
//!   once, within ten minutes, the newest alone. It is kept as its
//!   fingerprint, in memory.
//! - **A passkey being revoked opens nothing**, from before its revoking is
//!   submitted, nor does any session its login has, nor a question already
//!   put to it: so what is not known to be recorded is closed, and carried
//!   out at the next start, under its first key.
//! - Recorded, it is not kept, and those sessions end; refused, all is as it
//!   was.
//! - One that follows an invitation is revoked only once that is recorded.

use kernel::{Id, Value};
use shared::canonical::sha256;
use write_gate::door_1::{One, Part, identifier};
use write_gate::{Answer, Fault};

use identity_logins::{Held, Revoking};

use crate::confirming::{INVITE, REVOKE};
use crate::{Asked, KERNEL, LOGINS, People, Question, Refused, Right, With};
use crate::{fault, own_act, submitted};

/// How long a link for another device is open: to carry it there, no more.
const LINK: i64 = 10 * 60;

/// Whose login another device is added to.
pub(crate) struct Link {
    until: i64,
    login: String,
}

impl Link {
    /// Either way, as a question: a clock set back opens none for longer.
    fn open(&self, now: i64) -> bool {
        self.until > now && self.until <= now + LINK
    }
}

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
        self.ask_to_make(with, login, Right::Own, now)
    }

    /// In place of making it here: the secret of a link for another device.
    /// `question`: the one to make it, given for the passkey just shown.
    pub fn link_to_add(
        &mut self,
        person: &Id,
        question: &str,
        now: i64,
    ) -> Result<String, Refused> {
        let asked = self.take(question, now)?;
        let Asked::Makes {
            by: Right::Own,
            login,
            ..
        } = asked
        else {
            return Err(Refused::NotRecognised);
        };
        if self.own(person)? != login {
            return Err(Refused::NotRecognised);
        }
        let secret = identity_logins::secret().map_err(fault(LOGINS))?;
        self.links.retain(|_, l| l.open(now) && l.login != login);
        let until = now + LINK;
        let kept = sha256(secret.as_bytes());
        self.links.insert(kept, Link { until, login });
        Ok(secret)
    }

    fn linked(&self, kept: &str, now: i64) -> Result<String, Refused> {
        let link = self.links.get(kept);
        let link = link.filter(|l| l.open(now));
        link.map(|l| l.login.clone()).ok_or(Refused::NotRecognised)
    }

    /// The link opened on the other device: asks it to make a passkey.
    pub fn ask_by_link(
        &mut self,
        with: &mut With<'_>,
        secret: &str,
        now: i64,
    ) -> Result<Question, Refused> {
        let kept = sha256(secret.as_bytes());
        let login = self.linked(&kept, now)?;
        self.ask_to_make(with, login, Right::Link(kept), now)
    }

    /// The one made there: recorded, and kept; its session begins, since the
    /// device asked for its person to make it.
    pub fn add_by_link(
        &mut self,
        with: &mut With<'_>,
        (question, answer): (&str, &str),
        now: i64,
    ) -> Result<String, Refused> {
        let asked = self.take(question, now)?;
        let Asked::Makes {
            making,
            by: Right::Link(kept),
            login,
            owner,
        } = asked
        else {
            return Err(Refused::NotRecognised);
        };
        if self.linked(&kept, now)? != login {
            return Err(Refused::NotRecognised);
        }
        // Used, whatever comes of it.
        self.links.remove(&kept);
        self.settle(with, Some(&login))?;
        self.keep_made(with, (&making, answer), (&login, owner), None, now)?;
        self.logins.begin(&login, now).map_err(fault(LOGINS))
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
            by: Right::Own,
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
        // Whoever showed the one lost a moment ago makes no other with it,
        // and allows no agent.
        if !all.is_empty() {
            self.asked.retain(|_, (_, asked)| match asked {
                Asked::Adds { login: of, .. } | Asked::Makes { login: of, .. } => of != login,
                Asked::Allows(_, touch) => touch.login != login,
                Asked::Shows(_) | Asked::Confirms { .. } | Asked::Installs(..) => true,
            });
            self.links.retain(|_, l| l.login != login);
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
