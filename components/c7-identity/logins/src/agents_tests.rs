use std::path::PathBuf;

use crate::agents::CODE;
use crate::tests::{logins, passkey};
use crate::*;

const CLAUDE: &str = "https://claude.example/client";
const HERE: &str = "https://nusantara.example";
const MCP: &str = "https://nusantara.example/mcp";
const TASK: i64 = 8 * HOUR;

fn allowing(login: &str, n: &str, new: bool, until: i64) -> Allowing {
    Allowing {
        request_key: format!("key {n}"),
        login: login.into(),
        kernel: "main".into(),
        identifier: CLAUDE.into(),
        client: "client 1".into(),
        agent: "agent 1".into(),
        name: new.then(|| "Claude".into()),
        returns: "sha256:1".into(),
        task: format!("task {n}"),
        until,
    }
}

fn bound(address: &str) -> Bound {
    Bound {
        address: address.into(),
        back: "https://claude.example/back".into(),
        challenge: "a challenge".into(),
    }
}

/// Sari allowed Claude at 0.
fn allowed(name: &str) -> (Logins, String) {
    let (mut l, sari) = logins(name);
    l.allow(&allowing(&sari, "1", true, TASK)).expect("kept");
    l.allowed("key 1", 0).expect("recorded");
    (l, sari)
}

fn token(l: &mut Logins, task: &str, address: &str, now: i64) -> String {
    let code = l.give("main", task, &bound(address), now).expect("a code");
    let token = l.exchange(&code, now).expect("read").expect("a token");
    token.token
}

fn opens(l: &Logins, token: &str, now: i64) -> bool {
    let who = l.agent(token, ("main", HERE), now).expect("read");
    who.is_some()
}

#[test]
fn a_token_says_who_comes_until_its_task_ends_at_its_address_alone() {
    let (mut l, sari) = allowed("token");
    let code = l.give("main", "task 1", &bound(HERE), 10).expect("a code");
    let given = l.exchange(&code, 20).expect("read").expect("a token");
    assert_eq!(given.lives, TASK - 20);
    let token = given.token;
    let who = Agent {
        client: "client 1".into(),
        agent: "agent 1".into(),
        person: "sari".into(),
        login: sari,
        task: "task 1".into(),
        until: TASK,
    };
    let at = |of, now| l.agent(&token, of, now).expect("read");
    assert_eq!(at(("main", HERE), 20), Some(who.clone()));
    assert_eq!(at(("main", HERE), TASK - 1), Some(who));
    // The end is the first second it opens nothing, as at both gates.
    assert_eq!(at(("main", HERE), TASK), None);
    assert_eq!(at(("main", HERE), TASK + 1), None);
    for other in [
        MCP,
        "https://other.example",
        "",
        "https://nusantara.example/",
    ] {
        assert_eq!(at(("main", other), 20), None, "{other}");
    }
    assert_eq!(at(("test", HERE), 20), None);
    assert_eq!(l.agent("another", ("main", HERE), 20), Ok(None));
    assert_eq!(l.agent(&code, ("main", HERE), 20), Ok(None), "a code");
}

#[test]
fn a_token_opens_no_session_and_a_session_no_agents_door() {
    let (mut l, sari) = allowed("apart");
    let token = token(&mut l, "task 1", HERE, 0);
    let session = l.begin(&sari, 0).expect("a session");
    assert_eq!(l.session(&token, 1), Ok(None));
    assert!(!opens(&l, &session, 1));
    assert!(opens(&l, &token, 1) && l.session(&session, 1).expect("read").is_some());
}

#[test]
fn a_token_waits_while_the_clock_is_far_behind() {
    let (mut l, sari) = logins("behind");
    let now = 50 * 365 * 24 * HOUR;
    let of = allowing(&sari, "1", true, now + TASK);
    l.allow(&of).expect("kept");
    l.allowed("key 1", now).expect("recorded");
    let token = token(&mut l, "task 1", HERE, now);
    assert!(!opens(&l, &token, 0), "a server that starts in 1970");
    assert!(!opens(&l, &token, now - TASK));
    assert!(opens(&l, &token, now - TASK + 1) && opens(&l, &token, now));
}

#[test]
fn a_code_opens_for_sixty_seconds_and_for_what_it_was_given() {
    let (mut l, _) = allowed("code");
    let of = bound(MCP);
    let code = l.give("main", "task 1", &of, 100).expect("a code");
    let given = Some(Code {
        identifier: CLAUDE.into(),
        bound: of.clone(),
    });
    assert_eq!(l.code(&code, 100 + CODE - 1), Ok(given));
    for late in [100 + CODE, 100 - CODE] {
        assert_eq!(l.code(&code, late), Ok(None));
        assert_eq!(l.exchange(&code, late), Ok(None));
    }
    assert_eq!(l.code("another", 100), Ok(None));
    let given = l.exchange(&code, 100 + CODE - 1).expect("read");
    let token = given.expect("the last second").token;
    assert!(l.agent(&token, ("main", MCP), 160).expect("read").is_some());
    assert!(!opens(&l, &token, 160), "given for the other address");

    // No code outlives its task, nor is given for one that ended.
    let code = l.give("main", "task 1", &of, TASK - 1).expect("a code");
    assert_eq!(l.code(&code, TASK), Ok(None));
    assert_eq!(l.exchange(&code, TASK), Ok(None));
    assert!(l.give("main", "task 1", &of, TASK).is_err());
    assert!(l.give("main", "no task", &of, 0).is_err());
    assert!(l.give("test", "task 1", &of, 0).is_err());
}

#[test]
fn a_code_shown_twice_ends_the_token_given_for_it_and_no_other() {
    let (mut l, _) = allowed("twice");
    let before = token(&mut l, "task 1", HERE, 0);
    let code = l.give("main", "task 1", &bound(HERE), 0).expect("a code");
    let first = l.exchange(&code, 1).expect("read").expect("a token").token;
    assert!(opens(&l, &first, 1));
    // Looked at, it ends nothing: who shows it is not known to be who may.
    assert!(l.code(&code, 2).expect("read").is_some());
    assert!(opens(&l, &first, 2));
    for _ in 0..2 {
        assert_eq!(l.exchange(&code, 2), Ok(None));
        assert!(!opens(&l, &first, 2));
    }
    assert!(opens(&l, &before, 2));
}

#[test]
fn allowed_again_the_client_goes_on_with_its_task() {
    let (mut l, sari) = logins("allowed-again");
    let claude = |l: &Logins, now| l.task(&sari, ("main", CLAUDE), now).expect("read");
    let of = allowing(&sari, "1", true, TASK);
    assert_eq!(l.client("main", CLAUDE), Ok(None));
    l.allow(&of).expect("kept");
    // Not known to be recorded: neither a client nor a task yet.
    assert_eq!(l.allowing(), Ok(vec![of]));
    assert_eq!((l.client("main", CLAUDE), claude(&l, 0)), (Ok(None), None));
    for _ in 0..2 {
        l.allowed("key 1", 0).expect("recorded");
    }
    assert_eq!(l.allowing(), Ok(vec![]));
    let known = Client {
        client: "client 1".into(),
        agent: "agent 1".into(),
        returns: "sha256:1".into(),
    };
    assert_eq!(l.client("main", CLAUDE), Ok(Some(known.clone())));
    assert_eq!(l.client("test", CLAUDE), Ok(None));
    let lives = Task {
        task: "task 1".into(),
        until: TASK,
    };
    assert_eq!(claude(&l, TASK - 1), Some(lives));
    assert_eq!(claude(&l, TASK), None);
    // Another person has none of it, though the client is the same.
    let budi = l.login("main", "budi").expect("a login");
    assert_eq!(l.task(&budi, ("main", CLAUDE), 1), Ok(None));

    let ended = token(&mut l, "task 1", HERE, 0);
    let mut next = allowing(&sari, "2", false, 3 * TASK);
    next.returns = "sha256:2".into();
    l.allow(&next).expect("kept");
    l.allowed("key 2", TASK).expect("recorded");
    assert_eq!(claude(&l, TASK).map(|t| t.task), Some("task 2".into()));
    let now_known = l.client("main", CLAUDE).expect("read").expect("known");
    assert_eq!(now_known.returns, "sha256:2");
    let left = "SELECT (SELECT count(*) FROM task), (SELECT count(*) FROM token)";
    let left = l.0.query_row(left, [], |r| Ok((r.get(0)?, r.get(1)?)));
    assert_eq!(left, Ok((1, 0)), "nothing is kept of what ended");
    assert!(!opens(&l, &ended, 1));

    // Refused, it never was.
    l.allow(&allowing(&sari, "3", false, 3 * TASK))
        .expect("kept");
    l.not_allowed("key 3").expect("forgotten");
    l.allowed("key 3", TASK).expect("asked");
    assert_eq!(claude(&l, TASK).map(|t| t.task), Some("task 2".into()));
}

#[test]
fn a_client_is_one_entity_with_one_agent() {
    let (mut l, sari) = allowed("one");
    let mut wrong = Vec::new();
    wrong.push(allowing(&sari, "again as new", true, TASK));
    for (client, agent) in [("client 2", "agent 1"), ("client 1", "agent 2")] {
        let mut of = allowing(&sari, &format!("{client} {agent}"), false, TASK);
        (of.client, of.agent) = (client.into(), agent.into());
        wrong.push(of);
    }
    let mut other = allowing(&sari, "another's entity", true, TASK);
    other.identifier = "https://other.example/client".into();
    wrong.push(other);
    for of in wrong {
        l.allow(&of).expect("kept");
        assert!(l.allowed(&of.request_key, 0).is_err(), "{of:?}");
        assert_eq!(l.allowing(), Ok(vec![of.clone()]), "it waits as it was");
        l.not_allowed(&of.request_key).expect("forgotten");
    }
    let tasks = l.0.query_row("SELECT count(*) FROM task", [], |r| r.get(0));
    assert_eq!(tasks, Ok(1));
    // Nor is one allowed by nobody.
    assert!(l.allow(&allowing("nobody", "5", false, TASK)).is_err());
}

#[test]
fn a_passkey_revoked_ends_what_every_agent_of_its_login_holds() {
    let (mut l, sari) = allowed("agents-end");
    let budi = l.login("main", "budi").expect("a login");
    l.allow(&allowing(&budi, "2", false, TASK)).expect("kept");
    l.allowed("key 2", 0).expect("recorded");
    let of_budi = token(&mut l, "task 2", HERE, 0);
    let mut revoking = Vec::new();
    for n in ["1", "2"] {
        l.wait(&passkey(&sari, n, None)).expect("kept");
        l.live(&format!("handle {n}")).expect("live");
        revoking.push(Revoking {
            handle: format!("handle {n}"),
            login: sari.clone(),
            entity: format!("entity {n}"),
            request_key: format!("revoking {n}"),
            actor: "sari".into(),
            reason: None,
            invitation: None,
        });
    }
    let held = token(&mut l, "task 1", HERE, 0);
    let code = l.give("main", "task 1", &bound(HERE), 0).expect("a code");
    let code_opens = |l: &Logins| l.code(&code, 1).expect("read").is_some();

    // Closed from the confirmation; open again once neither is revoked.
    l.revoke(&revoking).expect("kept");
    assert!(!opens(&l, &held, 1) && !code_opens(&l));
    assert_eq!(l.exchange(&code, 1), Ok(None));
    l.stays("handle 1").expect("refused");
    assert!(!opens(&l, &held, 1) && !code_opens(&l), "the other waits");
    l.stays("handle 2").expect("refused");
    assert!(opens(&l, &held, 1) && code_opens(&l));

    l.revoke(&revoking[..1]).expect("kept");
    let since = token(&mut l, "task 1", HERE, 1);
    l.revoked("handle 1").expect("carried out");
    assert!(!opens(&l, &held, 1) && !code_opens(&l));
    assert_eq!(l.exchange(&code, 1), Ok(None));
    assert!(opens(&l, &since, 1), "given since, for the other passkey");
    assert!(opens(&l, &of_budi, 1), "another's is untouched");
    // The task stays until its time.
    let task = l.task(&sari, ("main", CLAUDE), 1).expect("read");
    assert_eq!(task.map(|t| t.task), Some("task 1".into()));
}

#[test]
fn what_an_agent_holds_is_not_in_the_file() {
    let (mut l, _) = allowed("secrets");
    let code = l.give("main", "task 1", &bound(HERE), 0).expect("a code");
    let token = l.exchange(&code, 0).expect("read").expect("a token").token;
    assert_eq!((code.len(), token.len()), (64, 64), "256 bits");
    l.0.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .expect("written");
    let file = l.0.path().expect("a file").to_owned();
    let all = std::fs::read(file).expect("read");
    let has = |what: &str| all.windows(what.len()).any(|w| w == what.as_bytes());
    assert!(has(&fingerprint(&token)) && has(&fingerprint(&code)));
    assert!(!has(&token) && !has(&code));
}

/// A folder with a file of form 4.
fn before(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("uniti-logins-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).expect("a folder");
    let db = Connection::open(at.join("logins.sqlite")).expect("a file");
    db.execute_batch(include_str!("../tests/form-4.sql"))
        .expect("form 4");
    at
}

fn form(at: &std::path::Path) -> (i64, i64) {
    let db = Connection::open(at.join("logins.sqlite")).expect("a file");
    let tables = "SELECT count(*) FROM sqlite_schema WHERE type = 'table'";
    let tables = db.query_row(tables, [], |r| r.get(0)).expect("read");
    let form = db.pragma_query_value(None, "user_version", |r| r.get(0));
    (form.expect("read"), tables)
}

#[test]
fn a_file_of_before_agents_is_brought_over_whole() {
    let at = before("form-4");
    assert_eq!(form(&at), (4, 7));
    // Something in the way of the last table: it stays as it was.
    let db = Connection::open(at.join("logins.sqlite")).expect("a file");
    db.execute_batch("CREATE INDEX token ON login (failures)")
        .expect("made");
    assert!(Logins::open(&at).is_err());
    assert_eq!(form(&at), (4, 7));
    db.execute_batch("DROP INDEX token").expect("gone");
    drop(db);

    for _ in 0..2 {
        let mut l = Logins::open(&at).expect("open");
        assert_eq!(form(&at), (5, 12));
        let sari = l.login_of("main", "sari").expect("read").expect("mapped");
        let held = l.held(&sari).expect("read").into_iter();
        let held: Vec<String> = held.map(|h| h.handle).collect();
        assert_eq!(held, ["handle 1"]);
        let revoking = l.revoking().expect("read");
        assert_eq!(revoking.len(), 1);
        assert_eq!(revoking[0].reason.as_deref(), Some("lost"));
        assert_eq!(l.waiting().expect("read").len(), 1);
        assert_eq!(l.key("owner 1", "credential 1"), Ok(Some("{}".into())));
        let budi = l.login_of("main", "budi").expect("read").expect("mapped");
        let invited = l.invited("made up: invitation 2", 1000).expect("read");
        assert_eq!(invited.map(|i| i.login), Some(budi));
        assert_eq!(l.invited("made up: invitation 1", 1000), Ok(None), "used");
        for value in ["", ", before"] {
            let value = format!("made up: the session of sari{value}");
            let session = l.session(&value, 1900 + MINUTE - 1).expect("read");
            assert_eq!(session.map(|s| s.login), Some(sari.clone()), "{value}");
        }
    }
    // And agents come in.
    let mut l = Logins::open(&at).expect("open");
    let sari = l.login_of("main", "sari").expect("read").expect("mapped");
    l.allow(&allowing(&sari, "1", true, TASK)).expect("kept");
    l.allowed("key 1", 0).expect("recorded");
    let token = token(&mut l, "task 1", HERE, 0);
    assert!(opens(&l, &token, 1));
}
