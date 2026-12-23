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
//! **Nobody is invited who has a passkey**: whoever held the link would come
//! into a login in use. *Not yet:* revoking the lost ones, which allows it.
//!
//! A link waits a day (F-52), in memory alone: after the program starts
//! again it is asked for again. *Not yet:* any act but inviting; proposals.

use kernel::{Id, Value};
use read_gate::door_6::{self, CardWords, Named};
use shared::canonical::fingerprint;
use shared::json::Json;
use write_gate::door_1::{After, By, Content, One, Part, Sent, identifier, submit};
use write_gate::{Answer, Fault};

use crate::{Asked, KERNEL, LOGINS, People, Question, Refused, SOURCE, With, fault};

const INVITE: &str = "uniti-base/system/invite";
const INVITED: &str = "uniti-base/system/invited";
/// Who may see it of a person may be told that they have a passkey.
const CAN_LOG_IN: &str = "uniti-base/system/can_log_in";

/// A reader of a page may take as long as they need (WCAG 2.2.1: no limit
/// under 20 hours); what is short is the question to the device.
const AWAITS: i64 = 24 * 60 * 60;
/// Of one person: the oldest makes room.
const EACH: usize = 20;
/// The longest reason: more than a page can show to be read.
const REASON: usize = 4000;

const LANGUAGE: &str = "en";

/// Whether an act of this kind can be confirmed here.
pub fn confirms(kind: &str) -> bool {
    kind == INVITE
}

/// An act that awaits its person's confirmation.
pub(crate) struct Awaiting {
    until: i64,
    sent: Sent,
    /// The invitation it makes, and whom it is for.
    invitation: Id,
    invited: Id,
}

impl Awaiting {
    /// Asked while the clock ran ahead, it is not open for longer.
    fn open(&self, now: i64) -> bool {
        self.until > now && self.until <= now + AWAITS
    }
}

/// What the page shows, in the words of the reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub organisation: String,
    pub person: String,
    pub act: Words,
    pub definition: Words,
    pub parts: Vec<Stands>,
    pub reason: Option<String>,
    /// The one invited has a passkey: it cannot be confirmed. Told only to
    /// who may see that they can log in; another is judged by the write gate,
    /// and no link of theirs opens that login.
    pub in_use: bool,
    /// Of all of it, and of the act itself.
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
#[derive(Clone, Debug, PartialEq)]
pub struct Done {
    /// The write gate's, not yet filtered for who reads it.
    pub answer: Answer,
    /// The secret of the invitation made, told this once.
    pub invitation: Option<String>,
}

/// Only what the page shows may be in the act: an invitation, new, of one
/// person, from now. Whatever more it says is refused, not passed over.
fn invites(sent: &Sent) -> Option<Id> {
    let Content::Call(call) = &sent.content else {
        return None;
    };
    let [one] = &call.entities.get("invitation")?[..] else {
        return None;
    };
    let plain = One {
        given: one.given.clone(),
        ..One::default()
    };
    let more = one.id.is_some()
        || one.new != plain.new
        || one.concept.is_some()
        || one.within.is_some()
        || one.given.len() != 1
        || call.entities.len() != 1
        || call.valid.is_some()
        || sent.approver.is_some();
    match one.given.get("person") {
        Some(Part::Value(Value::Reference(person))) if !more => Some(person.clone()),
        _ => None,
    }
}

fn words(card: &CardWords) -> (Words, Words) {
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
fn name(of: &Named) -> String {
    let title = of.title.as_deref().filter(|t| !t.trim().is_empty());
    title.map_or_else(|| of.id.as_str().to_owned(), str::to_owned)
}

impl People {
    /// The link to confirm an act (door 11): what stands after
    /// `/confirm#act=`. `sent`: as the client gave it, its actor the person
    /// who asked.
    pub fn link(&mut self, mut sent: Sent, now: i64) -> Result<String, Refused> {
        let invited = invites(&sent).ok_or(Refused::NotReadable)?;
        if sent.reason.as_ref().is_some_and(|r| r.len() > REASON) {
            return Err(Refused::TooLong(REASON));
        }
        let own = || identifier().map_err(fault("identity: an identifier"));
        let invitation = own()?;
        // The client's key could be one of another action already recorded,
        // whose answer would then stand for this act's.
        sent.request_key = Some(own()?.as_str().to_owned());
        SOURCE.clone_into(&mut sent.source);
        if let Content::Call(call) = &mut sent.content {
            for one in call.entities.values_mut().flatten() {
                one.id = Some(invitation.clone());
            }
        }
        self.awaiting.retain(|_, a| a.open(now));
        let theirs = self.awaiting.iter();
        let theirs = theirs.filter(|(_, a)| a.sent.actor == sent.actor);
        if theirs.clone().count() >= EACH {
            let oldest = theirs.min_by_key(|(_, a)| a.until).map(|(k, _)| k.clone());
            self.awaiting.retain(|k, _| Some(k) != oldest.as_ref());
        }
        let act = identity_logins::opaque().map_err(fault(LOGINS))?;
        let awaiting = Awaiting {
            until: now + AWAITS,
            sent,
            invitation,
            invited,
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

    /// What the page shows of an act (door 12), read at this moment.
    pub fn shown(
        &self,
        with: &mut With<'_>,
        (person, act): (&Id, &str),
        now: i64,
    ) -> Result<Shown, Refused> {
        let of = self.awaits(person, act, now)?;
        let reading = door_6::Asked {
            reader: person,
            now: Some(now),
            t: None,
            r: None,
        };
        let at = (&*with.kernel, with.graph);
        let from = (with.sets, with.clock);
        let parts = [(INVITED, &of.invited)];
        let also = (&of.invited, CAN_LOG_IN);
        let read = door_6::confirmation(at, from, with.releases, &reading, INVITE, &parts, also);
        let read = read.map_err(fault("identity: what is confirmed"))?;
        let read = read.ok_or(Refused::Closed)?;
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
            in_use: read.also && self.in_use(&of.invited)?,
            fingerprint: String::new(),
        };
        shown.fingerprint = printed(act, of, &shown);
        Ok(shown)
    }

    /// Whether a person has a passkey that logs in.
    fn in_use(&self, person: &Id) -> Result<bool, Refused> {
        let login = self.logins.login_of(KERNEL, person.as_str());
        let Some(login) = login.map_err(fault(LOGINS))? else {
            return Ok(false);
        };
        let has = self.logins.credentials(&login).map_err(fault(LOGINS))?;
        Ok(!has.is_empty())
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
        if is.fingerprint != shown || is.in_use {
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

    /// The person's own passkey answered: the act is recorded, and carried
    /// out. Used once, but where a fault stopped it: then it may be
    /// confirmed again, and is recorded once.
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
        let is = self.shown(with, (person, &act), now)?;
        if is.fingerprint != shown || is.in_use {
            return Err(Refused::Changed);
        }
        let of = self.awaits(person, &act, now)?;
        let (sent, invitation) = (of.sent.clone(), of.invitation.clone());
        let invited = of.invited.clone();
        // Before it is recorded, so that a fault here records nothing.
        let login = self.logins.login(KERNEL, invited.as_str());
        let login = login.map_err(fault(LOGINS))?;
        let secret = self.logins.invite(&login, invitation.as_str(), now);
        let secret = secret.map_err(fault(LOGINS))?;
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
        let answer = answer.unwrap_or(Answer::Fault(Fault::RecordingUnknown));
        let made = match &answer {
            Answer::Recorded(_) | Answer::First { .. } => Some(secret),
            Answer::Rejected(_) => {
                // Left behind, it would open nothing: the act is told anyway.
                let _ = self.logins.uninvite(invitation.as_str());
                None
            }
            _ => {
                return Ok(Done {
                    answer,
                    invitation: None,
                });
            }
        };
        self.awaiting.remove(&act);
        Ok(Done {
            answer,
            invitation: made,
        })
    }
}

fn printed(act: &str, of: &Awaiting, shown: &Shown) -> String {
    let text = |s: &str| Json::Text(s.to_owned());
    let mut all = vec![
        act,
        of.sent.actor.as_str(),
        of.invitation.as_str(),
        of.invited.as_str(),
        &shown.organisation,
        &shown.person,
        &shown.act.text,
        &shown.definition.text,
        shown.reason.as_deref().unwrap_or_default(),
        if shown.in_use { "in use" } else { "" },
    ];
    for p in &shown.parts {
        all.extend([&p.label.text, &p.concept.text, &p.name, p.id.as_str()]);
    }
    fingerprint(&Json::List(all.into_iter().map(text).collect()))
}
