//! What a crash breaks off is carried out, once; what fails for a moment is
//! not lost, nor taken for refused.

#[path = "../../passkey/tests/device.rs"]
mod device;

mod agents;
mod allowing;
mod proposing;

use std::path::{Path, PathBuf};

use model_store::ModelStore;
use module_lifecycle::start as modules;

use super::*;
use device::Device;

const HERE: &str = "http://localhost:8081";

/// The birth package, the trial's own modules, and the standard's
/// `uniti/party` from the corpus; `None` outside CI where it is not there.
fn documents() -> Option<Vec<String>> {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("people: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return None;
    };
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content");
    let party = Path::new(&corpus).join("standard/party");
    let mut out = Vec::new();
    for folder in [content.join("uniti-base"), content.join("demo"), party] {
        for file in std::fs::read_dir(folder).expect("a folder") {
            let path = file.expect("a file").path();
            if path.extension().is_some_and(|x| x == "json") {
                out.push(std::fs::read_to_string(path).expect("a document"));
            }
        }
    }
    Some(out)
}

struct Trial {
    at: PathBuf,
    people: People,
    kernel: Kernel,
    graph: &'static ModelStore,
    sets: Sets<'static>,
    drafts: Drafts,
    clock: Clock,
    releases: Releases,
    invitation: String,
    now: i64,
}

fn people_at(at: &Path) -> People {
    let pages = Pages {
        page: Vec::new(),
        script: Vec::new(),
        style: Vec::new(),
        confirm_page: Vec::new(),
        confirm_script: Vec::new(),
        modules_page: Vec::new(),
        modules_script: Vec::new(),
        passkeys_page: Vec::new(),
        passkeys_script: Vec::new(),
        allow_page: Vec::new(),
        allow_script: Vec::new(),
    };
    People::open(at, HERE, pages).expect("the logins")
}

impl Trial {
    fn new(name: &str) -> Option<Trial> {
        Trial::founded(name, &format!("{HERE}/"), None)
    }

    /// `shell`: the identifier of its own shell. `own`: a module of its own,
    /// by its address and its text, installed with the others.
    fn founded(name: &str, shell: &str, own: Option<(&str, &str)>) -> Option<Trial> {
        let mut documents = documents()?;
        if let Some((address, text)) = own {
            let uses = r#""demo/boat-hire": "v1","#;
            let with = format!(r#"{uses} "{address}": "v1","#);
            let trial = |d: &&mut String| d.contains(r#""module": "demo/trial""#);
            let of = documents.iter_mut().find(trial).expect("the application");
            assert!(of.contains(uses));
            *of = of.replace(uses, &with);
            documents.push(text.to_owned());
        }
        let at = std::env::temp_dir().join(format!("uniti-people-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        let graph = model_store::start::open(&at.join("models")).expect("a store");
        let graph: &'static ModelStore = Box::leak(Box::new(graph));
        let all: Vec<&str> = documents.iter().map(String::as_str).collect();
        modules::bring_in(graph, &all).expect("stored");
        let sets = modules::sets(graph);
        let clock = reactions_and_clock::start::clock();
        let founding = Founding {
            name: "PT Nusantara Sejahtera".into(),
            time_zone: "+07:00".into(),
            founder_name: "Sari Wulandari".into(),
            founder_email: None,
            shell: shell.to_owned(),
        };
        let mut people = people_at(&at);
        let of = (graph, &sets, &clock);
        let founded = trial(
            &mut people,
            &at.join("kernel"),
            of,
            &founding,
            "demo/trial@v1",
        );
        let founded = founded.expect("founded");
        let releases = read_gate::start::releases(&founded.kernel).expect("a record");
        Some(Trial {
            drafts: module_lifecycle::start::drafts(&at.join("drafts")),
            at,
            people,
            kernel: founded.kernel,
            graph,
            sets,
            clock,
            releases,
            invitation: founded.invitation,
            now: founded.at,
        })
    }

    fn with(&mut self) -> (&mut People, With<'_>) {
        let with = With {
            kernel: &mut self.kernel,
            graph: self.graph,
            sets: &self.sets,
            drafts: &self.drafts,
            clock: &self.clock,
            releases: &mut self.releases,
        };
        (&mut self.people, with)
    }

    /// A passkey made for Sari, and what is kept of it before it is recorded.
    fn waiting(&mut self, phone: &mut Device, request_key: &str) -> Waiting {
        let (now, secret) = (self.now, self.invitation.clone());
        let (people, mut with) = self.with();
        let asked = people.invited(&mut with, &secret, now).expect("asked");
        let Ok(Asked::Makes {
            making,
            login,
            owner,
            ..
        }) = people.take(&asked.question, now)
        else {
            panic!("a passkey was asked for");
        };
        let made = people.site.made(&phone.make(&asked.ask), &making);
        let made = made.expect("made");
        let invited = people.logins.invited(&secret, now).expect("read");
        Waiting {
            handle: identity_logins::opaque().expect("random"),
            login,
            owner,
            credential: made.credential,
            key: made.key,
            request_key: request_key.to_owned(),
            invitation: invited.map(|i| i.invitation),
            entity: ENTITY.to_owned(),
            made: now,
        }
    }

    fn logs_in(&mut self, phone: &Device) -> Result<String, Refused> {
        let asked = self.people.ask(self.now).expect("asked");
        let answer = phone.show(&asked.ask);
        let now = self.now;
        let (people, mut with) = self.with();
        people.answer(&mut with, (&asked.question, &answer), now)
    }

    /// Another passkey of Sari's, made with the one she has.
    fn adds(&mut self, phone: &Device, laptop: &mut Device) {
        let now = self.now;
        let (people, mut with) = self.with();
        let asked = people.ask(now).expect("asked");
        let shown = phone.show(&asked.ask);
        let session = people.answer(&mut with, (&asked.question, &shown), now);
        let sari = people.recognise(&session.expect("in"), now).expect("known");
        let asked = people.ask_to_add(&sari.person, now).expect("asked");
        let shown = phone.show(&asked.ask);
        let of = (asked.question.as_str(), shown.as_str());
        let asked = people.may_add(&mut with, &sari.person, of, now);
        let asked = asked.expect("asked");
        let made = laptop.make(&asked.ask);
        let of = (asked.question.as_str(), made.as_str());
        people.add(&mut with, &sari.person, of, now).expect("added");
    }

    fn last(&self) -> u64 {
        kernel::door_13::state(&self.kernel).last
    }
}

const ENTITY: &str = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c12";
const KEY: &str = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11";

/// The founder's link once more, and an agent let in on the founder's word,
/// would be ways into a true organisation: a trial's kernel alone has them.
#[test]
fn what_a_trial_alone_does_is_refused_of_any_other_kernel() {
    use kernel::door_9::{Kind, birth};
    let Some(mut t) = Trial::new("alone") else {
        return;
    };
    // Of a trial's it is done: the link before ends.
    let (people, with) = t.with();
    let again = people.invite_again(with.kernel).expect("made");
    t.invitation = again.expect("a link");
    let sari = t.in_with(&mut Device::new(1, HERE)).1;
    for (n, kind) in [Kind::Main, Kind::Example].into_iter().enumerate() {
        let other = birth(&t.at.join(format!("other-{n}")), kind, "+07:00").expect("a kernel");
        let own = std::mem::replace(&mut t.kernel, other);
        let since = t.now;
        let (people, mut with) = t.with();
        let link = people.invite_again(with.kernel).expect_err("no trial");
        let agent = example(&mut with, (&sari, since), Vec::new(), Vec::new());
        assert_eq!(agent.expect_err("no trial"), link);
        assert!(link.contains("in a trial alone"), "{link}");
        assert_eq!(t.last(), 0, "nothing is recorded");
        t.kernel = own;
    }
}

#[test]
fn a_passkey_kept_before_a_crash_is_registered_at_the_next_start() {
    let Some(mut t) = Trial::new("crash") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let of = t.waiting(&mut phone, KEY);
    t.people.logins.wait(&of).expect("kept");
    // The crash; and the start after it, twice.
    t.people = people_at(&t.at);
    for _ in 0..2 {
        let (people, mut with) = t.with();
        people.catch_up(&mut with).expect("caught up");
        assert_eq!(t.last(), 2, "recorded once");
    }
    let session = t.logs_in(&phone).expect("logged in");
    let now = t.now;
    assert!(t.people.recognise(&session, now).is_ok());
    let secret = t.invitation.clone();
    let (people, mut with) = t.with();
    let again = people.invited(&mut with, &secret, now);
    assert_eq!(again, Err(Refused::NotRecognised), "used");
}

/// Not known whether the first was recorded: she logs in with it, or is told
/// to; a second is not made.
#[test]
fn a_passkey_not_known_to_be_recorded_is_known_before_another_is_made() {
    let Some(mut t) = Trial::new("unknown") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let of = t.waiting(&mut phone, KEY);
    t.people.logins.wait(&of).expect("kept");
    let (now, secret) = (t.now, t.invitation.clone());
    let (people, mut with) = t.with();
    let second = people.invited(&mut with, &secret, now);
    assert_eq!(second, Err(Refused::NotRecognised), "the first is recorded");
    assert_eq!(t.last(), 2);
    assert!(t.logs_in(&phone).is_ok());

    let Some(mut t) = Trial::new("unknown-login") else {
        return;
    };
    let of = t.waiting(&mut phone, KEY);
    t.people.logins.wait(&of).expect("kept");
    assert!(t.logs_in(&phone).is_ok(), "logging in settles it too");
}

#[test]
fn one_recorded_before_the_crash_is_not_recorded_again() {
    let Some(mut t) = Trial::new("recorded") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let of = t.waiting(&mut phone, KEY);
    let (people, mut with) = t.with();
    people.carry_out(&mut with, &of, false).expect("recorded");
    assert_eq!(t.last(), 2);
    // As a crash leaves it: recorded, and not yet kept as recorded.
    t.people.logins.wait(&of).expect("kept");
    let (people, mut with) = t.with();
    people.catch_up(&mut with).expect("caught up");
    assert_eq!(t.last(), 2, "under the same key: the first result");
    assert!(t.logs_in(&phone).is_ok());
}

#[test]
fn a_second_passkey_with_the_same_invitation_never_was() {
    let Some(mut t) = Trial::new("twice") else {
        return;
    };
    let (mut phone, mut laptop) = (Device::new(1, HERE), Device::new(2, HERE));
    let (now, secret) = (t.now, t.invitation.clone());
    let (people, mut with) = t.with();
    let one = people.invited(&mut with, &secret, now).expect("asked");
    let two = people.invited(&mut with, &secret, now).expect("asked");
    let answer = phone.make(&one.ask);
    let of = (one.question.as_str(), answer.as_str());
    people.register(&mut with, of, now).expect("registered");
    let answer = laptop.make(&two.ask);
    let of = (two.question.as_str(), answer.as_str());
    let refused = people.register(&mut with, of, now);
    assert_ne!(phone.user, laptop.user, "a device would replace the first");
    assert_eq!(refused, Err(Refused::NotRecognised));
    assert_eq!(t.last(), 2);
    assert_eq!(t.logs_in(&laptop), Err(Refused::NotRecognised));
    assert!(t.logs_in(&phone).is_ok());
}

#[test]
fn a_question_is_answered_within_five_minutes_and_they_do_not_pile_up() {
    let Some(mut t) = Trial::new("questions") else {
        return;
    };
    let first = t.people.ask(t.now).expect("asked").question;
    for _ in 0..WAITING_AT_ONCE {
        t.people.ask(t.now + 1).expect("asked");
    }
    assert_eq!(t.people.asked.len(), WAITING_AT_ONCE);
    assert!(t.people.take(&first, t.now + 1).is_err(), "made room");
    let last = t.people.ask(t.now + 1).expect("asked").question;
    let late = t.now + 1 + ANSWERED_WITHIN;
    assert!(t.people.take(&last, late).is_err());
    t.people.ask(late).expect("asked");
    assert_eq!(t.people.asked.len(), 1, "those too old are gone");
}

/// Revoking is confirmed, and the program stops: the passkey opens nothing,
/// and it is recorded at the next start, once; the other logs in.
#[test]
fn a_revoking_broken_off_is_closed_and_carried_out_at_the_next_start() {
    let Some(mut t) = Trial::new("revoking") else {
        return;
    };
    let (mut phone, mut laptop) = (Device::new(1, HERE), Device::new(2, HERE));
    let (now, secret) = (t.now, t.invitation.clone());
    let (people, mut with) = t.with();
    let asked = people.invited(&mut with, &secret, now).expect("asked");
    let made = phone.make(&asked.ask);
    let session = people.register(&mut with, (&asked.question, &made), now);
    let session = session.expect("in");
    let sari = people.recognise(&session, now).expect("known").person;
    let asked = people.ask_to_add(&sari, now).expect("asked");
    let shown = phone.show(&asked.ask);
    let of = (asked.question.as_str(), shown.as_str());
    let asked = people.may_add(&mut with, &sari, of, now).expect("asked");
    let made = laptop.make(&asked.ask);
    let of = (asked.question.as_str(), made.as_str());
    people.add(&mut with, &sari, of, now).expect("added");
    let login = people.own(&sari).expect("a login");
    let mut held = people.passkeys(&sari).expect("read");
    held.truncate(1);
    let lost = held[0].entity.clone();
    // Whoever holds the phone was just asked to make another.
    let asked = people.ask_to_add(&sari, now).expect("asked");
    let shown = phone.show(&asked.ask);
    let of = (asked.question.as_str(), shown.as_str());
    let asked = people.may_add(&mut with, &sari, of, now).expect("asked");
    let begun = people.begin_revoking((&login, held), (&sari, None), None);
    assert_eq!(begun.expect("kept").len(), 1);
    // Before anything is recorded: neither its session, nor that question.
    assert!(people.recognise(&session, now).is_err());
    let made = Device::new(9, HERE).make(&asked.ask);
    let of = (asked.question.as_str(), made.as_str());
    let added = people.add(&mut with, &sari, of, now);
    assert_eq!(added, Err(Refused::NotRecognised));
    assert_eq!(t.last(), 3);

    // The crash; and the start after it, twice.
    t.people = people_at(&t.at);
    for _ in 0..2 {
        let (people, mut with) = t.with();
        people.catch_up(&mut with).expect("caught up");
        assert_eq!(t.last(), 4, "recorded once");
    }
    assert_eq!(t.logs_in(&phone), Err(Refused::NotRecognised));
    assert!(t.logs_in(&laptop).is_ok());
    assert!(t.people.recognise(&session, now).is_err(), "ended with it");
    let left = t.people.passkeys(&sari).expect("read");
    assert!(left.len() == 1 && left[0].entity != lost);
}

/// A fault stopped a revoking she confirmed: looking at it again finishes
/// it. And an invitation not recorded leaves an earlier link as it was.
#[test]
fn what_a_fault_stopped_is_finished_or_never_was() {
    let Some(mut t) = Trial::new("fault") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (now, secret) = (t.now, t.invitation.clone());
    let (people, mut with) = t.with();
    let sari = people.logins.invited(&secret, now).expect("read");
    let login = sari.expect("invited").login;
    let sari = people.person(&login).expect("Sari");
    let invitation = identifier().expect("one");
    let mut unread = inviting(&sari, &sari);
    unread.request_key = Some("no key".to_owned());
    let done = people.invite(&mut with, unread, (&invitation, &sari), now);
    let answer = done.expect("told").answer;
    assert!(matches!(answer, Answer::Door(_)), "{answer:?}");
    let asked = people.invited(&mut with, &secret, now);
    let asked = asked.expect("her link opens as before");
    let made = phone.make(&asked.ask);
    let of = (asked.question.as_str(), made.as_str());
    people.register(&mut with, of, now).expect("in");

    t.adds(&phone, &mut Device::new(2, HERE));
    let (people, mut with) = t.with();
    let mut held = people.passkeys(&sari).expect("read");
    held.truncate(1);
    let kind = (
        "uniti-base/system/revoke_passkey",
        [(
            "passkey".to_owned(),
            vec![One {
                id: Id::parse(&held[0].entity),
                ..One::default()
            }],
        )]
        .into(),
    );
    let revoking = own_act(sari.clone(), KEY, None, kind);
    let act = people.link(revoking, now).expect("a link");
    let begun = people.begin_revoking((&login, held), (&sari, None), None);
    begun.expect("kept");
    let gone = people.shown(&mut with, (&sari, &act), now);
    assert_eq!(gone, Err(Refused::NotThere), "revoked, and told so");
    assert_eq!(people.logins.revoking(), Ok(vec![]));
    assert_eq!(t.last(), 4);
}

#[test]
fn a_link_for_another_device_is_open_for_ten_minutes() {
    let Some(mut t) = Trial::new("ten") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (now, secret) = (t.now, t.invitation.clone());
    let (people, mut with) = t.with();
    let asked = people.invited(&mut with, &secret, now).expect("asked");
    let made = phone.make(&asked.ask);
    let session = people.register(&mut with, (&asked.question, &made), now);
    let sari = people.recognise(&session.expect("in"), now).expect("known");
    let asked = people.ask_to_add(&sari.person, now).expect("asked");
    let shown = phone.show(&asked.ask);
    let of = (asked.question.as_str(), shown.as_str());
    let asked = people.may_add(&mut with, &sari.person, of, now);
    let link = people.link_to_add(&sari.person, &asked.expect("asked").question, now);
    let link = link.expect("a link");
    let late = now + 10 * 60;
    let mut tablet = Device::new(2, HERE);
    let mut open = |people: &mut People, at| people.ask_by_link(&mut with, &link, at);
    for wrong in [late, now - 1] {
        assert_eq!(open(people, wrong), Err(Refused::NotRecognised));
    }
    let asked = open(people, late - 1).expect("the last second");
    // Asked in time, and made too late.
    let made = tablet.make(&asked.ask);
    let of = (asked.question.as_str(), made.as_str());
    let added = people.add_by_link(&mut with, of, late);
    assert_eq!(added, Err(Refused::NotRecognised));
}

/// The program stops before an invitation is submitted, whose old passkeys
/// are closed already: at the next start it is recorded, and only then are
/// they revoked; where it is refused, they stay.
#[test]
fn no_passkey_ends_for_an_invitation_that_is_not_recorded() {
    for (name, by_her, last) in [("follows", true, 5), ("refused", false, 3)] {
        let Some(mut t) = Trial::new(name) else {
            return;
        };
        let mut phone = Device::new(1, HERE);
        let (now, secret) = (t.now, t.invitation.clone());
        let (people, mut with) = t.with();
        let asked = people.invited(&mut with, &secret, now).expect("asked");
        let made = phone.make(&asked.ask);
        let session = people.register(&mut with, (&asked.question, &made), now);
        let session = session.expect("in");
        let sari = people.recognise(&session, now).expect("known").person;
        let login = people.own(&sari).expect("a login");
        t.adds(&phone, &mut Device::new(2, HERE));
        let people = &mut t.people;
        let mut held = people.passkeys(&sari).expect("read");
        held.truncate(1);
        let nobody = Id::parse("00000000-0000-4000-8000-000000000001").expect("one");
        let invitation = identifier().expect("one");
        let made = people.logins.invite(&login, invitation.as_str(), now);
        made.expect("kept");
        let by = (if by_her { &sari } else { &nobody }, None);
        let begun = people.begin_revoking((&login, held), by, Some((&invitation, KEY)));
        assert_eq!(begun.expect("kept").len(), 1);
        t.people = people_at(&t.at);
        for _ in 0..2 {
            let (people, mut with) = t.with();
            people.catch_up(&mut with).expect("caught up");
            assert_eq!(t.last(), last, "the invitation, then the revoking");
        }
        assert_eq!(t.logs_in(&phone).is_ok(), !by_her);
        assert_eq!(t.people.recognise(&session, now).is_ok(), !by_her);
    }
}

/// Sari's act of inviting one who is there.
fn inviting(actor: &Id, invited: &Id) -> Sent {
    let person = Part::Value(kernel::Value::Reference(invited.clone()));
    let invitation = One {
        given: [("person".to_owned(), person)].into(),
        ..One::default()
    };
    Sent {
        actor: actor.clone(),
        task: None,
        approver: None,
        source: "test".to_owned(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Call(Call {
            kind: "uniti-base/system/invite".to_owned(),
            valid: None,
            entities: [("invitation".to_owned(), vec![invitation])].into(),
        }),
    }
}

#[test]
fn what_awaits_is_open_for_a_day_and_twenty_of_one_person() {
    let Some(mut t) = Trial::new("awaits") else {
        return;
    };
    let day = 24 * 60 * 60;
    let login = t.people.logins.invited(&t.invitation, t.now);
    let login = login.expect("read").expect("invited").login;
    let sari = t.people.person(&login).expect("Sari");
    let now = t.now;
    let (people, mut with) = t.with();
    let act = people.link(inviting(&sari, &sari), now).expect("a link");
    let mut at = |people: &mut People, act: &str, now| people.shown(&mut with, (&sari, act), now);
    assert!(at(people, &act, now + 5).is_ok());
    // A day later, and by a clock set back, it is there no longer.
    let gone = Err(Refused::NotThere);
    assert_eq!(at(people, &act, now + day), gone);
    assert_eq!(at(people, &act, now - 5 * day), gone);

    for _ in 0..20 {
        people
            .link(inviting(&sari, &sari), now + 1)
            .expect("a link");
    }
    assert_eq!(people.awaiting.len(), 20);
    assert_eq!(at(people, &act, now + 1), gone, "the oldest makes room");
}

/// What agents hand on takes no place of what their person began, nor the
/// other way round. All in one second: the oldest is the first asked for.
#[test]
fn what_agents_hand_on_is_counted_apart() {
    let Some(mut t) = Trial::new("handed") else {
        return;
    };
    let now = t.now;
    let login = t.people.logins.invited(&t.invitation, now);
    let login = login.expect("read").expect("invited").login;
    let sari = t.people.person(&login).expect("Sari");
    let people = &mut t.people;
    let new = || write_gate::door_1::identifier().expect("an identifier");
    let approving = |proposal: &Id| write_gate::door_1::Sent {
        content: Content::Call(Call {
            kind: write_gate::door_1::APPROVE.to_owned(),
            valid: None,
            entities: [(
                "proposal".to_owned(),
                vec![One {
                    id: Some(proposal.clone()),
                    ..One::default()
                }],
            )]
            .into(),
        }),
        ..inviting(&sari, &sari)
    };
    let waits = |people: &People, act: &str| people.awaiting.contains_key(act);

    // She began one herself, and approves a proposal from its page.
    let hers = people.link(inviting(&sari, &sari), now).expect("a link");
    let proposal = new();
    let own = people.link(approving(&proposal), now).expect("a link");
    let first = people.handed(approving(&proposal), now).expect("a link");
    assert_ne!(first, own);
    // Handed on again, it is the same, and takes no other place.
    let again = people.handed(approving(&proposal), now);
    assert_eq!(again.as_deref(), Ok(&*first));
    assert_eq!(people.awaiting.len(), 3);

    for _ in 0..20 {
        people.handed(approving(&new()), now).expect("a link");
    }
    assert_eq!(people.awaiting.len(), 22);
    assert!(!waits(people, &first), "the oldest of theirs makes room");
    assert!(waits(people, &hers) && waits(people, &own));
    // The proposal waits: another link is made for it, for either.
    let anew = people.handed(approving(&proposal), now);
    assert!(waits(people, &anew.expect("a link")));
    assert!(people.link(approving(&proposal), now).is_ok());

    for _ in 0..20 {
        people.link(inviting(&sari, &sari), now).expect("a link");
    }
    assert_eq!(people.awaiting.len(), 40);
    let theirs = people.awaiting.values().filter(|a| a.handed).count();
    assert_eq!(theirs, 20, "she takes no place of theirs");
}

#[test]
fn a_confirmation_proved_counts_failures_anew() {
    let Some(mut t) = Trial::new("anew") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let secret = t.invitation.clone();
    let now = t.now;
    let (people, mut with) = t.with();
    let asked = people.invited(&mut with, &secret, now).expect("asked");
    let made = phone.make(&asked.ask);
    let began = people.register(&mut with, (&asked.question, &made), now);
    let sari = people.recognise(&began.expect("in"), now).expect("known");
    let login = people.logins.login_of(KERNEL, sari.person.as_str());
    let login = login.expect("read").expect("a login");
    // Of herself, who can log in: shown, and never asked for.
    let of = inviting(&sari.person, &sari.person);
    let act = people.link(of, now).expect("a link");
    let is = people
        .shown(&mut with, (&sari.person, &act), now)
        .expect("shown");
    assert!(is.own);
    let asked = people.ask_to_confirm(&mut with, &sari.person, (&act, &is.fingerprint), now);
    assert_eq!(asked, Err(Refused::Changed));

    for _ in 0..2 {
        people.logins.failed(&login, now).expect("counted");
    }
    let (ask, showing) = people.site.show().expect("asked");
    let shown = phone.show(&ask);
    let proved = people.prove(&mut with, (showing, &shown), Some(&login), now);
    assert_eq!(proved.as_deref(), Ok(login.as_str()));
    people.logins.failed(&login, now).expect("counted");
    assert_eq!(people.logins.held_back(&login, now), Ok(None));
}
