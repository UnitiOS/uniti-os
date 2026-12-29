//! Who comes with a token, for a client made up here.

use identity_clients::Error;
use identity_logins::{Allowing, Allows, Bound};

use super::*;
use crate::agents::{Agent, NotGiven};

const HOUR: i64 = 60 * 60;
pub const CLIENT: &str = "https://agent.example/client";

impl Trial {
    /// Sari, in with her phone; her login, and herself.
    pub fn in_with(&mut self, phone: &mut Device) -> (String, Id) {
        let (now, secret) = (self.now, self.invitation.clone());
        let (people, mut with) = self.with();
        let asked = people.invited(&mut with, &secret, now).expect("asked");
        let made = phone.make(&asked.ask);
        let session = people.register(&mut with, (&asked.question, &made), now);
        let sari = people.recognise(&session.expect("in"), now).expect("known");
        (people.own(&sari.person).expect("a login"), sari.person)
    }

    /// A client Sari allowed for eight hours, and its token for an address.
    fn allowed(&mut self, login: &str, address: Address) -> (Allowing, String) {
        let now = self.now;
        let new = || identifier().expect("one").as_str().to_owned();
        let of = Allowing {
            request_key: new(),
            login: login.to_owned(),
            kernel: KERNEL.to_owned(),
            identifier: CLIENT.to_owned(),
            client: new(),
            agent: new(),
            name: Some("Agent".to_owned()),
            returns: String::new(),
            task: new(),
            until: now + 8 * HOUR,
        };
        let bound = Bound {
            address: self.people.server.address(address),
            back: String::new(),
            challenge: String::new(),
        };
        let logins = &mut self.people.logins;
        assert_eq!(logins.allow(&of, now), Ok(Allows::Waits));
        logins.allowed(&of.request_key, now).expect("allowed");
        let code = logins.give(KERNEL, &of.task, &bound, now);
        let may = |_: &_| Ok::<(), ()>(());
        let shown = logins.exchange(&code.expect("a code"), now, may);
        let Ok(identity_logins::Shown::Token(token)) = shown else {
            panic!("a token")
        };
        (of, token.token)
    }
}

#[test]
fn a_token_says_whose_agent_comes_and_for_which_task() {
    let Some(mut t) = Trial::new("token") else {
        return;
    };
    let (login, sari) = t.in_with(&mut Device::new(1, HERE));
    let (of, token) = t.allowed(&login, Address::Mcp);
    let id = |s: &str| Id::parse(s).expect("an id");
    let who = Agent {
        client: id(&of.client),
        agent: id(&of.agent),
        person: sari,
        login,
        task: id(&of.task),
        until: of.until,
    };
    let of_mcp = |at| t.people.agent(&token, Address::Mcp, at);
    assert_eq!(of_mcp(t.now).as_ref(), Ok(&who));
    assert_eq!(of_mcp(of.until - 1).as_ref(), Ok(&who));
    // Its task ended; its other address; no token; and it is no session.
    let none = Err(Refused::NotRecognised);
    assert_eq!(of_mcp(of.until), none);
    let other = t.people.agent(&token, Address::Organisation, t.now);
    assert_eq!(other, none);
    assert_eq!(t.people.agent("", Address::Mcp, t.now), none);
    let now = t.now;
    let session = t.people.recognise(&token, now);
    assert_eq!(session, Err(Refused::NotRecognised));
    // Opened again: known as before.
    t.people = people_at(&t.at);
    assert_eq!(t.people.agent(&token, Address::Mcp, now), Ok(who));
}

/// RFC 7636's own values, of its appendix B.
pub const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
pub const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

/// F-79, point 6: whoever may not have it ends nothing, before it is used
/// and after; who may, and shows it again, ends the token of the first time.
#[test]
fn a_code_is_exchanged_once_by_the_client_it_was_given_for() {
    let Some(mut t) = Trial::new("exchanged") else {
        return;
    };
    let (login, _) = t.in_with(&mut Device::new(1, HERE));
    let (of, _) = t.allowed(&login, Address::Mcp);
    let (now, back) = (t.now, format!("{CLIENT}/back"));
    let bound = Bound {
        address: t.people.server.address(Address::Mcp),
        back: back.clone(),
        challenge: CHALLENGE.into(),
    };
    let code = t.people.logins.give(KERNEL, &of.task, &bound, now);
    let code = code.expect("a code");
    let form = |client: &str, verifier: &str| {
        format!(
            "grant_type=authorization_code&code={code}&client_id={client}\
             &redirect_uri={back}&code_verifier={verifier}"
        )
    };
    let good = form(CLIENT, VERIFIER);
    let may_not = NotGiven::Told(Error::InvalidGrant);
    let others = [
        form("https://evil.example/client", VERIFIER),
        form(CLIENT, CHALLENGE),
        good.replace(&code, "another"),
    ];
    let tried = |t: &mut Trial| {
        for other in &others {
            assert_eq!(t.people.exchange(other, now), Err(may_not), "{other}");
        }
    };
    tried(&mut t);
    let wrong = t.people.exchange("grant_type=password", now);
    assert_eq!(wrong, Err(NotGiven::Told(Error::UnsupportedGrantType)));
    let token = t.people.exchange(&good, now).expect("a token");
    assert_eq!(token.lives, 8 * HOUR);
    tried(&mut t);
    let comes = |t: &Trial| t.people.agent(&token.token, Address::Mcp, now).is_ok();
    assert!(comes(&t));
    assert_eq!(t.people.exchange(&good, now), Err(may_not));
    assert!(!comes(&t));
}

#[test]
fn what_lets_one_in_is_not_printed() {
    let Some(mut t) = Trial::new("printed") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    t.in_with(&mut phone);
    let session = t.logs_in(&phone).expect("in");
    let later = t.now + 20 * 60;
    let known = t.people.recognise(&session, later).expect("known");
    let value = known.renewed.clone().expect("a new value");
    assert!(!format!("{known:?}").contains(&value));
    let done = Done {
        answer: Answer::NotTried,
        invitation: Some(value.clone()),
        partly: false,
    };
    assert!(!format!("{done:?}").contains(&value));
}

/// The organisation's own address, and a session, which is no token.
#[test]
fn a_token_of_the_organisation_opens_no_mcp() {
    let Some(mut t) = Trial::new("organisation") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (login, _) = t.in_with(&mut phone);
    let (_, token) = t.allowed(&login, Address::Organisation);
    let session = t.logs_in(&phone).expect("in");
    let agent = |token: &str, at| t.people.agent(token, at, t.now);
    assert!(agent(&token, Address::Organisation).is_ok());
    let none = Err(Refused::NotRecognised);
    assert_eq!(agent(&token, Address::Mcp), none);
    assert_eq!(agent(&session, Address::Organisation), none);
}

/// Whoever held her passkey leaves no agent behind (F-74, point 4).
#[test]
fn an_agent_comes_no_more_once_a_passkey_is_being_revoked() {
    let Some(mut t) = Trial::new("disconnected") else {
        return;
    };
    let mut phone = Device::new(1, HERE);
    let (login, sari) = t.in_with(&mut phone);
    t.adds(&phone, &mut Device::new(2, HERE));
    let (_, token) = t.allowed(&login, Address::Mcp);
    let comes = |t: &Trial| t.people.agent(&token, Address::Mcp, t.now);
    assert!(comes(&t).is_ok());

    let mut held = t.people.passkeys(&sari).expect("read");
    held.truncate(1);
    let by = (&sari, None);
    let begun = t.people.begin_revoking((&login, held.clone()), by, None);
    // Before anything is recorded; and as before where it is refused.
    assert_eq!(comes(&t), Err(Refused::NotRecognised));
    t.people.stay(&begun.expect("kept")).expect("stays");
    assert!(comes(&t).is_ok());

    let begun = t.people.begin_revoking((&login, held), by, None);
    begun.expect("kept");
    let (people, mut with) = t.with();
    people.catch_up(&mut with).expect("recorded");
    assert_eq!(comes(&t), Err(Refused::NotRecognised));
}

/// A client is told to come with its document only where one is known.
#[test]
fn a_client_known_in_advance_is_told_of() {
    let Some(mut t) = Trial::new("known") else {
        return;
    };
    let told = |t: &Trial| {
        let server = t.people.published().server;
        server
            .get("client_id_metadata_document_supported")
            .is_some()
    };
    assert!(!told(&t));
    let of = |id: &str| format!(r#"{{"client_id": "{id}", "redirect_uris": ["{id}/back"]}}"#);
    let other = t.people.knows(CLIENT, &of("https://evil.example/client"));
    assert!(other.is_err() && !told(&t));
    assert_eq!(t.people.knows(CLIENT, &of(CLIENT)), Ok(()));
    assert!(told(&t));
}
