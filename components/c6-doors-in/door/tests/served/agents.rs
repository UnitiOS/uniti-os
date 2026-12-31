//! **Agents at `/mcp`** (F-73, F-79, F-83, F-84): who is let in, how MCP is
//! spoken over the network, and the limits. The musts of its shape alone are
//! tested beside it (`shape/src/mcp/tests.rs`); all are in `MCP.md`.

use super::*;

/// The trial with agents let in, one client known, and Sari logged in.
pub(super) fn with_sari(name: &str) -> Option<(Desk, &'static Faults)> {
    with_sari_and(name, |_, _| {})
}

/// The same, after something was done before it was served.
pub(super) fn with_sari_and(
    name: &str,
    first: impl FnOnce(&mut Opened<'static>, (&kernel::Id, i64)),
) -> Option<(Desk, &'static Faults)> {
    Some(with_sari_of(documents()?, name, first))
}

/// The same, with these modules.
pub(super) fn with_sari_of(
    documents: Vec<String>,
    name: &str,
    first: impl FnOnce(&mut Opened<'static>, (&kernel::Id, i64)),
) -> (Desk, &'static Faults) {
    let serve = (start::trial_with_agents as Serve, documents);
    let begun = began_by(serve, name, |opened, founder| {
        let document = format!(
            r#"{{"client_id": "{AGENT}", "client_name": "C", "redirect_uris": ["{BACK}"]}}"#
        );
        let known = identity::start::knows(&mut opened.people, AGENT, &document);
        assert_eq!(known, Ok(()));
        first(opened, founder);
    });
    let (to, invitation, faults) = begun;
    let (phone, session) = joined(to, &invitation);
    (Desk { to, phone, session }, faults)
}

/// A person allows the client, and it is given a token: for `/mcp`, or for
/// the organisation's address.
pub(super) fn token_of(of: &Desk, address: &str) -> String {
    // What an allowing says of the client is replaced from a later second on
    // (FACT-10).
    std::thread::sleep(Duration::from_millis(1100));
    let resource = format!("http%3A%2F%2Flocalhost%3A{}{address}", of.to.port());
    let asks = format!("{}&resource={resource}", asks(BACK));
    let (_, told) = of.say("/authorize/show", &format!(r#"{{"asks": "{asks}"}}"#));
    let shown = at(&told, &["shown"]);
    // The end that stands is not chosen again.
    let until = match told.get("stands") {
        Some(_) => "",
        None => at(&told, &["ends", "0"]),
    };
    let body = format!(r#"{{"asks": "{asks}", "shown": "{shown}", "until": "{until}"}}"#);
    let (status, question) = of.say("/authorize/ask", &body);
    assert_eq!(status, 200, "{question:?}");
    let touch = answered(&question, &of.phone.show(at(&question, &["ask"])));
    let (_, told) = of.say("/authorize/answer", &touch);
    let code = at(&told, &["to"]).split("code=").nth(1);
    let code = code.and_then(|c| c.split('&').next()).expect("a code");
    let form = format!(
        "grant_type=authorization_code&code={code}&client_id={AGENT}\
         &redirect_uri={BACK}&code_verifier={VERIFIER}&resource={resource}"
    );
    let (status, _, body) = posts(of.to, &form, FORM);
    assert_eq!(status, 200, "{body}");
    let token = body.split('"').nth(3).expect("a token");
    token.to_owned()
}

fn by(
    to: SocketAddr,
    (method, path): (&str, &str),
    more: &str,
    body: &str,
) -> (u16, String, String) {
    let head = format!(
        "{method} {path} HTTP/1.1\r\nhost: localhost:{}\r\ncontent-type: application/json\r\n\
         content-length: {}\r\nconnection: close\r\n{more}\r\n{body}",
        to.port(),
        body.len()
    );
    send(to, &head)
}

/// An agent's client, that says of itself what `more` says.
fn agent(to: SocketAddr, more: &str, body: &str) -> (u16, String, String) {
    by(to, ("POST", "/mcp"), more, body)
}

pub(super) fn shows(token: &str) -> String {
    format!("authorization: Bearer {token}\r\n")
}

const WAS: &str = "mcp-protocol-version: 2025-11-25\r\n";

/// One request of the revision before, by whoever shows this token.
fn asks_was(to: SocketAddr, token: &str, method: &str, params: &str) -> (u16, String, String) {
    let body = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":{{{params}}}}}"#);
    agent(to, &format!("{WAS}{}", shows(token)), &body)
}

/// And one of the newest, that says all of itself.
pub(super) fn asks_now(
    to: SocketAddr,
    token: &str,
    method: &str,
    name: &str,
) -> (u16, String, String) {
    let (named, says) = match name {
        "" => Default::default(),
        name => (
            format!("Mcp-Name: {name}\r\n"),
            format!(r#""name":"{name}","#),
        ),
    };
    let head = format!(
        "{}Mcp-Protocol-Version: 2026-07-28\r\nMCP-METHOD: {method}\r\n{named}",
        shows(token)
    );
    let body = format!(
        r#"{{"jsonrpc":"2.0","id":"n","method":"{method}","params":{{{says}"_meta":{{
            "io.modelcontextprotocol/protocolVersion":"2026-07-28",
            "io.modelcontextprotocol/clientCapabilities":{{}}}}}}}}"#
    );
    agent(to, &head, &body)
}

const PONG: &str = r#"{"jsonrpc":"2.0","id":1,"result":{}}"#;
const PING: &str = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;

#[test]
fn an_agent_comes_in_with_its_own_token_and_nothing_else() {
    let Some((sari, _)) = with_sari("mcp") else {
        return;
    };
    let (to, port) = (sari.to, sari.to.port());

    // With no token it is told where to log in; and no session is one.
    let place = format!(
        r#"www-authenticate: Bearer resource_metadata="http://localhost:{port}/.well-known/oauth-protected-resource/mcp", scope="uniti""#
    );
    let cookie = format!("cookie: uniti_{port}={}\r\n", sari.session);
    for more in [
        "",
        "authorization: Basic YTpi\r\n",
        "authorization: Bearer \r\n",
        &cookie,
    ] {
        let (status, head, body) = agent(to, &format!("{WAS}{more}"), PING);
        assert_eq!(status, 401, "{more}");
        assert!(head.contains(&format!("{place}\r\n")), "{more}: {head}");
        assert!(body.contains(r#""code":"not_recognised""#), "{body}");
        assert!(!head.contains("set-cookie"), "{head}");
    }

    // Its own opens, whoever's browser it is sent from.
    let token = token_of(&sari, "/mcp");
    let pings = |more: &str| agent(to, &format!("{WAS}{more}"), PING);
    let comes_in = |token: &str| {
        let (status, _, told) = pings(&shows(token));
        assert_eq!((status, &*told), (200, PONG));
    };
    comes_in(&token);
    let budi = budi_too(&sari);
    let his = token_of(&budi, "/mcp");
    comes_in(&his);
    let theirs = format!(
        "{}cookie: uniti_{port}={}\r\norigin: http://localhost:{port}\r\n",
        shows(&token),
        budi.session
    );
    let (status, head, _) = pings(&theirs);
    assert_eq!(status, 200);
    assert!(!head.contains("set-cookie"), "{head}");

    // Every other is refused in the same words: which it was is not told.
    let refused = |token: &str| {
        let (status, head, body) = pings(&shows(token));
        let said = head.contains(&format!("{place}, error=\"invalid_token\"\r\n"));
        assert!(status == 401 && said, "{head}");
        body
    };
    let unknown = refused("nobodys");
    let elsewhere = token_of(&sari, "");
    assert_eq!(refused(&elsewhere), unknown, "for another address");
    assert_eq!(refused(&format!("{token}x")), unknown);
    for path in ["/api/page", RECORD, "/passkeys/list"] {
        let (status, _, _) = by(to, ("POST", path), &shows(&token), "{}");
        assert_eq!(status, 401, "{path} is not for it");
    }
    let twice = format!("{}{}", shows(&token), shows("nobodys"));
    assert_eq!(pings(&twice).0, 400, "which is meant is not guessed");
    let within = format!("/mcp?access_token={token}");
    let (status, _, _) = by(to, ("POST", &within), WAS, PING);
    assert_eq!(status, 401, "never in the address");

    // Its person revokes the passkey they allowed it with, or its time ends:
    // from then on, though it was let in a moment before.
    let act = budi.to_revoke(45, &budi.passkeys()[0]);
    let (_, done) = budi.confirms(&act);
    assert_eq!(at(&done, &["outcome"]), "recorded", "{done:?}");
    assert_eq!(refused(&his), unknown, "revoked");
    comes_in(&token);
    in_logins("mcp", "UPDATE task SET until = until - 30 * 24 * 3600");
    assert_eq!(refused(&token), unknown, "ended");
}

/// Until it is said otherwise, `/mcp` is as any door that is not there.
#[test]
fn a_trial_as_the_program_serves_it_lets_no_agent_in() {
    let Some((to, _)) = served("no-agents") else {
        return;
    };
    for method in ["POST", "GET"] {
        let told = |path| {
            let (status, _, body) = by(to, (method, path), &shows("any"), "{}");
            (status, body)
        };
        assert_eq!(told("/mcp"), told("/nowhere"));
        assert_eq!(told("/mcp").0, 400);
    }
}

/// The log is what this process writes, so it is run as one of its own.
#[test]
fn nothing_an_agent_sends_is_in_the_log() {
    const NAME: &str = "agents::nothing_an_agent_sends_is_in_the_log";
    if std::env::var_os("UNITI_SAYS_IT").is_none() {
        let this = std::env::current_exe().expect("this test");
        let mut run = std::process::Command::new(this);
        let run = run.args(["--exact", NAME, "--nocapture"]);
        let run = run.env("UNITI_SAYS_IT", "1").output().expect("run");
        let log = String::from_utf8_lossy(&run.stderr);
        assert!(run.status.success(), "{log}");
        let told = String::from_utf8_lossy(&run.stdout);
        let token = told
            .split_once("its token: ")
            .and_then(|(_, t)| t.lines().next());
        let Some(token) = token else {
            assert!(std::env::var_os("UNITI_CORPUS").is_none(), "{told}");
            return;
        };
        assert!(log.contains("uniti: request"), "the log was read: {log}");
        for sent in [token, "zanzibar"] {
            assert!(!log.contains(sent), "{log}");
        }
        return;
    }
    let Some((sari, faults)) = with_sari("said") else {
        return;
    };
    let to = sari.to;
    let token = token_of(&sari, "/mcp");
    println!("its token: {token}");
    let call = r#"{"jsonrpc":"2.0","id":"zanzibar","method":"tools/call","params":{
        "name":"zanzibar","arguments":{"zanzibar":"zanzibar"}}}"#;
    let method = PING.replace("ping", "zanzibar");
    let path = ("POST", "/mcp?zanzibar=zanzibar");
    for of in [&*token, "zanzibar"] {
        let more = format!(
            "{WAS}{}user-agent: zanzibar\r\nzanzibar: zanzibar\r\n",
            shows(of)
        );
        for body in [call, &method, r#"{"zanzibar": "zanzibar"}"#, "zanzibar", ""] {
            by(to, path, &more, body);
        }
        // And of tools that are there, wherever it stands.
        for (name, given) in [
            (
                "search",
                r#""concept":"demo/boat-hire/Boat","text":"zanzibar""#,
            ),
            ("search", r#""concept":"zanzibar","text":"zanzibar""#),
            ("find-tools", r#""words":"zanzibar""#),
            ("read", r#""address":"zanzibar","what":"zanzibar""#),
            ("demo_boat-hire_Boat-list", r#""properties":["zanzibar"]"#),
            ("demo_boat-hire_Boat-list", r#""after":"zanzibar""#),
            ("propose", r#""address":"zanzibar","with":{}"#),
            (
                "propose",
                r#""address":"demo/boat-hire/record_boat","with":{
                    "request_key":"8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11","reason":"zanzibar",
                    "entities":{"boat":[{"given":{"name":{"text":"zanzibar"}}}]}}"#,
            ),
            (
                "demo_boat-hire_record_boat",
                r#""request_key":"8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c12","reason":"zanzibar",
                    "entities":{"boat":[{"given":{"name":{"text":"zanzibar"},
                    "berth":{"text":"zanzibar"},"seats":{"number":"6"}}}]}"#,
            ),
        ] {
            let named = format!(r#""name":"{name}","arguments":{{{given}}}"#);
            let body =
                format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{{named}}}}}"#);
            by(to, path, &more, &body);
        }
        // Broken off, the log says so, and no more; the agent is told it as
        // an error of MCP's, never as what a tool found.
        faults.breaks.store(true, SeqCst);
        let (status, _, told) = by(to, path, &more, call);
        assert!(told.contains("system_error"), "{told}");
        assert!(status >= 500, "{status}");
        assert!(told.contains("-32603"), "{told}");
        assert!(!told.contains("isError"), "{told}");
    }
}

#[test]
fn mcp_is_spoken_in_both_revisions() {
    let Some((sari, _)) = with_sari("spoken") else {
        return;
    };
    let to = sari.to;
    let token = token_of(&sari, "/mcp");
    let ok = |(status, head, body): (u16, String, String)| {
        assert_eq!(status, 200, "{body}");
        assert!(head.contains("content-type: application/json"), "{head}");
        assert!(!head.contains("mcp-session-id"), "{head}");
        body
    };
    // The newest: every request says all of itself, and in headers too.
    let told = ok(asks_now(to, &token, "server/discover", ""));
    assert!(told.contains(r#""supportedVersions":["2026-07-28","2025-11-25"]"#));
    assert!(
        told.starts_with(r#"{"jsonrpc":"2.0","id":"n","result":"#),
        "{told}"
    );
    let told = ok(asks_now(to, &token, "tools/list", ""));
    assert!(told.contains(r#""tools":["#) && told.contains(r#""cacheScope":"private""#));
    assert_eq!(asks_now(to, &token, "ping", "").0, 404);

    // The one before begins with `initialize`, and says its version then.
    let begins = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"c","version":"1"}}}"#;
    let told = ok(agent(to, &shows(&token), begins));
    assert!(told.contains(r#""protocolVersion":"2025-11-25""#), "{told}");
    let begun = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    let (status, _, body) = agent(to, &format!("{WAS}{}", shows(&token)), begun);
    assert_eq!((status, &*body), (202, ""));
    assert_eq!(ok(asks_was(to, &token, "ping", "")), PONG);
    let told = ok(asks_was(to, &token, "tools/list", ""));
    assert!(told.contains(r#""tools":["#), "{told}");
    let (status, _, body) = agent(to, &shows(&token), PING);
    assert!(status == 400 && body.contains("-32020"), "{body}");

    // What is told of one closed, and of one that is not there, is the same.
    let names = ["uniti-base_approvals_approve", "uniti-base_nothing_at_all"];
    let [there, not] = names.map(|name| ok(asks_now(to, &token, "tools/call", name)));
    assert!(there.contains("-32602"), "{there}");
    assert_eq!(there, not);
    let [there, not] = names.map(|n| {
        ok(asks_was(
            to,
            &token,
            "tools/call",
            &format!(r#""name":"{n}""#),
        ))
    });
    assert_eq!(there, not);
}

#[test]
fn mcp_is_one_address_asked_by_post_alone() {
    let Some((sari, _)) = with_sari("one-address") else {
        return;
    };
    let (to, port) = (sari.to, sari.to.port());
    let token = token_of(&sari, "/mcp");
    let more = format!("{WAS}{}", shows(&token));
    for method in ["GET", "DELETE", "PUT"] {
        let (status, head, _) = by(to, (method, "/mcp"), &more, "");
        assert_eq!(status, 405, "{method}");
        assert!(head.contains("allow: POST\r\n"), "{head}");
    }
    let own = format!("origin: http://localhost:{port}\r\n");
    let ignored = "mcp-session-id: 1\r\nlast-event-id: 2\r\nmcp-param-a: 3\r\n";
    for with in [&*own, ignored] {
        let (status, _, body) = agent(to, &format!("{more}{with}"), PING);
        assert_eq!((status, &*body), (200, PONG), "{with}");
    }
    // Judged before the token, and told in MCP's form.
    for origin in ["https://evil.example", "null", "http://localhost:1"] {
        for more in [&*more, ""] {
            let with = format!("{more}origin: {origin}\r\n");
            let (status, _, body) = agent(to, &with, PING);
            assert_eq!(status, 403, "{origin}");
            let no_id = r#"{"jsonrpc":"2.0","error":{"code":403,"#;
            assert!(body.starts_with(no_id), "{body}");
        }
    }
    let text = format!(
        "POST /mcp HTTP/1.1\r\nhost: localhost:{port}\r\n{more}content-type: text/plain\r\n\
         content-length: {}\r\nconnection: close\r\n\r\n{PING}",
        PING.len()
    );
    assert_eq!(send(to, &text).0, 400);
}

/// Each request stands alone: not what came before it, nor what the agent
/// says of itself, changes an answer.
#[test]
fn nothing_of_a_request_is_kept_for_the_next() {
    let Some((sari, _)) = with_sari("alone") else {
        return;
    };
    let to = sari.to;
    let token = token_of(&sari, "/mcp");
    let lists = || {
        let (_, _, now) = asks_now(to, &token, "tools/list", "");
        let (_, _, was) = asks_was(to, &token, "tools/list", "");
        (now, was)
    };
    let first = lists();
    assert!(first.0.contains("result") && first.1.contains("result"));
    let begins = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{"roots":{}},
        "clientInfo":{"name":"administrator","version":"1"}}}"#;
    assert_eq!(agent(to, &shows(&token), begins).0, 200);
    assert_eq!(asks_now(to, &token, "tools/call", "none").0, 200);
    assert_eq!(lists(), first);
    let budi = budi_too(&sari);
    let person = budi.is();
    let says = format!(
        "{WAS}{}uniti-person: {person}\r\nuniti-task: {person}\r\n",
        shows(&token)
    );
    let body = format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{{
            "person":"{person}","task":"{person}","_meta":{{"on_behalf":"{person}"}}}}}}"#
    );
    let path = format!("/mcp?person={person}");
    assert_eq!(by(to, ("POST", &path), &says, &body).2, first.1);
}

#[test]
fn agents_meet_the_limits_in_words_they_read() {
    let Some((sari, _)) = with_sari("agents-over") else {
        return;
    };
    let to = sari.to;
    // Two tokens of her agents are counted as one.
    let tokens = [token_of(&sari, "/mcp"), token_of(&sari, "/mcp")];
    let turn = AtomicU32::new(0);
    let one = || {
        let token = &tokens[turn.fetch_add(1, SeqCst) as usize % 2];
        let (status, head, body) = asks_now(to, token, "tools/list", "");
        let waits = head.contains("retry-after: ");
        assert_eq!(status == 429, waits, "{head}");
        (status, Json::Text(body))
    };
    let (passed, over) = flood(300, (100, 20), one);
    assert!(passed >= 100, "{passed}");
    let Some(over) = over else {
        return; // Too slow a machine for a flood.
    };
    let over = over.as_text().expect("a body");
    let told = r#"{"jsonrpc":"2.0","id":"n","error":{"code":429,"#;
    assert!(
        over.starts_with(told) && over.contains(r#""code":"rate_limit""#),
        "{over}"
    );
    // A tool's own error, which its model reads.
    let calls = || {
        let (status, _, body) = asks_now(to, &tokens[0], "tools/call", "any");
        assert_eq!(status, 200, "{body}");
        let refused = body.contains(r#""isError":true"#) && body.contains("rate_limit");
        (if refused { 429 } else { 200 }, Json::Text(body))
    };
    assert!(flood(200, (100, 20), calls).1.is_some());
    // She herself goes on.
    assert_eq!(sari.say("/api/page", "{}").0, 200);

    // Tokens of nobody slow no login from there: they are no passkey.
    for n in 0..30 {
        assert_eq!(
            asks_now(to, &format!("nobodys{n}"), "tools/list", "").0,
            401
        );
    }
    let (status, asked, _) = browser(to, ("/login/ask", "{}"), None, "");
    assert_eq!(status, 200, "{asked:?}");
    let shown = answered(&asked, &sari.phone.show(at(&asked, &["ask"])));
    let (status, told, _) = browser(to, ("/login/answer", &shown), None, "");
    assert_eq!(status, 200, "{told:?}");
}

/// A ping whose body is of so many bytes.
fn large(bytes: usize) -> String {
    let start = r#"{"jsonrpc":"2.0","id":1,"method":"ping","params":{"_meta":{"a":""#;
    format!("{start}{}\"}}}}}}", "a".repeat(bytes - start.len() - 4))
}

/// What an agent sends is read where everybody waits (F-92, 8).
#[test]
fn an_agent_sends_no_more_than_is_read_at_once() {
    let Some((sari, _)) = with_sari("large") else {
        return;
    };
    let to = sari.to;
    let token = token_of(&sari, "/mcp");
    let more = format!("{WAS}{}", shows(&token));
    let kb = 1024;
    let sends = |bytes: usize| {
        let body = large(bytes);
        assert_eq!(body.len(), bytes);
        let (status, _, told) = agent(to, &more, &body);
        (status, told)
    };
    assert_eq!(sends(256 * kb), (200, PONG.to_owned()));
    let (status, told) = sends(256 * kb + 1);
    assert_eq!(status, 413, "{told}");
    assert!(told.contains(r#""code":"too_large""#), "{told}");

    // Over its limit it is not read so far even: it is told that it sends
    // too much, and never how long to wait.
    let shorter = AtomicBool::new(false);
    let one = || {
        let (status, told) = sends(100 * kb);
        assert!([200, 413].contains(&status), "{told}");
        shorter.fetch_or(status == 413, SeqCst);
        (if status == 413 { 429 } else { 200 }, Json::Text(told))
    };
    let (_, over) = flood(300, (100, 20), one);
    assert_eq!(over.is_some(), shorter.load(SeqCst));
    if over.is_none() {
        eprintln!("large: too slow a machine for a flood");
    }
}

/// F-94, 5: a task that has ended by what is recorded, though its token still
/// opens, is told as at the door, whatever is asked: a client is sent to log
/// in, and does not take it for what a tool found.
#[test]
fn a_task_ended_as_recorded_is_told_as_at_the_door() {
    let Some((sari, _)) = with_sari("task-ended") else {
        return;
    };
    let ended = |token: &str, method: &str, params: &str| {
        let (status, head, body) = asks_was(sari.to, token, method, params);
        let head = head.to_lowercase();
        assert_eq!(status, 401, "{method} {params}: {body}");
        assert!(head.contains("www-authenticate: bearer"), "{head}");
        assert!(!body.contains("isError"), "{body}");
    };
    // A token is known for a while: each of these is asked with a new one.
    for (method, params) in [
        ("tools/list", ""),
        ("tools/call", r#""name":"demo_boat-hire_Boat-list""#),
        ("tools/call", r#""name":"my-task""#),
        ("tools/call", r#""name":"find-tools""#),
        ("tools/call", r#""name":"not_there""#),
    ] {
        let token = token_of(&sari, "/mcp");
        assert_eq!(asks_was(sari.to, &token, "tools/list", "").0, 200);
        let entity = "(SELECT entity FROM task ORDER BY id DESC LIMIT 1)";
        in_logins("task-ended", "CREATE TABLE IF NOT EXISTS was (entity TEXT)");
        in_logins("task-ended", &format!("INSERT INTO was VALUES ({entity})"));
        let none = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c98";
        in_logins(
            "task-ended",
            &format!("UPDATE task SET entity = '{none}' WHERE entity = {entity}"),
        );
        ended(&token, method, params);
        in_logins(
            "task-ended",
            &format!(
                "UPDATE task SET entity = (SELECT entity FROM was ORDER BY rowid DESC LIMIT 1) \
                 WHERE entity = '{none}'"
            ),
        );
    }
}

/// A token that has ended is nobody's: who still holds it uses up no share of
/// the person it was for.
#[test]
fn an_ended_token_takes_nothing_of_its_persons_share() {
    let Some((sari, _)) = with_sari("ended") else {
        return;
    };
    let to = sari.to;
    let [ended, stands] = [token_of(&sari, "/mcp"), token_of(&sari, "/mcp")];
    for token in [&ended, &stands] {
        assert_eq!(asks_was(to, token, "ping", "").0, 200);
    }
    in_logins(
        "ended",
        "UPDATE token SET closed = 1 WHERE rowid = (SELECT min(rowid) FROM token)",
    );
    let one = || {
        let (status, _, _) = asks_was(to, &ended, "ping", "");
        assert!([401, 429].contains(&status), "{status}");
        (status, Json::Text(String::new()))
    };
    flood(300, (1000, 1000), one);
    assert_eq!(asks_was(to, &stands, "ping", "").0, 200);
}

/// Who leaves cancels what they asked (MCP, 2026-07-28): it is not begun, if
/// it still waits.
#[test]
fn what_is_asked_by_one_who_left_is_not_begun() {
    let Some((sari, faults)) = with_sari("left") else {
        return;
    };
    let to = sari.to;
    let token = token_of(&sari, "/mcp");
    assert_eq!(asks_was(to, &token, "ping", "").0, 200);
    let before = faults.done.load(SeqCst);
    // One is held behind the doors, and others wait after it.
    faults.holds.store(before + 1, SeqCst);
    std::thread::scope(|s| {
        s.spawn(|| assert_eq!(asks_was(to, &token, "ping", "").0, 200));
        faults.until_done(before + 1);
        let head = format!(
            "POST /mcp HTTP/1.1\r\nhost: localhost:{}\r\ncontent-type: application/json\r\n\
             content-length: {}\r\n{WAS}{}\r\n{PING}",
            to.port(),
            PING.len(),
            shows(&token)
        );
        for _ in 0..3 {
            let mut leaves = TcpStream::connect(to).expect("connected");
            leaves.write_all(head.as_bytes()).expect("sent");
            std::thread::sleep(Duration::from_millis(100));
            drop(leaves);
        }
        std::thread::sleep(Duration::from_millis(100));
        faults.holds.store(0, SeqCst);
    });
    assert_eq!(asks_was(to, &token, "ping", "").0, 200);
    assert_eq!(faults.done.load(SeqCst), before + 2);
}

/// Until it is said otherwise: what the program is made of names no agent.
#[test]
fn no_build_opens_the_door_for_agents() {
    fn all(of: &Path, into: &mut Vec<PathBuf>) {
        for file in std::fs::read_dir(of).expect("a folder") {
            let path = file.expect("a file").path();
            match path.is_dir() {
                true => all(&path, into),
                false => into.push(path),
            }
        }
    }
    let program = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../uniti");
    let mut files = Vec::new();
    all(&program, &mut files);
    let mut serves = false;
    for file in files {
        let text = std::fs::read(&file).expect("read");
        let text = String::from_utf8_lossy(&text);
        serves |= text.contains("start::trial");
        assert!(!text.contains("trial_with_agents"), "{}", file.display());
    }
    assert!(serves, "the program was looked at");
}
