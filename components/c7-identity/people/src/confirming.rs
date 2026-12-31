//! **An act confirmed** (doors 11 and 12; D-173, D-178): how the system knows
//! that a person willed exactly this act, and not software that holds their
//! session.
//!
//! 1. A client names the act, and is given **a link**, which holds no secret:
//!    it opens for the person who asked, logged in, and for nobody else.
//! 2. The page shows the act, released by the read gate with that person as
//!    reader; a part closed to them, and there is nothing to confirm.
//! 3. A touch of their passkey answers a question made for this act and **the
//!    fingerprint of what was shown**: what is shown then is read again, and
//!    where it is another, nothing is done.
//! 4. The act is recorded through the write gate (D-344), under a request key
//!    of identity's own, so that no other action's answer is taken for its
//!    own. An invitation's link is kept before, and told once, only when it is
//!    recorded; until then nothing can be registered with it.
//!
//! **Who is invited again loses the passkeys they had**, in the same
//! confirmation, and the page says so: whoever holds the link would otherwise
//! come into a login in use. Nobody invites themselves again: who can confirm
//! has a passkey, and adds another with it.
//!
//! A link waits a day (F-52), in memory alone: after the program starts
//! again, or opens this again after a fault (F-59), it is asked for again.
//!
//! **Twenty wait for a person, and the oldest makes room; those their agents
//! hand on are counted apart**, twenty for all their agents together, so that
//! none pushes out what the person began. A proposal whose link made room
//! waits as before (it is in the kernel): its person has another link by
//! "Approve" on its page, and its agent by sending it again under the same
//! request key.
//!
//! **A proposal is approved here** (F-65, [`approving`](crate::approving)):
//! its page shows what the action would record, and whether it would be
//! refused now — then there is nothing to confirm, since approving it would
//! only end it. What was shown is asked again before the touch and after it.
//!
//! *Not yet:* any act but inviting, revoking a passkey, and approving; a list
//! of approvals in one confirmation.

use std::fmt;

use kernel::{Id, Value};
use read_gate::door_6::{self, CardWords, Named};
use shared::canonical::fingerprint;
use shared::json::Json;
use write_gate::door_1::{APPROVE, Content, One, Part, Sent, identifier};
use write_gate::{Answer, Fault, Rejection, Warning, door_3};

use identity_logins::Held;

use crate::approving;
use crate::{Asked, KERNEL, LOGINS, People, Question, Refused, SOURCE, With, fault, submitted};

pub(crate) const INVITE: &str = "uniti-base/system/invite";
const INVITED: &str = "uniti-base/system/invited";
pub(crate) const REVOKE: &str = "uniti-base/system/revoke_passkey";
const PASSKEY: &str = "uniti-base/system/Passkey";
const HOLDER: &str = "uniti-base/system/holder";
/// Who may see it of a person may be told that they have a passkey.
const CAN_LOG_IN: &str = "uniti-base/system/can_log_in";

/// A reader of a page may take as long as they need (WCAG 2.2.1: no limit
/// under 20 hours); what is short is the question to the device.
const AWAITS: i64 = 24 * 60 * 60;
/// Of one person, and as many from their agents: the oldest makes room.
const EACH: usize = 20;
/// The longest reason: more than a page can show to be read.
const REASON: usize = 4000;

const LANGUAGE: &str = "en";

/// Whether an act of this kind can be confirmed here.
pub fn confirms(kind: &str) -> bool {
    [INVITE, REVOKE, APPROVE].contains(&kind)
}

/// The parts of what is confirmed here that its page states itself, each with
/// its kind of action: nobody is asked for them.
pub const STATED: [(&str, &str); 1] = [(APPROVE, approving::CONFIRMATION)];

/// An act that awaits its person's confirmation.
pub(crate) struct Awaiting {
    until: i64,
    /// Its place in the order they were asked for: many are in one second.
    turn: u64,
    sent: Sent,
    act: Act,
    /// An agent hands it on: its person did not begin it.
    pub(crate) handed: bool,
}

#[derive(Clone)]
enum Act {
    /// The invitation it makes, and whom it is for.
    Invite { invitation: Id, invited: Id },
    /// Which passkey.
    Revoke(Id),
    /// Which proposal.
    Approve(Id),
}

impl Awaiting {
    /// Asked while the clock ran ahead, it is not open for longer.
    fn open(&self, now: i64) -> bool {
        self.until > now && self.until <= now + AWAITS
    }
}

/// What the page shows, in the words of the reader.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub organisation: String,
    pub person: String,
    pub act: Words,
    pub definition: Words,
    pub parts: Vec<Stands>,
    pub reason: Option<String>,
    /// How many passkeys end with it: one, or all of who is invited again.
    pub revokes: usize,
    /// The one revoked was made then, and is the last its holder has.
    pub made: Option<i64>,
    pub last: bool,
    /// It is of the person who confirms: their own passkey; or an invitation
    /// of themselves, which cannot be confirmed.
    pub own: bool,
    /// Of a proposal: what is proposed, by whom, as the page is given it. The
    /// act above is then the one proposed.
    pub proposal: Option<Json>,
    /// Why it would be refused if it were approved now; not yet filtered for
    /// who reads it.
    pub refused: Option<Rejection>,
    /// What would be told beside its recording; not yet filtered either.
    pub warnings: Vec<Warning>,
    /// Of all of it, and of the act itself; but for why it would be refused,
    /// with which it cannot be confirmed.
    pub fingerprint: String,
}

/// Words of a card; their language, where it is not the page's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    pub text: String,
    pub language: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stands {
    pub label: Words,
    /// What kind of thing it is, and its name.
    pub concept: Words,
    pub name: String,
    /// Which one: two may have one name.
    pub id: Id,
}

/// What came of a confirmation.
#[derive(Clone, PartialEq)]
pub struct Done {
    /// The write gate's, not yet filtered for who reads it.
    pub answer: Answer,
    /// The secret of the invitation made, told this once.
    pub invitation: Option<String>,
    /// An invitation is recorded, and opens nothing: the passkeys of who is
    /// invited could not be revoked.
    pub partly: bool,
}

/// Never the secret: whoever holds it registers a passkey.
impl fmt::Debug for Done {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let invitation = self.invitation.is_some();
        let mut of = f.debug_struct("Done");
        of.field("answer", &self.answer)
            .field("invitation", &invitation);
        of.field("partly", &self.partly).finish()
    }
}

/// The one entity of an act that says nothing its page would not show.
fn only<'s>(sent: &'s Sent, name: &str) -> Option<(&'s str, &'s One)> {
    let Content::Call(call) = &sent.content else {
        return None;
    };
    let [one] = &call.entities.get(name)?[..] else {
        return None;
    };
    let more = one.new
        || one.concept.is_some()
        || one.within.is_some()
        || call.entities.len() != 1
        || call.valid.is_some()
        || sent.approver.is_some();
    (!more).then_some((call.kind.as_str(), one))
}

/// Only what the page shows may be in the act: an invitation, new, of one
/// person, from now; or one passkey. Whatever more it says is refused, not
/// passed over.
fn understood(sent: &mut Sent, new: Id) -> Option<Act> {
    if matches!(&sent.content, Content::Call(call) if call.kind == APPROVE) {
        return approving::understood(sent).map(Act::Approve);
    }
    if let Some((INVITE, one)) = only(sent, "invitation") {
        let plain = one.id.is_none() && one.given.len() == 1;
        return match one.given.get("person") {
            Some(Part::Value(Value::Reference(person))) if plain => Some(Act::Invite {
                invitation: new,
                invited: person.clone(),
            }),
            _ => None,
        };
    }
    let (REVOKE, one) = only(sent, "passkey")? else {
        return None;
    };
    let id = one.id.clone().filter(|_| one.given.is_empty());
    id.map(Act::Revoke)
}

pub(crate) fn words(card: &CardWords) -> (Words, Words) {
    let pick = |by: &std::collections::BTreeMap<String, String>| {
        let of = |(language, text): (&String, &String)| Words {
            text: text.clone(),
            language: Some(language.clone()).filter(|l| l != LANGUAGE),
        };
        let found = by.get_key_value(LANGUAGE).or_else(|| by.iter().next());
        found.map_or_else(
            || Words {
                text: String::new(),
                language: None,
            },
            of,
        )
    };
    (pick(&card.label), pick(&card.definition))
}

/// One with no name is told by its identifier, never by nothing.
pub(crate) fn name(of: &Named) -> String {
    let title = of.title.as_deref().filter(|t| !t.trim().is_empty());
    title.map_or_else(|| of.id.as_str().to_owned(), str::to_owned)
}

impl People {
    /// The link to confirm an act (door 11): what stands after
    /// `/confirm#act=`. `sent`: as the client gave it, its actor the person
    /// who asked.
    pub fn link(&mut self, sent: Sent, now: i64) -> Result<String, Refused> {
        self.await_yes(sent, false, now)
    }

    /// The same, of a proposal, for the agent that made it: its person is the
    /// actor. One that waits for it already is given again, for a day more.
    pub fn handed(&mut self, sent: Sent, now: i64) -> Result<String, Refused> {
        self.await_yes(sent, true, now)
    }

    fn await_yes(&mut self, mut sent: Sent, handed: bool, now: i64) -> Result<String, Refused> {
        let own = || identifier().map_err(fault("identity: an identifier"));
        let is = understood(&mut sent, own()?).ok_or(Refused::NotReadable)?;
        if sent.reason.as_ref().is_some_and(|r| r.len() > REASON) {
            return Err(Refused::TooLong(REASON));
        }
        // The client's key could be one of another action already recorded,
        // whose answer would then stand for this act's.
        sent.request_key = Some(own()?.as_str().to_owned());
        SOURCE.clone_into(&mut sent.source);
        if let (Content::Call(call), Act::Invite { invitation, .. }) = (&mut sent.content, &is) {
            for one in call.entities.values_mut().flatten() {
                one.id = Some(invitation.clone());
            }
        }
        self.awaiting.retain(|_, a| a.open(now));
        let last = self.awaiting.values().map(|a| a.turn).max();
        let turn = last.map_or(0, |last| last + 1);
        if let (true, Act::Approve(proposal)) = (handed, &is) {
            let mut all = self.awaiting.iter_mut();
            let same = all.find(|(_, a)| {
                let of = matches!(&a.act, Act::Approve(of) if of == proposal);
                a.handed && a.sent.actor == sent.actor && of
            });
            if let Some((act, a)) = same {
                (a.until, a.turn) = (now + AWAITS, turn);
                return Ok(act.clone());
            }
        }
        let theirs = self.awaiting.iter();
        let theirs = theirs.filter(|(_, a)| a.sent.actor == sent.actor && a.handed == handed);
        if theirs.clone().count() >= EACH {
            let oldest = theirs.min_by_key(|(_, a)| a.turn).map(|(k, _)| k.clone());
            self.awaiting.retain(|k, _| Some(k) != oldest.as_ref());
        }
        let act = identity_logins::opaque().map_err(fault(LOGINS))?;
        let awaiting = Awaiting {
            until: now + AWAITS,
            turn,
            sent,
            act: is,
            handed,
        };
        self.awaiting.insert(act.clone(), awaiting);
        Ok(act)
    }

    /// Of another person, too old, or made up: there is none.
    fn awaits(&self, person: &Id, act: &str, now: i64) -> Result<&Awaiting, Refused> {
        let found = self.awaiting.get(act);
        let found = found.filter(|a| a.sent.actor == *person && a.open(now));
        found.ok_or(Refused::NotThere)
    }

    /// The login an act is about, where it has one.
    fn about(&self, act: &Act) -> Result<Option<String>, Refused> {
        let login = match act {
            Act::Invite { invited, .. } => self.logins.login_of(KERNEL, invited.as_str()),
            Act::Revoke(passkey) => self.logins.holder(passkey.as_str()),
            Act::Approve(_) => Ok(None),
        };
        login.map_err(fault(LOGINS))
    }

    /// What the page shows of an act (door 12), read at this moment. What
    /// waits of the one it is about is carried out first, where it can be: so
    /// a revoking stopped by a fault is finished by looking at it again.
    pub fn shown(
        &mut self,
        with: &mut With<'_>,
        (person, act): (&Id, &str),
        now: i64,
    ) -> Result<Shown, Refused> {
        let about = self.awaits(person, act, now)?.act.clone();
        if let Some(login) = self.about(&about)? {
            let _ = self.settle(with, Some(&login));
        }
        if let Act::Approve(proposal) = &about {
            return self.proposed(with, (person, act), proposal, now);
        }
        let of = self.awaits(person, act, now)?;
        let reading = door_6::Asked {
            reader: person,
            on_behalf: door_6::OnBehalf::Themselves,
            now: Some(now),
            t: None,
            r: None,
        };
        let at = (&*with.kernel, with.graph);
        let from = (with.sets, with.clock);
        let mut read = |kind: &str, parts: &[(&str, &Id)], also: &[(&Id, &str)]| {
            let read = door_6::confirmation(at, from, with.releases, &reading, kind, parts, also);
            let read = read.map_err(fault("identity: what is confirmed"))?;
            // One confirms only what is wholly open to them (D-178): so also
            // that the one it is about has passkeys, which end with it.
            let read = read.filter(|r| r.also.iter().all(|open| *open));
            read.ok_or(Refused::Closed)
        };
        let held = |login: &str| self.logins.held(login).map_err(fault(LOGINS));
        let (read, about, ends) = match &of.act {
            Act::Invite { invited, .. } => {
                let parts = [(INVITED, invited)];
                let read = read(INVITE, &parts, &[(invited, CAN_LOG_IN)])?;
                let login = self.logins.login_of(KERNEL, invited.as_str());
                let login = login.map_err(fault(LOGINS))?;
                let ends = login.map_or(Ok(Vec::new()), |l| held(&l))?;
                (read, invited.clone(), ends)
            }
            Act::Revoke(passkey) => {
                // First whether it is open to them: one revoked, or never
                // there, is told only to who may see it.
                let first = read(REVOKE, &[(PASSKEY, passkey)], &[(passkey, HOLDER)])?;
                drop(first);
                let login = self.logins.holder(passkey.as_str());
                let login = login.map_err(fault(LOGINS))?.ok_or(Refused::NotThere)?;
                let holder = self.person(&login)?;
                let parts = [(HOLDER, &holder)];
                let read = read(REVOKE, &parts, &[(&holder, CAN_LOG_IN)])?;
                (read, holder, held(&login)?)
            }
            Act::Approve(_) => return Err(Refused::NotThere),
        };
        let (mut made, mut last, mut revokes) = (None, false, ends.len());
        if let Act::Revoke(passkey) = &of.act {
            let one = ends.iter().find(|h| h.entity == passkey.as_str());
            // Confirmed before, and not known to be recorded.
            let waits = Refused::Unknown("identity: a revoking waits");
            made = Some(one.ok_or(waits)?.made);
            (last, revokes) = (ends.len() == 1, 1);
        }
        let part = |(label, of): &(CardWords, Named)| Stands {
            label: words(label).0,
            concept: words(&of.concept).0,
            name: name(of),
            id: of.id.clone(),
        };
        let (label, definition) = words(&read.act);
        let mut shown = Shown {
            organisation: name(&read.organisation),
            person: name(&read.person),
            act: label,
            definition,
            parts: read.parts.iter().map(part).collect(),
            reason: of.sent.reason.clone(),
            revokes,
            made,
            last,
            own: about == *person,
            proposal: None,
            refused: None,
            warnings: Vec::new(),
            fingerprint: String::new(),
        };
        shown.fingerprint = printed(act, of, &shown, &ends);
        Ok(shown)
    }

    /// What the page shows of a proposal. One that is another's to approve,
    /// approved already, or none, is not there: which, is never said.
    fn proposed(
        &self,
        with: &mut With<'_>,
        (person, act): (&Id, &str),
        proposal: &Id,
        now: i64,
    ) -> Result<Shown, Refused> {
        let of = self.awaits(person, act, now)?;
        let (kernel, graph) = (&*with.kernel, with.graph);
        let waits = door_3::proposal(kernel, graph, with.sets, with.clock, (proposal, person));
        let waits = waits.map_err(fault("identity: a proposal, checked"))?;
        let waits = waits.ok_or(Refused::NotThere)?;
        let reading = door_6::Asked {
            reader: person,
            on_behalf: door_6::OnBehalf::Themselves,
            now: Some(now),
            t: None,
            r: None,
        };
        let from = (with.sets, with.clock);
        let which = (&waits.action, proposal);
        let read = door_6::proposal((kernel, graph), from, with.releases, &reading, which);
        let read = read.map_err(fault("identity: what is proposed"))?;
        let read = read.ok_or(Refused::Closed)?;
        let (label, definition) = words(&read.act);
        let mut shown = Shown {
            organisation: name(&read.organisation),
            person: name(&read.person),
            act: label,
            definition,
            parts: Vec::new(),
            reason: of.sent.reason.clone(),
            revokes: 0,
            made: None,
            last: false,
            own: false,
            proposal: Some(approving::written(&read)),
            refused: waits.refused,
            warnings: waits.warnings,
            fingerprint: String::new(),
        };
        shown.fingerprint = printed(act, of, &shown, &[]);
        Ok(shown)
    }

    /// Asks for the touch that confirms, of what was shown.
    pub fn ask_to_confirm(
        &mut self,
        with: &mut With<'_>,
        person: &Id,
        (act, shown): (&str, &str),
        now: i64,
    ) -> Result<Question, Refused> {
        let is = self.shown(with, (person, act), now)?;
        if is.fingerprint != shown || !is.open() {
            return Err(Refused::Changed);
        }
        let asked = self.site.show();
        let (ask, showing) = asked.map_err(fault("identity: asking for a passkey"))?;
        let asked = Asked::Confirms {
            showing,
            act: act.to_owned(),
            shown: shown.to_owned(),
        };
        self.keep(ask, asked, now)
    }

    /// Whether the act this question confirms revokes a passkey of the person
    /// it was put to; no, where it cannot be known.
    pub fn revokes_own(&self, person: &Id, question: &str, now: i64) -> bool {
        let Some((_, Asked::Confirms { act, .. })) = self.asked.get(question) else {
            return false;
        };
        let Ok(Act::Revoke(passkey)) = self.awaits(person, act, now).map(|a| &a.act) else {
            return false;
        };
        let holder = self.logins.holder(passkey.as_str());
        let own = self.logins.login_of(KERNEL, person.as_str());
        matches!((holder, own), (Ok(Some(holder)), Ok(Some(own))) if holder == own)
    }

    /// The person's own passkey answered: the act is recorded, and carried
    /// out. Used once, but where a fault stopped it: then it may be
    /// confirmed again while it waits here, and is recorded once.
    pub fn confirm(
        &mut self,
        with: &mut With<'_>,
        person: &Id,
        (question, answer): (&str, &str),
        now: i64,
    ) -> Result<Done, Refused> {
        let asked = self.take(question, now)?;
        let Asked::Confirms {
            showing,
            act,
            shown,
        } = asked
        else {
            return Err(Refused::NotRecognised);
        };
        self.awaits(person, &act, now)?;
        let login = self.logins.login_of(KERNEL, person.as_str());
        let login = login.map_err(fault(LOGINS))?;
        let login = login.ok_or(Refused::NotRecognised)?;
        self.prove(with, (showing, answer), Some(&login), now)?;
        // What waits of the one it is about is known first.
        let about = self.awaits(person, &act, now)?.act.clone();
        if let Some(about) = self.about(&about)? {
            self.settle(with, Some(&about))?;
        }
        let is = self.shown(with, (person, &act), now)?;
        if is.fingerprint != shown || !is.open() {
            return Err(Refused::Changed);
        }
        let of = self.awaits(person, &act, now)?;
        let (mut sent, what) = (of.sent.clone(), of.act.clone());
        let done = match what {
            Act::Invite {
                invitation,
                invited,
            } => self.invite(with, sent, (&invitation, &invited), now)?,
            Act::Revoke(passkey) => self.revoke(with, &sent, &passkey)?,
            Act::Approve(_) => {
                approving::confirmed(&mut sent, &shown);
                Done {
                    answer: submitted(with, sent),
                    invitation: None,
                    partly: false,
                }
            }
        };
        if matches!(
            done.answer,
            Answer::Recorded(_) | Answer::First { .. } | Answer::Rejected(_)
        ) {
            self.awaiting.remove(&act);
        }
        Ok(done)
    }

    fn revoke(&mut self, with: &mut With<'_>, of: &Sent, passkey: &Id) -> Result<Done, Refused> {
        let login = self.logins.holder(passkey.as_str());
        let login = login.map_err(fault(LOGINS))?.ok_or(Refused::NotThere)?;
        let mut held = self.logins.held(&login).map_err(fault(LOGINS))?;
        held.retain(|h| h.entity == passkey.as_str());
        let all = self.begin_revoking((&login, held), (&of.actor, of.reason.as_ref()), None)?;
        let one = all.first().ok_or(Refused::NotThere)?;
        Ok(Done {
            answer: self.carry_out_revoking(with, one)?,
            invitation: None,
            partly: false,
        })
    }

    /// The passkeys the one invited had open nothing from before it is
    /// recorded, and are revoked right after it: in this order the rules on
    /// inviting refuse it before anything is recorded.
    pub(crate) fn invite(
        &mut self,
        with: &mut With<'_>,
        sent: Sent,
        (invitation, invited): (&Id, &Id),
        now: i64,
    ) -> Result<Done, Refused> {
        // Before it is recorded, so that a fault here records nothing.
        let login = self.logins.login(KERNEL, invited.as_str());
        let login = login.map_err(fault(LOGINS))?;
        let secret = self.logins.invite(&login, invitation.as_str(), now);
        let secret = secret.map_err(fault(LOGINS))?;
        let held = self.logins.held(&login).map_err(fault(LOGINS))?;
        let by = (&sent.actor, sent.reason.as_ref());
        let key = sent.request_key.as_deref().unwrap_or_default();
        let ends = self.begin_revoking((&login, held), by, Some((invitation, key)))?;
        let answer = submitted(with, sent);
        let done = |answer, invitation, partly| Done {
            answer,
            invitation,
            partly,
        };
        match &answer {
            Answer::Recorded(_) | Answer::First { .. } => {}
            Answer::Rejected(_) => {
                self.stay(&ends)?;
                // Left behind, it would open nothing: the act is told anyway.
                let _ = self.logins.uninvite(invitation.as_str());
                return Ok(done(answer, None, false));
            }
            // Whether it is recorded is not known: they stay closed.
            Answer::Fault(Fault::RecordingUnknown) | Answer::KeyReused => {
                return Ok(done(answer, None, false));
            }
            // Not recorded: it never was, and an earlier link opens again.
            _ => {
                self.stay(&ends)?;
                let never = self.logins.uninvite(invitation.as_str());
                never.map_err(fault(LOGINS))?;
                return Ok(done(answer, None, false));
            }
        }
        for (n, of) in ends.iter().enumerate() {
            let revoked = self.carry_out_revoking(with, of)?;
            if matches!(revoked, Answer::Rejected(_)) {
                self.stay(&ends[n..])?;
                let _ = self.logins.uninvite(invitation.as_str());
                return Ok(done(revoked, None, true));
            }
        }
        Ok(done(answer, Some(secret), false))
    }
}

impl Shown {
    /// Whether it can be confirmed: nobody invites themselves again, and
    /// nothing is approved that would be refused.
    fn open(&self) -> bool {
        self.refused.is_none() && (!self.own || self.made.is_some())
    }
}

fn printed(act: &str, of: &Awaiting, shown: &Shown, ends: &[Held]) -> String {
    let text = |s: &str| Json::Text(s.to_owned());
    let (kind, what) = match &of.act {
        Act::Invite { invitation, .. } => (INVITE, invitation),
        Act::Revoke(passkey) => (REVOKE, passkey),
        Act::Approve(proposal) => (APPROVE, proposal),
    };
    let mut all = vec![
        act,
        kind,
        what.as_str(),
        of.sent.actor.as_str(),
        &shown.organisation,
        &shown.person,
        &shown.act.text,
        &shown.definition.text,
        shown.reason.as_deref().unwrap_or_default(),
    ];
    for p in &shown.parts {
        all.extend([&p.label.text, &p.concept.text, &p.name, p.id.as_str()]);
    }
    all.extend(ends.iter().map(|h| h.handle.as_str()));
    let mut all: Vec<Json> = all.into_iter().map(text).collect();
    all.extend(shown.proposal.clone());
    for w in &shown.warnings {
        let (of, entity) = match w {
            Warning::CorrectionRetracted { entity, property }
            | Warning::OldGap {
                entity, property, ..
            } => (property, entity),
            Warning::OldViolation {
                constraint, entity, ..
            } => (constraint, entity),
        };
        all.extend([w.word(), of, entity.as_str()].map(text));
    }
    fingerprint(&Json::List(all))
}
