//! The musts of MCP that are of its shape alone: `MCP.md`.

use super::*;
use crate::{Code, refused as at_a_door};

const BUILD: &str = "b1";

fn once(s: &str) -> Said {
    Said::Once(s.into())
}

fn newest(method: &str, name: Said) -> Heard {
    Heard {
        version: once(NEWEST),
        method: once(method),
        name,
    }
}

fn before() -> Heard {
    Heard {
        version: once(BEFORE),
        ..Heard::default()
    }
}

/// A request of the newest revision; `more` stands among its `params`.
fn asks(id: &str, method: &str, more: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{{{more}"_meta":{{
            "{VERSION}":"{NEWEST}","{CAPABILITIES}":{{"roots":null,"n":1.5}},"progressToken":7}}}}}}"#
    )
}

fn body(of: &Told) -> Json {
    message(of.body.as_deref().expect("a body").as_bytes()).expect("JSON")
}

/// The status and the code of an error.
fn told(of: &Told) -> (u16, String) {
    let body = body(of);
    let error = body.get("error").expect("an error");
    assert!(error.get("message").and_then(text).is_some());
    let code = error.get("code").and_then(whole).expect("a whole number");
    (of.status, code.to_owned())
}

fn wrong(heard: &Heard, body: &str) -> (u16, String) {
    told(&read(heard, body.as_bytes()).expect_err(body))
}

fn right(heard: &Heard, body: &str) -> Asked {
    let read = read(heard, body.as_bytes());
    read.unwrap_or_else(|t| panic!("{body}: {t:?}"))
        .expect("a request")
}

fn is(status: u16, code: i32) -> (u16, String) {
    (status, code.to_string())
}

fn result(of: &Told, part: &str) -> Option<Json> {
    body(of).get("result").expect("a result").get(part).cloned()
}

#[test]
fn a_message_is_json_rpc_or_is_refused() {
    let was = before();
    let twice = r#"{"jsonrpc":"2.0","id":1,"id":2,"method":"ping"}"#;
    for bad in ["", "{", "ping", twice] {
        assert_eq!(wrong(&was, bad), is(400, -32700), "{bad}");
    }
    let bytes = read(
        &was,
        b"{\"jsonrpc\":\"2.0\",\"id\":\"\xff\",\"method\":\"ping\"}",
    );
    assert_eq!(told(&bytes.expect_err("not UTF-8")), is(400, -32700));
    for bad in [
        r#"[{"jsonrpc":"2.0","id":1,"method":"ping"}]"#,
        r#"{"id":1,"method":"ping"}"#,
        r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#,
        r#"{"jsonrpc":2.0,"id":1,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":1.5,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":true,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":1}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":7}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":"ping","params":[]}"#,
    ] {
        assert_eq!(wrong(&was, bad), is(400, -32600), "{bad}");
    }
    let cursor = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"cursor":"x"}}"#;
    assert_eq!(wrong(&was, cursor), is(200, -32602));
}

#[test]
fn an_answer_carries_the_id_it_was_asked_with() {
    for id in [
        "1",
        "-7",
        "0",
        "9007199254740993",
        r#""a \"b\" é""#,
        r#""""#,
    ] {
        let asked = right(
            &before(),
            &format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"ping"}}"#),
        );
        let body = asked.pong(BUILD).body.expect("a body");
        let is = format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{}}}}"#);
        assert_eq!(body, is);
        let body = read(
            &before(),
            format!(r#"{{"jsonrpc":"2.0","id":{id}}}"#).as_bytes(),
        );
        let body = body.expect_err("no method").body.expect("a body");
        assert!(body.contains(&format!(r#""id":{id},"error""#)), "{body}");
    }
    let unread = read(&before(), b"{").expect_err("not JSON");
    assert_eq!(body(&unread).get("id"), None);
}

#[test]
fn numbers_are_read_in_the_envelope_alone() {
    let heard = newest("tools/call", once("a"));
    let call = |arguments: &str| {
        let more = format!(r#""name":"a","arguments":{arguments},"#);
        match right(&heard, &asks("1", "tools/call", &more)).what {
            What::Call { arguments, .. } => arguments,
            other => panic!("{other:?}"),
        }
    };
    let given = call(r#"{"a":"1","b":[true]}"#).expect("ours");
    assert_eq!(given.get("a").and_then(Json::as_text), Some("1"));
    for bad in [r#"{"a":1}"#, r#"{"a":[{"b":-2.5}]}"#, r#"{"a":null}"#] {
        assert_eq!(call(bad).expect_err(bad).code, Code::NotReadable);
    }
    let none = right(&heard, &asks("1", "tools/call", r#""name":"a","#)).what;
    let empty = What::Call {
        name: "a".into(),
        arguments: Ok(Json::Object(Vec::new())),
    };
    assert_eq!(none, empty);
    for bad in [
        r#""name":"a","arguments":[],"#,
        r#""arguments":{},"#,
        r#""name":1,"#,
    ] {
        assert_eq!(
            wrong(&heard, &asks("1", "tools/call", bad)),
            is(200, -32602)
        );
    }
}

#[test]
fn each_request_says_its_version_and_what_its_client_can() {
    let heard = newest("tools/list", Said::Nothing);
    assert_eq!(right(&heard, &asks("1", "tools/list", "")).what, What::List);
    let whole = [
        format!(r#""{VERSION}":"{NEWEST}""#),
        format!(r#""{CAPABILITIES}":{{}}"#),
        format!(r#""{VERSION}":7,"{CAPABILITIES}":{{}}"#),
        format!(r#""{VERSION}":"{NEWEST}","{CAPABILITIES}":true"#),
        String::new(),
    ];
    for meta in whole {
        let body = format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{{"_meta":{{{meta}}}}}}}"#
        );
        assert_eq!(wrong(&heard, &body), is(400, -32602), "{meta}");
    }
    let bare = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    assert_eq!(wrong(&heard, bare), is(400, -32602));
}

#[test]
fn header_and_body_say_the_same() {
    let list = asks("1", "tools/list", "");
    let good = newest("tools/list", Said::Nothing);
    for version in [Said::Nothing, Said::Wrong, once(BEFORE), once("2027-01-01")] {
        let heard = Heard {
            version,
            ..good.clone()
        };
        assert_eq!(wrong(&heard, &list), is(400, -32020), "{heard:?}");
    }
    for method in [
        Said::Nothing,
        Said::Wrong,
        once("tools/call"),
        once("Tools/List"),
    ] {
        let heard = Heard {
            method,
            ..good.clone()
        };
        assert_eq!(wrong(&heard, &list), is(400, -32020), "{heard:?}");
    }
    let called = |name: &str, header: Said| {
        let more = format!(r#""name":{},"#, quoted(name));
        let body = asks("1", "tools/call", &more);
        read(&newest("tools/call", header), body.as_bytes()).map(|_| ())
    };
    assert_eq!(called("a_b", once("a_b")), Ok(()));
    // The examples of MCP's own text.
    for (name, header) in [
        ("Hello, 世界", "=?base64?SGVsbG8sIOS4lueVjA==?="),
        (" padded ", "=?base64?IHBhZGRlZCA=?="),
        ("line1\nline2", "=?base64?bGluZTEKbGluZTI=?="),
        ("=?base64?literal?=", "=?base64?PT9iYXNlNjQ/bGl0ZXJhbD89?="),
    ] {
        assert_eq!(called(name, once(header)), Ok(()), "{name}");
    }
    for (name, header) in [
        ("a_b", Said::Nothing),
        ("a_b", Said::Wrong),
        ("a_b", once("a_c")),
        ("a_b", once("A_b")),
        ("a_b", once("=?base64?YV9j?=")),
        ("a_b", once("=?base64?!!?=")),
        ("=?base64?literal?=", once("=?base64?literal?=")),
    ] {
        let told_it = called(name, header.clone()).expect_err(name);
        assert_eq!(told(&told_it), is(400, -32020), "{header:?}");
    }
}

#[test]
fn a_version_not_spoken_is_told_with_those_that_are() {
    let newer = asks("1", "tools/list", "").replace(NEWEST, "1900-01-01");
    let heard = |version: Said| Heard {
        version,
        ..newest("tools/list", Said::Nothing)
    };
    let bare = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    // One that names none is told so, with the same versions.
    for (heard, body_of, code, requested) in [
        (
            heard(once("1900-01-01")),
            newer.as_str(),
            -32022,
            Some("1900-01-01"),
        ),
        (heard(once("2025-06-18")), bare, -32022, Some("2025-06-18")),
        (Heard::default(), bare, -32020, None),
    ] {
        let said = read(&heard, body_of.as_bytes()).expect_err("not spoken");
        assert_eq!(told(&said), is(400, code));
        let said = body(&said);
        let data = said.get("error").and_then(|e| e.get("data")).expect("data");
        let both = [NEWEST, BEFORE].map(|v| Json::Text(v.into()));
        assert_eq!(data.get("supported"), Some(&Json::List(both.into())));
        assert_eq!(data.get("requested").and_then(text), requested);
    }
}

#[test]
fn a_method_not_known_is_404_in_the_newest_alone() {
    for method in [
        "ping",
        "initialize",
        "resources/list",
        "subscriptions/listen",
        "a",
    ] {
        let heard = newest(method, Said::Nothing);
        assert_eq!(
            wrong(&heard, &asks("1", method, "")),
            is(404, -32601),
            "{method}"
        );
    }
    for method in ["server/discover", "resources/list", "logging/setLevel", "a"] {
        let body = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}"}}"#);
        assert_eq!(wrong(&before(), &body), is(200, -32601), "{method}");
    }
}

#[test]
fn what_is_spoken_here_is_told_in_both_revisions() {
    let discovers = right(
        &newest("server/discover", Said::Nothing),
        &asks("1", "server/discover", ""),
    );
    let told = discovers.speaks(BUILD);
    let both = [NEWEST, BEFORE].map(|v| Json::Text(v.into()));
    assert_eq!(
        result(&told, "supportedVersions"),
        Some(Json::List(both.into()))
    );
    let offers = Json::Object(vec![("tools".into(), Json::Object(Vec::new()))]);
    assert_eq!(result(&told, "capabilities"), Some(offers.clone()));

    // Whatever version it begins with; the header is not said yet, or is.
    for (heard, asked) in [
        (Heard::default(), BEFORE),
        (Heard::default(), "2025-06-18"),
        (before(), BEFORE),
    ] {
        let begins = format!(
            r#"{{"jsonrpc":"2.0","id":0,"method":"initialize","params":{{"protocolVersion":"{asked}",
                "capabilities":{{}},"clientInfo":{{"name":"c","version":"1"}}}}}}"#
        );
        let told = right(&heard, &begins).speaks(BUILD);
        let version = result(&told, "protocolVersion");
        assert_eq!(version, Some(Json::Text(BEFORE.into())));
        assert_eq!(result(&told, "capabilities"), Some(offers.clone()));
        let info = result(&told, "serverInfo").expect("who answers");
        assert_eq!(info.get("version").and_then(text), Some(BUILD));
        assert!(info.get("name").and_then(text).is_some());
        assert_eq!(result(&told, "resultType"), None, "of the newest alone");
    }
    let ping = right(&before(), r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#);
    let empty = r#"{"jsonrpc":"2.0","id":3,"result":{}}"#;
    assert_eq!(ping.pong(BUILD).body.as_deref(), Some(empty));
}

#[test]
fn what_asks_for_no_answer_is_told_nothing() {
    let none = |heard: &Heard, body: &str| read(heard, body.as_bytes());
    let note = |method: &str| format!(r#"{{"jsonrpc":"2.0","method":"{method}"}}"#);
    for method in [
        "notifications/initialized",
        "notifications/cancelled",
        "tools/call",
    ] {
        assert_eq!(none(&before(), &note(method)), Ok(None), "{method}");
    }
    let cancelled = "notifications/cancelled";
    let heard = newest(cancelled, Said::Nothing);
    assert_eq!(none(&heard, &note(cancelled)), Ok(None));
    // An answer to what was never asked; the newest knows none.
    let answer = r#"{"jsonrpc":"2.0","id":1,"result":{}}"#;
    assert_eq!(none(&before(), answer), Ok(None));
    assert_eq!(wrong(&heard, answer), is(400, -32600));
    let told = nothing();
    assert_eq!((told.status, told.body), (202, None));
}

fn a_tool() -> Tool {
    Tool {
        name: "demo_boat-hire_Boat-list".into(),
        title: "Boat".into(),
        description: "The boats, \"all\" of them".into(),
        input: Json::Object(vec![("type".into(), Json::Text("object".into()))]),
        address: Some("demo/boat-hire/Boat".into()),
        acts: false,
    }
}

#[test]
fn a_tool_is_listed_as_mcp_writes_it() {
    let list = right(
        &newest("tools/list", Said::Nothing),
        &asks("1", "tools/list", ""),
    );
    let Some(Json::List(tools)) = result(&list.listed(&[a_tool()], BUILD), "tools") else {
        panic!("a list");
    };
    let said = |k: &str| tools[0].get(k).and_then(text);
    assert_eq!(said("name"), Some("demo_boat-hire_Boat-list"));
    assert_eq!(said("title"), Some("Boat"));
    let schema = tools[0].get("inputSchema").expect("a schema");
    assert_eq!(schema.get("type").and_then(text), Some("object"));
    let meta = tools[0].get("_meta").expect("its address");
    let address = meta.get("uniti/address").and_then(text);
    assert_eq!(address, Some("demo/boat-hire/Boat"));
}

#[test]
fn every_list_says_that_it_is_private() {
    let whole_told = |method: &str| {
        let heard = newest(method, Said::Nothing);
        let asked = right(&heard, &asks("1", method, ""));
        match asked.what {
            What::Speaks => asked.speaks(BUILD),
            _ => asked.listed(&[], BUILD),
        }
    };
    for method in ["server/discover", "tools/list"] {
        let told = whole_told(method);
        assert_eq!(
            result(&told, "cacheScope"),
            Some(Json::Text("private".into()))
        );
        let holds = result(&told, "ttlMs").expect("how long");
        assert!(whole(&holds).is_some_and(|n| !n.starts_with('-')));
    }
}

/// One tool called in each revision, answered so.
fn answered(status: u16, told: &Json) -> [Told; 2] {
    let body = asks("1", "tools/call", r#""name":"a","#);
    [newest("tools/call", once("a")), before()].map(|heard| {
        let body = body.replace(
            NEWEST,
            match &heard.version {
                Said::Once(v) => v,
                _ => NEWEST,
            },
        );
        right(&heard, &body).told((status, told), BUILD)
    })
}

#[test]
fn every_result_of_the_newest_says_that_it_is_whole() {
    let empty = Json::Object(Vec::new());
    let [now, then] = answered(200, &empty);
    let list = right(
        &newest("tools/list", Said::Nothing),
        &asks("1", "tools/list", ""),
    );
    for told in [now, list.speaks(BUILD), list.listed(&[], BUILD)] {
        assert_eq!(
            result(&told, "resultType"),
            Some(Json::Text("complete".into()))
        );
        let meta = result(&told, "_meta").expect("who answers");
        assert!(meta.get(SERVER).is_some());
    }
    assert_eq!(result(&then, "resultType"), None);
}

#[test]
fn what_a_door_refuses_is_the_tools_own_error() {
    let over = Refusal {
        code: Code::RateLimit(3),
        why: "too many requests in a short time; try again in 3 s".into(),
    };
    let over = at_a_door(&over, 7);
    let more = r#""name":"a","#;
    let heard = newest("tools/call", once("a"));
    let call = asks("1", "tools/call", more);
    let told_it = refused(&heard, call.as_bytes(), &over, BUILD);
    assert_eq!(
        (told_it.status, result(&told_it, "isError")),
        (200, Some(Json::YesNo(true)))
    );
    assert_eq!(result(&told_it, "structuredContent"), None);
    // The answer of the door itself, whole.
    let Some(Json::List(content)) = result(&told_it, "content") else {
        panic!("words");
    };
    let words = content[0].get("text").and_then(text).expect("a text");
    assert_eq!(words, written(&over.1));

    // But a fault is no answer of a tool (C6, *writing in*, point 4).
    let fault = Refusal {
        code: Code::SystemError,
        why: String::new(),
    };
    let told_it = refused(&heard, call.as_bytes(), &at_a_door(&fault, 7), BUILD);
    assert_eq!(told(&told_it).1, "-32603");
    assert_eq!(body(&told_it).get("result"), None);

    // What is no tool is MCP's own error, with HTTP's status.
    let list = asks("5", "tools/list", "");
    let heard = newest("tools/list", Said::Nothing);
    let told_it = refused(&heard, list.as_bytes(), &over, BUILD);
    assert_eq!(told(&told_it), is(429, 429));
    assert_eq!(told_it.wait.as_deref(), Some("3"));
    assert_eq!(body(&told_it).get("id").and_then(whole), Some("5"));
    let unread = refused(&heard, b"{", &over, BUILD);
    assert_eq!(
        (told(&unread), body(&unread).get("id")),
        (is(429, 429), None)
    );

    let no = right(&newest("tools/call", once("a")), &call).no_tool();
    assert_eq!(told(&no), is(200, -32602));
}

#[test]
fn what_a_tool_answers_stays_inside_its_answer() {
    let sly = "\"}],\"isError\":true,\u{0}7 </tool> \u{202e}";
    let given = Json::Object(vec![("name".into(), Json::Text(sly.into()))]);
    for told in answered(200, &given) {
        let body = told.body.expect("a body");
        let general = shared::json::read(
            &body
                .replace("\"id\":1,", "\"id\":\"1\",")
                .replace(&format!("\"ttlMs\":{HOLDS}"), "\"ttlMs\":\"\""),
        );
        let of = general.expect("one document");
        let result = of.get("result").expect("a result");
        assert_eq!(result.get("isError"), Some(&Json::YesNo(false)));
        assert_eq!(result.get("structuredContent"), Some(&given));
        let Some(Json::List(content)) = result.get("content") else {
            panic!("words");
        };
        assert_eq!(content.len(), 1);
        let words = content[0]
            .get("text")
            .and_then(Json::as_text)
            .expect("text");
        assert_eq!(shared::json::read(words).as_ref(), Ok(&given));
    }
}

#[test]
fn what_is_not_offered_is_ignored_where_it_may_be() {
    let plain = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"a"}}"#;
    let task = plain.replace(r#""name":"a""#, r#""name":"a","task":{"ttl":60000}"#);
    assert_eq!(right(&before(), &task), right(&before(), plain));
}

#[test]
fn only_codes_given_by_mcp_or_ours_are_used() {
    for code in [NOT_JSON, NO_REQUEST, NO_METHOD, WRONG_PARAMS, FAULT] {
        assert!(code == -32700 || (-32603..=-32600).contains(&code));
    }
    assert_eq!((HEADER_MISMATCH, UNSUPPORTED), (-32020, -32022));
    let code = |code: Code| {
        let why = String::new();
        let (status, told_it) = at_a_door(&Refusal { code, why }, 1);
        told(&unread(status, &told_it)).1
    };
    let ours = [Code::NotRecognised, Code::RateLimit(1), Code::TooLarge];
    assert_eq!(ours.map(code), ["401", "429", "413"]);
    assert_eq!(code(Code::SystemError), "-32603");
}

/// C6, *writing in*, point 4: a rejection is an answer, and the model sees
/// that nothing was done.
#[test]
fn a_rejection_is_marked_as_an_error_and_what_acts_is_not_said_to_read() {
    let asked = right(
        &newest("tools/call", once("a")),
        &asks("1", "tools/call", r#""name":"a","#),
    );
    for (outcome, wrong) in [
        ("recorded", false),
        ("first_result", false),
        ("rejected", true),
    ] {
        let told = Json::Object(vec![("outcome".into(), Json::Text(outcome.into()))]);
        let told = asked.told((200, &told), BUILD);
        assert_eq!(result(&told, "isError"), Some(Json::YesNo(wrong)));
    }
    for acts in [false, true] {
        let tool = Tool { acts, ..a_tool() };
        let list = asked.listed(&[tool], BUILD).body.expect("a list");
        assert!(list.contains(&format!(r#""readOnlyHint":{}"#, !acts)));
        assert_eq!(list.contains(r#""destructiveHint":false"#), acts);
    }
}
