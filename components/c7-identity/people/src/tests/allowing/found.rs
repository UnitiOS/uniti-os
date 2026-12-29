//! A client the kernel knows, and the store of logins does not (F-86).

use identity_logins::Client;
use read_gate::door_6;

use super::*;
use crate::allowing::reading;

/// A value is replaced from a later second on (FACT-10): the client its agent
/// works through, too, where it is allowed again.
fn a_second_later() {
    std::thread::sleep(std::time::Duration::from_millis(1100));
}

/// A module of the organisation's own that closes every client to everyone.
const CLOSES: &str = r#"{"module": "demo/closes", "version": "v1",
    "forms": {"module": "1", "read_rule": "1", "formula": "1"},
    "uses": {"uniti-base/system": "v1"},
    "content": {"no_clients": {"form": "read_rule", "closes": true,
        "label": {"en": "No clients"}, "definition": {"en": "No client is seen."},
        "applies_to": {"concept": "Client"},
        "condition": {"op": "value", "value": {"yes_no": true}}}}}"#;

impl Trial {
    /// The store of logins as it is now, kept to be set back to.
    fn kept(&mut self) -> PathBuf {
        let kept = self.at.join("kept");
        self.away(|store| std::fs::copy(store, &kept).map(drop));
        kept
    }

    fn set_back(&mut self, kept: &Path) {
        self.away(|store| std::fs::copy(kept, store).map(drop));
        assert_eq!(self.stored(), None);
        self.known("Agent", &[BACK]);
    }

    /// The store let go, `meanwhile` done to its file, and opened again.
    fn away(&mut self, meanwhile: impl FnOnce(&Path) -> std::io::Result<()>) {
        let elsewhere = self.at.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).expect("a folder");
        self.people = people_at(&elsewhere);
        meanwhile(&self.at.join("logins.sqlite")).expect("done");
        self.people = people_at(&self.at);
    }

    /// The client, as the store of logins knows it.
    fn stored(&self) -> Option<Client> {
        self.people.logins.client(KERNEL, CLIENT).expect("read")
    }

    /// The same, as the kernel does, for who reads.
    fn in_kernel(&mut self, who: &Id, identifier: &str) -> Option<Client> {
        let now = self.now;
        let (_, with) = self.with();
        let reading = reading(who, now);
        let at = (&*with.kernel, with.graph);
        let from = (with.sets, with.clock);
        let found = door_6::client(at, from, with.releases, &reading, identifier);
        found.expect("read").map(|(client, agent)| Client {
            client: client.as_str().to_owned(),
            agent: agent.as_str().to_owned(),
        })
    }

    fn organisation(&mut self, who: &Id) -> Id {
        let now = self.now;
        let (_, with) = self.with();
        let (act, reading) = ("uniti-base/system/invite", reading(who, now));
        let at = (&*with.kernel, with.graph);
        let from = (with.sets, with.clock);
        let read = door_6::confirmation(at, from, with.releases, &reading, act, &[], &[]);
        read.expect("read").expect("open").organisation.id
    }

    /// Asked for eight hours, and allowed: as the write gate refuses it.
    fn refused(&mut self, who: &Id, phone: &Device) -> String {
        let shown = self.wants(who).fingerprint;
        let until = Some(self.now + 8 * HOUR);
        let asked = self.asked(who, &shown, until).expect("asked");
        let refused = self.touched(who, &asked, phone);
        let Ok(Allowed::Refused(Answer::Rejected(why))) = &refused else {
            panic!("{refused:?}")
        };
        assert_eq!(self.people.logins.allowing(), Ok(vec![]));
        assert_eq!(self.stored(), None, "nothing is learnt of it");
        let by = why.reasons.iter().map(|r| format!("{:?}", r.by));
        by.collect()
    }

    fn records(&mut self, sent: Sent) -> Id {
        let (_, mut with) = self.with();
        let answer = submitted(&mut with, sent);
        let Answer::Recorded(done) = answer else {
            panic!("{answer:?}")
        };
        done.new
            .first()
            .map(|(_, id)| id.clone())
            .unwrap_or(done.action)
    }

    /// Another member, with a passkey of their own.
    pub(in crate::tests) fn member(&mut self, sari: &Id, name: &str, phone: &mut Device) -> Id {
        let new = || super::super::identifier().expect("one");
        let act = |kind: &str, entities: Vec<(&str, One)>| {
            let entities = entities
                .into_iter()
                .map(|(k, one)| (k.to_owned(), vec![one]));
            own_act(
                sari.clone(),
                new().as_str(),
                None,
                (kind, entities.collect()),
            )
        };
        let named = kernel::Value::Text {
            text: name.to_owned(),
            lang: None,
        };
        let person = One {
            given: [("name".to_owned(), Part::Value(named))].into(),
            ..One::default()
        };
        let person = vec![("person", person)];
        let person = self.records(act("uniti-base/system/record_person", person));
        let there = |id: Id| One {
            id: Some(id),
            ..One::default()
        };
        let entities = vec![
            ("organisation", there(self.organisation(sari))),
            ("person", there(person.clone())),
        ];
        self.records(act("uniti-base/permissions/add_member", entities));
        let (now, invitation) = (self.now, new());
        let (people, mut with) = self.with();
        let mut sent = inviting(sari, &person);
        sent.request_key = Some(new().as_str().to_owned());
        if let Content::Call(call) = &mut sent.content {
            for one in call.entities.values_mut().flatten() {
                one.id = Some(invitation.clone());
            }
        }
        let done = people.invite(&mut with, sent, (&invitation, &person), now);
        let secret = done.expect("invited").invitation.expect("a link");
        let asked = people.invited(&mut with, &secret, now).expect("asked");
        let made = phone.make(&asked.ask);
        let of = (asked.question.as_str(), made.as_str());
        people.register(&mut with, of, now).expect("registered");
        person
    }
}

/// Its store set back to before the client was allowed: it is the same client
/// with the same agent, and only a task is new. **Nothing is learnt before
/// the person confirmed it** with their own passkey.
#[test]
fn a_client_the_store_forgot_is_the_same_once_its_person_allows_it() {
    let Some(mut t) = Trial::new("forgot") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (_, sari) = t.in_with(&mut phone);
    let kept = t.kept();
    t.known("Agent", &[BACK]);
    t.allows(&sari, &phone);
    let was = t.stored().expect("known");
    t.set_back(&kept);
    let last = t.last();

    // Looked at, asked for, and answered by another's passkey.
    let shown = t.wants(&sari).fingerprint;
    let until = Some(t.now + 8 * HOUR);
    let asked = t.asked(&sari, &shown, until).expect("asked");
    let other = t.touched(&sari, &asked, &Device::new(3, HERE));
    assert!(other.is_err(), "{other:?}");
    let asked = t.asked(&sari, &shown, until).expect("asked");
    let otherwise = t.asked(&sari, "sha256:1", until);
    assert_eq!(otherwise, Err(Refused::Changed));
    assert_eq!((t.stored(), t.last()), (None, last), "nothing is learnt");
    a_second_later();

    let allowed = t.touched(&sari, &asked, &phone);
    assert!(matches!(allowed, Ok(Allowed::To(_))), "{allowed:?}");
    assert_eq!((t.stored(), t.last()), (Some(was), last + 1));
}

/// The act of allowing was recorded, and written otherwise by the version
/// that tries it again: its key is let go, and the client is found.
#[test]
fn an_allowing_written_otherwise_since_is_let_go_and_its_client_found() {
    let Some(mut t) = Trial::new("otherwise") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (login, sari) = t.in_with(&mut phone);
    let of = broken_off(&mut t, &login, (CLIENT, KEY));
    let mut sent = sent(sari.clone(), &of).expect("written");
    sent.source = "before".to_owned();
    t.records(sent);
    let last = t.last();
    let (people, mut with) = t.with();
    let _ = people.catch_up(&mut with);
    assert_eq!(t.people.logins.allowing(), Ok(vec![]));
    assert_eq!((t.stored(), t.last()), (None, last));
    t.known("Agent", &[BACK]);
    a_second_later();
    t.allows(&sari, &phone);
    let is = t.stored().expect("known");
    assert_eq!((is.client, is.agent), (of.client, of.agent));
    assert_eq!(t.last(), last + 1);
}

/// Two people ask for the same new client at once: the second allows the one
/// the first did, whether the store of logins still knows it or not.
#[test]
fn a_client_allowed_by_two_at_once_is_one() {
    for forgets in [false, true] {
        let Some(mut t) = Trial::new(&format!("two-{forgets}")) else {
            return;
        };
        let (mut hers, mut his) = (Device::new(1, HERE), Device::new(2, HERE));
        let (_, sari) = t.in_with(&mut hers);
        let budi = t.member(&sari, "Budi", &mut his);
        let kept = t.kept();
        t.known("Agent", &[BACK]);
        let until = Some(t.now + 8 * HOUR);
        let shown = t.wants(&budi).fingerprint;
        let asked = t.asked(&budi, &shown, until).expect("asked");
        t.allows(&sari, &hers);
        let (was, last) = (t.stored().expect("known"), t.last());
        a_second_later();
        let allowed = if forgets {
            t.set_back(&kept);
            let asked = t.asked(&budi, &shown, until).expect("asked");
            t.touched(&budi, &asked, &his)
        } else {
            t.touched(&budi, &asked, &his)
        };
        assert!(matches!(allowed, Ok(Allowed::To(_))), "{allowed:?}");
        assert_eq!((t.stored(), t.last()), (Some(was), last + 1));
    }
}

/// Never taken: a client closed to the person, and the organisation's own
/// shell, through which no agent works. Refused as a client recorded already
/// always was, in the same words.
#[test]
fn a_client_closed_or_with_no_agent_is_not_taken() {
    let closes = Some(("demo/closes", CLOSES));
    let Some(mut t) = Trial::founded("closed", &format!("{HERE}/"), closes) else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (_, sari) = t.in_with(&mut phone);
    let kept = t.kept();
    t.known("Agent", &[BACK]);
    t.allows(&sari, &phone);
    t.set_back(&kept);
    assert_eq!(t.in_kernel(&sari, CLIENT), None);
    let closed = t.refused(&sari, &phone);
    assert!(closed.contains("client_known_once"), "{closed}");

    let Some(mut t) = Trial::founded("shell", CLIENT, None) else {
        return;
    };
    let (_, sari) = t.in_with(&mut phone);
    t.known("Agent", &[BACK]);
    assert_eq!(t.in_kernel(&sari, CLIENT), None);
    assert_eq!(t.refused(&sari, &phone), closed);
}

/// The store holds the same client by another identifier: refused in the
/// same words, never told as a fault, and what the store holds stays.
#[test]
fn a_client_known_by_another_identifier_is_refused() {
    let Some(mut t) = Trial::new("renamed") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (_, sari) = t.in_with(&mut phone);
    let kept = t.kept();
    t.known("Agent", &[BACK]);
    t.allows(&sari, &phone);
    let was = t.stored().expect("known");
    t.set_back(&kept);
    let other = "https://other.example/client";
    assert_eq!(t.people.logins.learns(KERNEL, other, &was), Ok(true));
    for _ in 0..2 {
        let refused = t.refused(&sari, &phone);
        assert!(refused.contains("client_known_once"), "{refused}");
    }
    assert_eq!(t.people.logins.client(KERNEL, other), Ok(Some(was)));
}

/// Found by the whole of its identifier alone, by who may see it.
#[test]
fn a_client_is_found_by_exactly_its_identifier() {
    let Some(mut t) = Trial::new("exactly") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (_, sari) = t.in_with(&mut phone);
    t.known("Agent", &[BACK]);
    t.allows(&sari, &phone);
    assert_eq!(t.in_kernel(&sari, CLIENT), t.stored());
    let longer = format!("{CLIENT}/");
    for other in [
        &CLIENT[..CLIENT.len() - 1],
        &longer,
        &CLIENT.to_uppercase(),
        "",
    ] {
        assert_eq!(t.in_kernel(&sari, other), None, "{other}");
    }
    let nobody = Id::parse(ENTITY).expect("an id");
    assert_eq!(t.in_kernel(&nobody, CLIENT), None);
}
