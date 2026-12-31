//! **What reads, over HTTP with JSON** (D-195, D-198): the same doors as an
//! agent's tools, with the same answers, for the person logged in; and the
//! OpenAPI document that says so.

use serde_json::Value;

use super::agents::{shows, with_sari};
use super::readings::{Agent, boat};
use super::*;

fn as_value(of: &Json) -> Value {
    let written = shared::canonical::canonical(of);
    serde_json::from_slice(&written).expect("JSON")
}

/// Whether an answer is as the document has it: of JSON Schema, what the
/// document uses.
fn is_of(document: &Value, schema: &Value, answer: &Value, at: &str) {
    if let Some(named) = schema["$ref"].as_str() {
        let named = document.pointer(&named[1..]).expect("a part of it");
        return is_of(document, named, answer, at);
    }
    let kind = match answer {
        Value::Object(_) => "object",
        Value::Array(_) => "array",
        Value::String(_) => "string",
        Value::Bool(_) => "boolean",
        _ => "never",
    };
    assert_eq!(schema["type"], kind, "{at}: {answer}");
    for of in schema["required"].as_array().into_iter().flatten() {
        assert!(
            answer.get(of.as_str().expect("a name")).is_some(),
            "{at}: {of}"
        );
    }
    if let Some(any) = schema["oneOf"].as_array() {
        let of = any.iter().filter(|s| {
            let name = s["required"][0].as_str().expect("a name");
            answer.get(name).is_some()
        });
        let of: Vec<_> = of.collect();
        assert_eq!(of.len(), 1, "{at}: {answer}");
        let mut of = of[0].clone();
        of["type"] = "object".into();
        is_of(document, &of, answer, at);
    }
    for (name, part) in answer.as_object().into_iter().flatten() {
        let schema = &schema["properties"][name];
        if !schema.is_null() {
            is_of(document, schema, part, &format!("{at}/{name}"));
        }
    }
    if let Some(each) = schema.get("additionalProperties").filter(|s| s.is_object()) {
        for (name, part) in answer.as_object().into_iter().flatten() {
            is_of(document, each, part, &format!("{at}/{name}"));
        }
    }
    for part in answer.as_array().into_iter().flatten() {
        is_of(document, &schema["items"], part, at);
    }
}

#[test]
fn a_person_reads_over_http_what_their_agent_reads_by_its_tools() {
    let Some((sari, _)) = with_sari("over-http") else {
        return;
    };
    let agent = Agent::of(&sari);
    let camar = boat(&sari, 1, "Camar");
    boat(&sari, 2, "Elang");
    let get = |more: &str| {
        let session = format!("cookie: uniti_{}={}\r\n", sari.to.port(), sari.session);
        let head = format!(
            "GET /api/openapi.json HTTP/1.1\r\nhost: localhost:{}\r\nconnection: close\r\n{}\r\n",
            sari.to.port(),
            more.replace("SESSION", &session)
        );
        send(sari.to, &head)
    };
    let (status, _, document) = get("SESSION");
    assert_eq!(status, 200, "{document}");
    let document: Value = serde_json::from_str(&document).expect("JSON");
    let of = |tool: &str| {
        let paths = document["paths"].as_object().expect("paths");
        let mut found = paths
            .iter()
            .filter(|(_, d)| d["post"]["operationId"] == tool);
        let (path, door) = found.next().unwrap_or_else(|| panic!("{tool}"));
        (path.clone(), door["post"].clone())
    };

    // One answer, but for the time of each; and as the document has it. (What
    // is no JSON of ours is told in the words of each protocol's reader.)
    let one = format!(r#"{{"entity": "{camar}"}}"#);
    let boats = "demo_boat-hire_Boat";
    let search = r#"{"concept": "demo/boat-hire/Boat", "text": "cam"}"#;
    for (tool, given, right) in [
        (format!("{boats}-read"), &*one, true),
        (format!("{boats}-list"), r#"{"most": "1"}"#, true),
        (format!("{boats}-referring"), &*one, true),
        ("search".into(), search, true),
        ("uniti-base_system_Agent-list".into(), "{}", true),
        (format!("{boats}-read"), "{}", false),
        (format!("{boats}-list"), r#"{"most": "501"}"#, false),
        (
            format!("{boats}-read"),
            r#"{"entity": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c99"}"#,
            false,
        ),
    ] {
        let (path, door) = of(&tool);
        let (status, over_http) = sari.say(&path, given);
        let (refused, by_tool) = agent.told(&tool, given);
        assert_eq!(
            (status == 200, !refused),
            (right, right),
            "{tool}: {over_http:?}"
        );
        let [mut a, mut b] = [&over_http, &by_tool].map(as_value);
        let answers = match right {
            true => &door["responses"]["200"],
            false => &door["responses"]["default"],
        };
        let schema = &answers["content"]["application/json"]["schema"];
        is_of(&document, schema, &a, &path);
        for told in [&mut a, &mut b] {
            told.as_object_mut().expect("an object").remove("times");
        }
        assert_eq!(a, b, "{tool} {given}");
        if tool.ends_with("Agent-list") {
            // The name it gave itself, never without where it comes from.
            let claims = &a["entities"][0]["claims"];
            assert_eq!(claims["property"], "uniti-base/system/name", "{a}");
            assert_eq!(claims["from"], "agent.example", "{a}");
        }
    }

    // The same tools, in the same words; but the task, which is an agent's.
    let own = agent.tools();
    let own = own.as_array().expect("a list").iter();
    let own = own.filter(|t| t["name"] == "search").cloned();
    let tools: Vec<_> = agent.finds().into_iter().chain(own).collect();
    assert!(tools.len() > 40 && agent.has("my-task"));
    for tool in &tools {
        let name = tool["name"].as_str().expect("a name");
        let (path, door) = of(name);
        if tool["what"] == "propose" {
            // A person records it, and an agent proposes it: the same call.
            assert!(path.starts_with("/api/action/"), "{path}");
            let asks = &door["requestBody"]["content"]["application/json"]["schema"];
            let entities = |of: &Value| of["properties"]["entities"].clone();
            assert_eq!(entities(asks), entities(&tool["input"]), "{name}");
            continue;
        }
        assert_eq!(door["summary"], tool["title"]);
        let [hers, its] = [&door, tool].map(|t| t["description"].as_str().expect("words"));
        // Each is made for who reads it: what is personal is a person's to
        // read, and so to look for, and never an agent's.
        let personal = [
            ", `uniti/party/Person` (Person)",
            "\n- `uniti-base/system/email` (E-mail): text",
            "\n- `uniti-base/system/own_language` (Own language): text",
            "\n- `uniti-base/system/person_name` (Name): text",
        ];
        let less = personal
            .iter()
            .fold(hers.to_owned(), |s, p| s.replace(p, ""));
        match name {
            "search" | "uniti_party_Person-list" => assert!(hers != its && less == its),
            "uniti_party_Person-read" => assert!(hers.len() > its.len()),
            _ => assert_eq!(hers, its, "{name}"),
        }
        let asks = &door["requestBody"]["content"]["application/json"]["schema"];
        let its = tool.get("input").unwrap_or(&tool["inputSchema"]);
        assert_eq!(asks, its, "{name}");
    }

    // An action, as the document has it: what is sent, and each answer.
    let (path, door) = of("demo_boat-hire_record_boat");
    let schema = |of: &Value| of["content"]["application/json"]["schema"].clone();
    for (key, seats, is) in [
        (1, "6", "recorded"),
        (1, "6", "first_result"),
        (2, "x", "rejected"),
    ] {
        let body = format!(
            r#"{{"request_key": "00000000-0000-4000-9200-{key:012}", "entities": {{"boat": [{{
                "given": {{"name": {{"text": "Nuri"}}, "berth": {{"text": "B1"}},
                "seats": {{"number": "{seats}"}}}}}}]}}}}"#
        );
        let sent = serde_json::from_str(&body).expect("JSON");
        is_of(&document, &schema(&door["requestBody"]), &sent, &path);
        let (status, told) = sari.say(&path, &body);
        assert_eq!((status, at(&told, &["outcome"])), (200, is), "{told:?}");
        let answers = schema(&door["responses"]["200"]);
        is_of(&document, &answers, &as_value(&told), &path);
    }
    let closed = (404, "closed".to_owned());
    for path in ["/api/read/a/b/C", "/api/list/demo/boat-hire/boat"] {
        assert_eq!(sari.code(path, "{}"), closed, "{path}");
    }

    // To nobody else: with no session, nor with the token of an agent.
    let token = shows(&agent.token);
    for more in ["", &token] {
        assert_eq!(get(more).0, 401);
        let path = "/api/read/demo/boat-hire/Boat";
        assert_eq!(browser(sari.to, (path, &one), None, more).0, 401);
    }
    let began = Instant::now();
    assert_eq!(sari.say("/api/list/demo/boat-hire/Boat", "{}").0, 200);
    assert!(began.elapsed() >= Duration::from_millis(50));
}

/// A limit is told in one answer, whichever way it was met: its code, its
/// words, and how long to wait, which alone differs.
#[test]
fn a_limit_is_told_over_http_as_by_a_tool() {
    let Some((sari, _)) = with_sari("limits-alike") else {
        return;
    };
    let agent = Agent::of(&sari);
    let list = "demo_boat-hire_Boat-list";
    let apart = |told: &Json| {
        let mut told = as_value(told);
        let wait = told.as_object_mut().expect("an object").remove("wait");
        let wait: Option<u32> = wait.and_then(|w| w.as_str()?.parse().ok());
        assert!(wait.is_some_and(|w| w > 0), "{told}");
        told
    };

    // Too many at once.
    let by_tool = || {
        let (refused, told) = agent.told(list, "{}");
        (if refused { 429 } else { 200 }, told)
    };
    let hers = flood(200, (100, 20), || {
        sari.say("/api/list/demo/boat-hire/Boat", "{}")
    });
    let its = flood(200, (100, 20), by_tool);
    if let (Some(hers), Some(its)) = (hers.1, its.1) {
        assert_eq!(at(&hers, &["code"]), "rate_limit");
        assert_eq!(apart(&hers), apart(&its));
    } // Otherwise too slow a machine for a flood.

    // Too many rejected.
    let wrong = r#"{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11", "entities": {}}"#;
    let (_, hers) = until_held(&sari, wrong);
    let (mut n, since) = (0, Instant::now());
    let its = loop {
        assert!(since.elapsed() < Duration::from_secs(300), "never held");
        n += 1;
        let given = format!(
            r#"{{"address": "uniti-base/system/record_person", "with": {{
                "request_key": "00000000-0000-4000-9100-{n:012x}", "reason": "you asked",
                "entities": {{}}}}}}"#
        );
        let told = agent.refused("propose", &given);
        if told.get("code").and_then(Json::as_text) == Some("held_back") {
            break told;
        }
        std::thread::sleep(Duration::from_millis(60));
    };
    assert_eq!(apart(&hers), apart(&its));
}
