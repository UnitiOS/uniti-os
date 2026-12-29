//! The page "allow this client" (F-74), for a client made up here.

use identity_logins::{Allowing, Allows};

use super::agents::{CHALLENGE, CLIENT, VERIFIER};
use super::*;
use crate::allowing::{Allowed, Comes, Until, Wants, sent};

mod faulty;

const HOUR: i64 = 60 * 60;
const BACK: &str = "https://agent.example/back";

fn document(name: &str, returns: &[&str]) -> String {
    let returns: Vec<String> = returns.iter().map(|r| format!("{r:?}")).collect();
    let returns = returns.join(",");
    format!(r#"{{"client_id": "{CLIENT}", "client_name": "{name}", "redirect_uris": [{returns}]}}"#)
}

fn asks(back: &str) -> String {
    format!(
        "client_id={CLIENT}&redirect_uri={back}&response_type=code&state=x\
         &code_challenge={CHALLENGE}&code_challenge_method=S256"
    )
}

impl Trial {
    fn comes(&mut self, who: &Id, query: &str) -> Comes {
        let now = self.now;
        let (people, mut with) = self.with();
        let comes = people.to_allow(&mut with, (who, query), now);
        comes.expect("read")
    }

    fn wants(&mut self, who: &Id) -> Wants {
        match self.comes(who, &asks(BACK)) {
            Comes::Wants(wants) => wants,
            other => panic!("{other:?}"),
        }
    }

    fn asked(&mut self, who: &Id, shown: &str, until: Option<i64>) -> Result<Question, Refused> {
        let now = self.now;
        let (people, mut with) = self.with();
        people.ask_to_allow(&mut with, (who, &asks(BACK)), (shown, until), now)
    }

    fn touched(&mut self, who: &Id, asked: &Question, phone: &Device) -> Result<Allowed, Refused> {
        let (now, answer) = (self.now, phone.show(&asked.ask));
        let (people, mut with) = self.with();
        people.allow(&mut with, who, (&asked.question, &answer), now)
    }

    /// Allowed as the page offers it: for eight hours, or until the end that
    /// stands. The code.
    fn allows(&mut self, who: &Id, phone: &Device) -> String {
        let wants = self.wants(who);
        let until = match &wants.until {
            Until::Chosen(ends) => ends.first().copied(),
            Until::Stands(_) => None,
        };
        let asked = self.asked(who, &wants.fingerprint, until).expect("asked");
        let allowed = self.touched(who, &asked, phone);
        let Ok(Allowed::To(to)) = allowed else {
            panic!("{allowed:?}")
        };
        assert!(to.starts_with(BACK) && to.contains("state=x"));
        let code = to.split("code=").nth(1).and_then(|c| c.split('&').next());
        code.expect("a code").to_owned()
    }

    fn known(&mut self, name: &str, returns: &[&str]) {
        let known = self.people.knows(CLIENT, &document(name, returns));
        assert_eq!(known, Ok(()));
    }
}

fn token(t: &mut Trial, code: &str) -> String {
    let form = format!(
        "grant_type=authorization_code&code={code}&client_id={CLIENT}&code_verifier={VERIFIER}"
    );
    let now = t.now;
    t.people.exchange(&form, now).expect("a token").token
}

#[test]
fn a_client_allowed_with_a_passkey_comes_in_for_its_person() {
    let Some(mut t) = Trial::new("allowed") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (_, sari) = t.in_with(&mut phone);
    t.known("Agent", &[BACK]);
    let (now, last) = (t.now, t.last());
    let wants = t.wants(&sari);
    assert_eq!(wants.organisation, "PT Nusantara Sejahtera");
    assert_eq!(wants.person, "Sari Wulandari");
    assert_eq!(wants.name.as_deref(), Some("Agent"));
    assert_eq!(wants.host, "agent.example");
    assert!(!wants.changed);
    let hours = [8, 24, 7 * 24, 30 * 24].map(|h| now + h * HOUR);
    assert_eq!(wants.until, Until::Chosen(hours.into()));
    assert!(
        wants
            .denied
            .starts_with(&format!("{BACK}?error=access_denied"))
    );
    assert_eq!(t.last(), last, "nothing is recorded by looking");

    // Asked in another tab too, for longer: only one end is allowed.
    let month = Some(now + 30 * 24 * HOUR);
    let longer = t.asked(&sari, &wants.fingerprint, month).expect("asked");
    let code = t.allows(&sari, &phone);
    let changed = t.touched(&sari, &longer, &phone);
    assert_eq!(changed, Err(Refused::Changed));
    assert_eq!(t.last(), last + 1);
    let first = token(&mut t, &code);
    let who = t.people.agent(&first, Address::Organisation, now);
    let who = who.expect("comes in");
    assert_eq!((&who.person, who.until), (&sari, now + 8 * HOUR));

    // While its task lives it goes on with that one, and its end stands.
    t.now += HOUR;
    assert_eq!(t.wants(&sari).until, Until::Stands(now + 8 * HOUR));
    let code = t.allows(&sari, &phone);
    let again = token(&mut t, &code);
    assert_eq!(t.last(), last + 1, "nothing is recorded anew");
    let is = |t: &Trial, token: &str| t.people.agent(token, Address::Organisation, t.now);
    assert_eq!(is(&t, &again).as_ref(), Ok(&who));
    assert_eq!(is(&t, &first).as_ref(), Ok(&who));

    // Once it ended, the same client and agent, with another task.
    // A value is replaced from a later second on (FACT-10).
    std::thread::sleep(std::time::Duration::from_millis(1100));
    t.now = now + 8 * HOUR;
    let code = t.allows(&sari, &phone);
    let next = token(&mut t, &code);
    let next = is(&t, &next).expect("comes in");
    assert_eq!((next.client, next.agent), (who.client, who.agent));
    assert_ne!(next.task, who.task);
}

#[test]
fn a_client_not_known_or_returning_elsewhere_leads_nowhere() {
    let Some(mut t) = Trial::new("nowhere") else {
        return;
    };
    let (_, sari) = t.in_with(&mut Device::new(1, HERE));
    let nowhere = t.comes(&sari, &asks(BACK));
    assert_eq!(nowhere, Comes::Nowhere(crate::Wrong::Client));
    t.known("Agent", &[BACK]);
    let evil = asks("https://evil.example/back");
    assert_eq!(t.comes(&sari, &evil), Comes::Nowhere(crate::Wrong::Return));
    let plain = asks(BACK).replace("S256", "plain");
    let comes = t.comes(&sari, &plain);
    assert!(
        matches!(&comes, Comes::Back(_, to) if to.starts_with(BACK)),
        "{comes:?}"
    );
}

/// F-74, point 2.
#[test]
fn the_touch_is_for_what_was_shown_and_the_end_chosen() {
    let Some(mut t) = Trial::new("touch") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (login, sari) = t.in_with(&mut phone);
    let mut laptop = Device::new(2, HERE);
    t.adds(&phone, &mut laptop);
    t.known("Agent", &[BACK]);
    let (now, last) = (t.now, t.last());
    let shown = t.wants(&sari).fingerprint;
    let month = now + 30 * 24 * HOUR;
    for (shown, until) in [
        ("sha256:1", Some(month)),
        (&*shown, Some(month + 1)),
        (&shown, Some(now)),
        (&shown, None),
    ] {
        let asked = t.asked(&sari, shown, until);
        assert_eq!(asked, Err(Refused::Changed), "{until:?}");
    }
    // It calls itself otherwise now.
    t.known("Another", &[BACK]);
    assert_eq!(t.asked(&sari, &shown, Some(month)), Err(Refused::Changed));
    // Or may return elsewhere too, which one who never allowed it is not told.
    t.known("Agent", &[BACK, "https://agent.example/other"]);
    assert_eq!(t.asked(&sari, &shown, Some(month)), Err(Refused::Changed));
    t.known("Agent", &[BACK]);

    // Its token is to open another address than the one shown.
    let mcp = format!("{}&resource={HERE}/mcp", asks(BACK));
    let (people, mut with) = t.with();
    let asked = people.ask_to_allow(&mut with, (&sari, &mcp), (&shown, Some(month)), now);
    assert_eq!(asked, Err(Refused::Changed));

    // Its end came while the device was waited for.
    let short = t.asked(&sari, &shown, Some(now + 60)).expect("asked");
    t.now += 60;
    let late = t.touched(&sari, &short, &phone);
    assert_eq!(late, Err(Refused::Changed));
    // Answered once; and by a passkey of hers alone.
    let asked = t.asked(&sari, &shown, Some(month)).expect("asked");
    let other = t.touched(&sari, &asked, &Device::new(3, HERE));
    assert!(other.is_err(), "{other:?}");
    let twice = t.touched(&sari, &asked, &phone);
    assert_eq!(twice, Err(Refused::NotRecognised));

    // Asked before a passkey is revoked, it is answered no more (F-74, 4).
    let asked = t.asked(&sari, &shown, Some(month)).expect("asked");
    let mut held = t.people.passkeys(&sari).expect("read");
    held.truncate(1);
    let begun = t.people.begin_revoking((&login, held), (&sari, None), None);
    let revoked = t.touched(&sari, &asked, &laptop);
    assert_eq!(revoked, Err(Refused::NotRecognised));
    t.people.stay(&begun.expect("kept")).expect("stays");
    assert_eq!(t.last(), last);
    // And nobody else answers for her.
    let asked = t.asked(&sari, &shown, Some(month)).expect("asked");
    let budi = Id::parse(ENTITY).expect("an id");
    let of_other = t.touched(&budi, &asked, &phone);
    assert_eq!(of_other, Err(Refused::NotRecognised));
}

/// F-74, point 5, and the fingerprint of what was shown with it.
#[test]
fn a_client_that_returns_elsewhere_since_is_shown_so_until_allowed_anew() {
    let Some(mut t) = Trial::new("changed") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (_, sari) = t.in_with(&mut phone);
    t.known("Agent", &[BACK]);
    t.allows(&sari, &phone);
    let before = t.wants(&sari);
    t.known("Agent", &[BACK, "http://127.0.0.1/back"]);
    let since = t.wants(&sari);
    assert!(!before.changed && since.changed);
    assert_eq!(
        t.asked(&sari, &before.fingerprint, None),
        Err(Refused::Changed)
    );
    t.allows(&sari, &phone);
    assert!(!t.wants(&sari).changed);
}

/// One allowed, and broken off before anything was recorded.
fn broken_off(t: &mut Trial, login: &str, (identifier, key): (&str, &str)) -> Allowing {
    let new = || super::identifier().expect("one").as_str().to_owned();
    let of = Allowing {
        request_key: key.to_owned(),
        login: login.to_owned(),
        kernel: KERNEL.to_owned(),
        identifier: identifier.to_owned(),
        client: new(),
        agent: new(),
        name: Some("Agent".to_owned()),
        returns: "sha256:1".to_owned(),
        task: new(),
        until: t.now + 8 * HOUR,
    };
    let now = t.now;
    assert_eq!(t.people.logins.allow(&of, now), Ok(Allows::Waits));
    of
}

#[test]
fn an_allowing_broken_off_is_recorded_once_and_gives_no_code() {
    let Some(mut t) = Trial::new("broken-off") else {
        return;
    };
    let (login, sari) = t.in_with(&mut Device::new(1, HERE));
    let last = t.last();
    let of = broken_off(&mut t, &login, (CLIENT, KEY));
    t.people = people_at(&t.at);
    for _ in 0..2 {
        let (people, mut with) = t.with();
        people.catch_up(&mut with).expect("caught up");
        assert_eq!(t.last(), last + 1, "recorded once");
    }
    assert_eq!(t.people.logins.allowing(), Ok(vec![]));
    t.known("Agent", &[BACK]);
    assert_eq!(t.wants(&sari).until, Until::Stands(of.until));
}

/// What will never be recorded ends, and holds up nobody.
#[test]
fn an_allowing_that_cannot_be_recorded_is_let_go() {
    let Some(mut t) = Trial::new("let-go") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (login, sari) = t.in_with(&mut phone);
    t.known("Agent", &[BACK]);
    // Its key was used for something else: another client.
    broken_off(&mut t, &login, ("https://other.example/client", KEY));
    let settled = |t: &mut Trial| {
        let (people, mut with) = t.with();
        let _ = people.catch_up(&mut with);
        people.logins.allowing()
    };
    assert_eq!(settled(&mut t), Ok(vec![]));
    let last = t.last();
    broken_off(&mut t, &login, (CLIENT, KEY));
    assert_eq!(settled(&mut t), Ok(vec![]));
    assert_eq!(t.last(), last, "nor is it recorded");
    t.allows(&sari, &phone);
    assert_eq!(t.last(), last + 1);
}

/// The store of logins set back to before a client was allowed: the kernel
/// knows it, and refuses it a second time, in the words of its rule.
#[test]
fn what_the_write_gate_refuses_is_told_and_forgotten() {
    let Some(mut t) = Trial::new("allowing-refused") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (_, sari) = t.in_with(&mut phone);
    let (elsewhere, file) = (t.at.join("elsewhere"), t.at.join("logins.sqlite"));
    std::fs::create_dir(&elsewhere).expect("a folder");
    let kept = elsewhere.join("kept");
    t.people = people_at(&elsewhere);
    std::fs::copy(&file, &kept).expect("copied");
    t.people = people_at(&t.at);
    t.known("Agent", &[BACK]);
    t.allows(&sari, &phone);
    t.people = people_at(&elsewhere);
    std::fs::copy(&kept, &file).expect("set back");
    t.people = people_at(&t.at);
    t.known("Agent", &[BACK]);

    let wants = t.wants(&sari);
    let until = Some(t.now + HOUR);
    let asked = t.asked(&sari, &wants.fingerprint, until).expect("asked");
    let refused = t.touched(&sari, &asked, &phone);
    let Ok(Allowed::Refused(Answer::Rejected(why))) = &refused else {
        panic!("{refused:?}")
    };
    assert!(format!("{why:?}").contains("client_known_once"), "{why:?}");
    assert_eq!(t.people.logins.allowing(), Ok(vec![]));
}

#[test]
fn an_address_with_a_code_is_not_printed() {
    let to = format!("{:?}", Allowed::To("https://a.example?code=c".into()));
    assert_eq!(to, "To(..)");
}
