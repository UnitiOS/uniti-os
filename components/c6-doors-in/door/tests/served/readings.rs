//! **What an agent reads at `/mcp`** (D-198, D-200; F-60, F-66, F-81, F-82):
//! its tools, one entity, a list, what refers to one, and a search; and that
//! what is closed to it is as what is not there.

use super::agents::{asks_now, shows, token_of, with_sari};
use super::*;

/// A person's agent, with its token.
pub(super) struct Agent {
    to: SocketAddr,
    pub(super) token: String,
}

impl Agent {
    pub(super) fn of(desk: &Desk) -> Agent {
        Agent {
            to: desk.to,
            token: token_of(desk, "/mcp"),
        }
    }

    /// The whole of MCP's answer to one tool called.
    pub(super) fn calls(&self, name: &str, given: &str) -> serde_json::Value {
        let (status, body) = self.sends(name, given);
        assert_eq!(status, 200, "{body}");
        serde_json::from_str(&body).expect("JSON")
    }

    pub(super) fn sends(&self, name: &str, given: &str) -> (u16, String) {
        let head = format!(
            "POST /mcp HTTP/1.1\r\nhost: localhost:{}\r\ncontent-type: application/json\r\n\
             connection: close\r\nmcp-protocol-version: 2026-07-28\r\nmcp-method: tools/call\r\n\
             mcp-name: {name}\r\n{}",
            self.to.port(),
            shows(&self.token)
        );
        let body = format!(
            r#"{{"jsonrpc":"2.0","id":"n","method":"tools/call","params":{{"name":"{name}",
                "arguments":{given},"_meta":{{
                "io.modelcontextprotocol/protocolVersion":"2026-07-28",
                "io.modelcontextprotocol/clientCapabilities":{{}}}}}}}}"#
        );
        let request = format!("{head}content-length: {}\r\n\r\n{body}", body.len());
        let (status, _, body) = send(self.to, &request);
        (status, body)
    }

    /// What the tool told, whole.
    pub(super) fn told(&self, name: &str, given: &str) -> (bool, Json) {
        let answer = self.calls(name, given);
        let told = &answer["result"]["content"][0]["text"];
        let told = told.as_str().unwrap_or_else(|| panic!("{answer}"));
        let refused = answer["result"]["isError"].as_bool().expect("said");
        let told = match name {
            // It holds schemas, whose limits are numbers.
            "find-tools" => as_text(&serde_json::from_str(told).expect("JSON")),
            _ => shared::json::read(told).expect("our JSON"),
        };
        (refused, told)
    }

    pub(super) fn reads(&self, name: &str, given: &str) -> Json {
        let (refused, told) = self.told(name, given);
        assert!(!refused, "{name} {given}: {told:?}");
        told
    }

    pub(super) fn refused(&self, name: &str, given: &str) -> Json {
        let (refused, told) = self.told(name, given);
        assert!(refused, "{name} {given}: {told:?}");
        told
    }

    pub(super) fn tools(&self) -> serde_json::Value {
        let (_, _, body) = asks_now(self.to, &self.token, "tools/list", "");
        let told: serde_json::Value = serde_json::from_str(&body).expect("JSON");
        told["result"]["tools"].clone()
    }

    pub(super) fn has(&self, name: &str) -> bool {
        let tools = self.tools();
        let mut tools = tools.as_array().expect("a list").iter();
        tools.any(|t| t["name"] == name)
    }

    /// Every tool that "find tools" finds, page by page: its own list is of
    /// the joint ways, for there are more than forty (F-82).
    pub(super) fn finds(&self) -> Vec<serde_json::Value> {
        let (mut all, mut after) = (Vec::new(), String::new());
        loop {
            let answer = self.calls("find-tools", &format!("{{{after}}}"));
            let told = answer["result"]["structuredContent"].clone();
            all.extend(told["tools"].as_array().expect("tools").iter().cloned());
            match told["after"].as_str() {
                Some(last) => after = format!(r#""after": "{last}""#),
                None => return all,
            }
        }
    }

    pub(super) fn found(&self, name: &str) -> bool {
        self.finds().iter().any(|t| t["name"] == name)
    }
}

fn as_text(of: &serde_json::Value) -> Json {
    use serde_json::Value;
    match of {
        Value::Object(parts) => {
            let parts = parts.iter().map(|(k, v)| (k.clone(), as_text(v)));
            Json::Object(parts.collect())
        }
        Value::Array(all) => Json::List(all.iter().map(as_text).collect()),
        Value::Bool(b) => Json::YesNo(*b),
        Value::String(s) => Json::Text(s.clone()),
        other => Json::Text(other.to_string()),
    }
}

const BOATS: &str = "demo_boat-hire_Boat-list";
const BOAT: &str = "demo_boat-hire_Boat-read";
const OF_BOAT: &str = "demo_boat-hire_Boat-referring";
const PERSON: &str = "uniti_party_Person-read";
const NOBODY: &str = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c99";

fn acts(desk: &Desk, kind: &str, key: u8, entities: &str) -> Json {
    let body = format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0d{key:02}", "entities": {entities}}}"#
    );
    let (_, told) = desk.say(&format!("/api/action/{kind}"), &body);
    assert_eq!(at(&told, &["outcome"]), "recorded", "{told:?}");
    told
}

pub(super) fn boat(desk: &Desk, key: u8, name: &str) -> String {
    let given = format!(
        r#"{{"boat": [{{"given": {{"name": {{"text": "{name}"}}, "berth": {{"text": "A{key}"}},
            "seats": {{"number": "6"}}}}}}]}}"#
    );
    let told = acts(desk, "demo/boat-hire/record_boat", key, &given);
    at(&told, &["new", "0", "id"]).to_owned()
}

fn all(told: &Json, of: &[&str]) -> Vec<String> {
    let list = of.iter().try_fold(told, |j, k| match (j, k.parse()) {
        (Json::List(of), Ok(n)) => of.get::<usize>(n),
        _ => j.get(k),
    });
    let Some(Json::List(list)) = list else {
        panic!("{told:?}")
    };
    list.iter().map(|e| at(e, &["id"]).to_owned()).collect()
}

fn code(told: &Json) -> &str {
    at(told, &["code"])
}

#[test]
fn an_agent_lists_reads_follows_and_searches() {
    let Some((sari, _)) = with_sari("reads") else {
        return;
    };
    let mut boats: Vec<String> = [(1, "Camar"), (2, "Elang"), (3, "Kecil Camar")]
        .map(|(key, name)| boat(&sari, key, name))
        .into();
    let camar = boats[0].clone();
    let rented = |key: u8, from: &str| {
        let given = format!(
            r#"{{"rental": [{{"given": {{"boat": {{"entity": "{camar}"}},
                "from": {{"date": "{from}"}}, "until": {{"date": "{from}"}}}}}}]}}"#
        );
        let told = acts(&sari, "demo/boat-hire/rent_out", key, &given);
        at(&told, &["new", "0", "id"]).to_owned()
    };
    let mut rentals = vec![rented(4, "2027-01-04"), rented(5, "2027-01-05")];
    boats.sort();
    rentals.sort();
    let agent = Agent::of(&sari);
    assert!([BOATS, BOAT, OF_BOAT].iter().all(|n| agent.found(n)));
    assert!(agent.has("search") && !agent.has(BOATS));

    // A list, page by page.
    let first = agent.reads(BOATS, r#"{"most": "2"}"#);
    assert_eq!(all(&first, &["entities"]), boats[..2]);
    assert_eq!(first.get("more"), Some(&Json::YesNo(true)));
    let next = format!(r#"{{"most": "2", "after": "{}"}}"#, at(&first, &["after"]));
    let rest = agent.reads(BOATS, &next);
    assert_eq!(all(&rest, &["entities"]), boats[2..]);
    assert_eq!(rest.get("more"), Some(&Json::YesNo(false)));
    assert!(rest.get("after").is_none());

    // One, with the head of every answer; what is read is written as it was
    // sent.
    let one = format!(r#"{{"entity": "{camar}"}}"#);
    let told = agent.reads(BOAT, &one);
    let told_text = format!("{told:?}");
    assert!(told_text.contains("As far as you may see."), "{told_text}");
    assert_eq!(
        told.get("times").and_then(|t| t.get("now")),
        Some(&Json::YesNo(true))
    );
    let seats = [
        "entity",
        "properties",
        "demo/boat-hire/seats",
        "values",
        "0",
    ];
    assert_eq!(at(&told, &[&seats[..], &["number"]].concat()), "6");
    let state = [
        "entity",
        "properties",
        "demo/boat-hire/boat_state",
        "values",
        "0",
        "choice",
    ];
    assert_eq!(at(&told, &state), "demo/boat-hire/ready");

    // What refers to it, and from there back.
    let refer = agent.reads(OF_BOAT, &one);
    assert_eq!(at(&refer, &["by", "0", "property"]), "demo/boat-hire/boat");
    assert_eq!(all(&refer, &["by", "0", "entities"]), rentals);
    let by = |more: &str| {
        let given =
            format!(r#"{{"entity": "{camar}", "by": "demo/boat-hire/boat", "most": "1"{more}}}"#);
        agent.reads(OF_BOAT, &given)
    };
    let first = by("");
    assert_eq!(all(&first, &["by", "0", "entities"]), rentals[..1]);
    let next = format!(r#", "after": "{}""#, at(&first, &["by", "0", "after"]));
    assert_eq!(all(&by(&next), &["by", "0", "entities"]), rentals[1..]);
    let to = [
        "by",
        "0",
        "entities",
        "0",
        "properties",
        "demo/boat-hire/boat",
        "values",
        "0",
        "entity",
    ];
    assert_eq!(at(&first, &to), camar);

    // Its task: its person, its end, and nothing of anybody else's.
    let told = agent.reads("my-task", "{}");
    let of = |part: &str| {
        let of = ["task", "properties", part, "values", "0"];
        of.iter().try_fold(&told, |j, k| match j {
            Json::List(of) => of.first(),
            _ => j.get(k),
        })
    };
    let person = of("uniti-base/system/for_person").and_then(|v| v.get("entity"));
    assert_eq!(person.and_then(Json::as_text), Some(sari.is().as_str()));
    let ends = of("uniti-base/system/lives_until").and_then(|v| v.get("instant"));
    let ends = ends.and_then(Json::as_text).expect("its end");
    let read = |s: &str| shared::written::instant_seconds(s).expect("an instant");
    assert_eq!(read(ends), read(at(&told, &["ends", "at"])));
    let left: i64 = at(&told, &["ends", "seconds_left"])
        .parse()
        .expect("a number");
    assert!(left > 0);
    let other = agent.refused("my-task", &format!(r#"{{"task": "{camar}"}}"#));
    assert_eq!(code(&other), "not_readable");

    // A search: the whole text first; and on its own beat.
    let began = Instant::now();
    let given = r#"{"concept": "demo/boat-hire/Boat", "text": "camar"}"#;
    let found = agent.reads("search", given);
    assert!(began.elapsed() >= Duration::from_millis(250));
    let name = |n| {
        let of = [
            "entities",
            n,
            "properties",
            "demo/boat-hire/boat_name",
            "values",
            "0",
            "text",
        ];
        at(&found, &of).to_owned()
    };
    assert_eq!([name("0"), name("1")], ["Camar", "Kecil Camar"]);
    for (tool, given) in [(BOAT, &*one), (BOAT, "{}"), ("a_b_C-read", "{}")] {
        let began = Instant::now();
        agent.calls(tool, given);
        assert!(began.elapsed() >= Duration::from_millis(50), "{tool}");
    }

    // At another time, and as known then.
    let at_time = |more: &str| format!(r#"{{"entity": "{camar}", {more}}}"#);
    let told = agent.reads(BOAT, &at_time(r#""valid": "2099-01-01""#));
    assert_eq!(at(&told, &["times", "valid"]), "2099-01-01");
    assert_eq!(
        told.get("times").and_then(|t| t.get("now")),
        Some(&Json::YesNo(false))
    );
    for before in [
        r#""valid": "2020-01-01""#,
        r#""known": "2020-01-01T00:00:00+07:00""#,
    ] {
        assert_eq!(code(&agent.refused(BOAT, &at_time(before))), "closed");
    }
    let later = at_time(r#""known": "2099-01-01T00:00:00+07:00""#);
    assert_eq!(code(&agent.refused(BOAT, &later)), "time_in_future");

    // The joint way: the same answer.
    let same = |told: &Json| told.get("entity").cloned().expect("an entity");
    let joint = format!(r#"{{"address": "demo/boat-hire/Boat", "what": "read", "with": {one}}}"#);
    let by_name = agent.reads(BOAT, &one);
    assert_eq!(same(&agent.reads("read", &joint)), same(&by_name));
    assert!(agent.has("read") && agent.has("find-tools"));
    let found = agent.reads("find-tools", r#"{"words": "boat rents"}"#);
    assert_eq!(
        at(&found, &["tools", "0", "address"]),
        "demo/boat-hire/Boat"
    );
}

#[test]
fn what_is_closed_to_an_agent_is_as_what_is_not_there() {
    let mut waiting = Vec::new();
    let name = "closed-to-it";
    let Some((sari, _)) = super::agents::with_sari_and(name, |o, founder| {
        waiting = proposing(o, founder);
    }) else {
        return;
    };
    let me = sari.is();
    let boat = boat(&sari, 1, "Camar");
    let body = format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c51", "entities": {{
            "approval": [{{"given": {{}}}}], "proposal": [{{"id": "{}", "given": {{}}}}]}}}}"#,
        waiting[0].as_str()
    );
    let (_, told) = sari.say(APPROVE, &body);
    let act = at(&told, &["link"]).strip_prefix("/confirm#act=");
    let (_, told) = sari.confirms(act.expect("its own page"));
    let approval = at(&told, &["new", "0", "id"]).to_owned();
    let agent = Agent::of(&sari);

    // An entity.
    let one = |id: &str| format!(r#"{{"entity": "{id}"}}"#);
    let not_there = agent.refused(BOAT, &one(NOBODY));
    assert_eq!(code(&not_there), "closed");
    assert_eq!(agent.refused(BOAT, &one(&me)), not_there, "it is no boat");
    assert_eq!(agent.refused(OF_BOAT, &one(NOBODY)), not_there);
    assert_eq!(agent.refused(OF_BOAT, &one(&me)), not_there);
    let by = |p: &str| format!(r#"{{"entity": "{boat}", "by": "{p}"}}"#);
    assert_eq!(agent.refused(OF_BOAT, &by("a/b/c")), not_there);

    // A tool, and a concept.
    let closed = agent.calls("uniti-base_system_Kernel-list", "{}");
    assert!(closed["error"]["code"] == -32602, "{closed}");
    assert_eq!(agent.calls("uniti-base_system_Nothing-list", "{}"), closed);
    // What it is given is not looked at first: that would tell.
    let wrong = r#"{"zanzibar": 1}"#;
    assert_eq!(agent.calls("uniti-base_system_Kernel-list", wrong), closed);
    for concept in ["uniti-base/system/Kernel", "uniti-base/system/Nothing"] {
        let joint = format!(r#"{{"address": "{concept}", "what": "list"}}"#);
        assert_eq!(agent.refused("read", &joint), not_there, "{concept}");
        let search = format!(r#"{{"concept": "{concept}", "text": "a"}}"#);
        assert_eq!(agent.refused("search", &search), not_there, "{concept}");
    }

    // What is personal, her own too: in no tool, and closed by name; and what
    // is asked by it says so, and is not told as nothing found.
    let tools = agent.tools().to_string();
    for personal in [
        "person_name",
        "uniti-base/system/email",
        "approvals/confirmation",
    ] {
        assert!(!tools.contains(personal), "{personal}");
    }
    let named =
        format!(r#"{{"entity": "{me}", "properties": ["uniti-base/system/email", "a/b/c"]}}"#);
    let told = agent.reads(PERSON, &named);
    let of = |p: &str| {
        let of = told.get("entity").and_then(|e| e.get("properties"));
        of.and_then(|of| of.get(p)).expect("said").clone()
    };
    assert_eq!(at(&of("a/b/c"), &["signal", "code"]), "closed");
    assert_eq!(of("uniti-base/system/email"), of("a/b/c"));
    let whole = format!("{:?}", agent.reads(PERSON, &one(&me)));
    assert!(!whole.contains("Sari") && !whole.contains("nusantara"));
    let search = r#"{"concept": "uniti/party/Person", "text": "sari"}"#;
    let told = agent.reads("search", search);
    assert_eq!(at(&told, &["signal", "code"]), "closed");
    assert_eq!(all(&told, &["entities"]), [""; 0]);

    // The approval is read, but not the fingerprint of what its page showed.
    let kept = "uniti-base/approvals/confirmation";
    let named = format!(r#"{{"entity": "{approval}", "properties": ["{kept}"]}}"#);
    let told = agent.reads("uniti-base_approvals_Approval-read", &named);
    let signal = ["entity", "properties", kept, "signal", "code"];
    assert_eq!(at(&told, &signal), "closed");
    let whole = agent.reads("uniti-base_approvals_Approval-read", &one(&approval));
    assert!(!format!("{whole:?}").contains("confirmation"));

    // Who it is, for whom, and under which task is never what it says.
    for says in ["person", "reader", "task", "on_behalf_of"] {
        let given = format!(r#"{{"entity": "{boat}", "{says}": "{me}"}}"#);
        assert_eq!(code(&agent.refused(BOAT, &given)), "not_readable");
    }
}

/// F-94, 3: a small question had drawn an answer of 250 MB.
#[test]
fn a_small_question_draws_no_huge_answer() {
    let Some((sari, _)) = with_sari("huge") else {
        return;
    };
    for n in 1..=10 {
        boat(&sari, n, "Camar");
    }
    let agent = Agent::of(&sari);
    let made_up = |signs: usize, sign: &str| {
        let names = (0..100).map(|n| format!(r#""{n:03}{}""#, sign.repeat(signs - 3)));
        names.collect::<Vec<_>>().join(",")
    };
    let asks = |names: &str, more: &str| format!(r#"{{"properties":[{names}]{more}}}"#);
    let long = made_up(200, "x");
    let told = agent.calls(BOATS, &asks(&long, ""));
    assert_eq!(told["result"]["isError"], false, "10 boats of 100 names");
    // A fifth of what one answer holds at most.
    let size = told.to_string().len();
    assert!(size < 1_000_000, "{size}");
    // A number is taken as well as a text: models write one.
    let few = agent.reads(BOATS, r#"{"most": 7}"#);
    assert_eq!(all(&few, &["entities"]).len(), 7);
    agent.reads(BOATS, &asks(&long, r#","most":"50""#));
    for (names, more) in [
        (&long, r#","most":"51""#),
        (&long, r#","most":500"#),
        (&made_up(201, "x"), ""),
        (&made_up(100, r"\u0001"), ""),
    ] {
        let told = agent.refused(BOATS, &asks(names, more));
        assert_eq!(code(&told), "not_readable");
    }
}

#[test]
fn a_tool_closed_meanwhile_is_refused_at_once() {
    let Some((sari, _)) = with_sari("meanwhile") else {
        return;
    };
    let budi = budi_too(&sari);
    let boat = boat(&sari, 1, "Camar");
    let (hers, his) = (Agent::of(&sari), Agent::of(&budi));
    // Each reads by the rights of its own person: who may write directly is
    // told of to administrators alone.
    let writers = "uniti-base/permissions/direct_writers";
    let tells = |of: &Agent| of.finds().iter().any(|t| t.to_string().contains(writers));
    assert!(tells(&hers) && !tells(&his));
    assert!(his.found(BOATS));
    assert_eq!(all(&his.reads(BOATS, "{}"), &["entities"]), [&*boat]);
    let person = budi.is();
    let organisation = at(
        &hers.reads("uniti-base_system_Organisation-list", "{}"),
        &["entities", "0", "id"],
    )
    .to_owned();
    // What began in a second ends in a later one (FACT-10).
    std::thread::sleep(Duration::from_millis(1100));
    let given = format!(
        r#"{{"organisation": [{{"id": "{organisation}"}}], "person": [{{"id": "{person}"}}]}}"#
    );
    let acts = |kind: &str, key: u8| {
        acts(
            &sari,
            &format!("uniti-base/permissions/{kind}"),
            key,
            &given,
        );
        std::thread::sleep(Duration::from_millis(1100));
    };
    // An administrator for a while: open at once, and closed at once.
    let asks = format!(r#"{{"properties": ["{writers}"]}}"#);
    let list = "uniti-base_system_Organisation-list";
    let shows = || {
        let told = format!("{:?}", his.reads(list, &asks));
        !told.contains(r#"Text("closed")"#)
    };
    assert!(!shows());
    acts("appoint_administrator", 7);
    assert!(tells(&his) && shows());
    acts("remove_administrator", 8);
    assert!(!tells(&his));
    // Its client may hold what it found; that is no key.
    assert!(!shows());

    // No member any more, its person has no agent here (B-25).
    acts("end_membership", 9);
    for name in [BOATS, BOAT, "find-tools"] {
        assert_eq!(his.sends(name, "{}").0, 401, "{name}");
    }
    assert!(hers.found(BOATS));
}
