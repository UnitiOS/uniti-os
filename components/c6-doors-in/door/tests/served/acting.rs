//! **What an agent proposes at `/mcp`** (F-62, F-71, F-85, F-95; D-200): the
//! link to where its person approves it, that it is read back once they have;
//! what no list tells of, and what holds back an agent that guesses.

use super::agents::{with_sari, with_sari_of};
use super::readings::Agent;
use super::*;

const PROPOSE: &str = "propose";
const RECORD_BOAT: &str = "demo/boat-hire/record_boat";
const BOATS: &str = "demo_boat-hire_Boat-list";

/// Of its own request key, as each action has.
fn key(n: u32) -> String {
    format!("00000000-0000-4000-9100-{n:012x}")
}

/// What `propose` is given for this kind.
fn with(address: &str, n: u32, entities: &str) -> String {
    format!(
        r#"{{"address": "{address}", "with": {{"request_key": "{}", "reason": "you asked",
            "entities": {entities}}}}}"#,
        key(n)
    )
}

fn a_boat(name: &str) -> String {
    format!(
        r#"{{"boat": [{{"given": {{"name": {{"text": "{name}"}}, "berth": {{"text": "A1"}},
            "seats": {{"number": "6"}}}}}}]}}"#
    )
}

/// The act of the link an answer hands on, which is whole.
fn act(sari: &Desk, told: &Json) -> String {
    let link = at(told, &["approve", "link"]);
    let page = format!("http://localhost:{}/confirm#act=", sari.to.port());
    link.strip_prefix(&page).expect("a whole link").to_owned()
}

fn outcome(told: &Json) -> &str {
    at(told, &["outcome"])
}

#[test]
fn an_agent_proposes_its_person_approves_and_it_reads_it_back() {
    let Some((sari, _)) = with_sari("proposes") else {
        return;
    };
    let claude = Agent::of(&sari);
    let found = claude.reads("find-tools", r#"{"words": "record boat"}"#);
    let found = format!("{found:?}");
    assert!(found.contains("demo_boat-hire_record_boat"), "{found}");
    assert!(claude.has(PROPOSE));

    let asked = with(RECORD_BOAT, 1, &a_boat("Camar"));
    let told = claude.reads(PROPOSE, &asked);
    assert_eq!(outcome(&told), "recorded", "{told:?}");
    let why = at(&told, &["approve", "text"]);
    assert!(why.starts_with("Only your proposal is recorded"), "{why}");
    // Nothing of it is there yet, for either of them.
    let boats = |of: &Agent| format!("{:?}", of.reads(BOATS, "{}")).contains("Camar");
    assert!(!boats(&claude));

    // The page is hers: whose it is, what it would record, and why.
    let act = act(&sari, &told);
    // Its answer lost, it sends it again with its key: not proposed twice, and
    // the link is given again.
    let again = claude.reads(PROPOSE, &asked);
    assert_eq!(outcome(&again), "first_result");
    assert_eq!(self::act(&sari, &again), act);
    assert_eq!(
        at(&again, &["new", "0", "id"]),
        at(&told, &["new", "0", "id"])
    );
    let page = sari.shown(&act);
    assert_eq!(at(&page, &["proposal", "agent", "name"]), "C");
    assert_eq!(at(&page, &["proposal", "reason"]), "you asked");
    let (_, done) = sari.confirms(&act);
    assert_eq!(
        at(&done, &["carried_out", "outcome"]),
        "recorded",
        "{done:?}"
    );
    assert!(boats(&claude), "it reads it back");

    // Sent again once approved, there is no link to give; and by its own name
    // it is proposed as by the joint way.
    let again = claude.reads(PROPOSE, &asked);
    assert_eq!(outcome(&again), "first_result");
    assert!(at(&again, &["approve", "text"]).contains("has approved it"));
    assert!(again.get("approve").expect("told").get("link").is_none());
    let own = format!(
        r#"{{"request_key": "{}", "entities": {}}}"#,
        key(2),
        a_boat("Elang")
    );
    let told = claude.reads("demo_boat-hire_record_boat", &own);
    assert_eq!(outcome(&told), "recorded", "{told:?}");

    // Another person's client opens nothing of it.
    let theirs = budi_too(&sari);
    let show = format!(r#"{{"act": "{}"}}"#, self::act(&sari, &told));
    assert_eq!(
        theirs.code("/confirm/show", &show),
        (404, "closed".to_owned())
    );
}

/// Twenty links of theirs wait for her, and the oldest makes room: what she
/// began herself stays, and the proposal has a new link when it is asked for.
#[test]
fn proposals_push_out_no_act_of_hers_and_one_without_a_link_gets_another() {
    let Some((sari, _)) = with_sari("proposes-many") else {
        return;
    };
    let claude = Agent::of(&sari);
    let eko = sari.records(42, "Eko");
    let hers = sari.to_invite(40, &eko);
    let asked = with(RECORD_BOAT, 1, &a_boat("Camar"));
    let told = claude.reads(PROPOSE, &asked);
    let first = act(&sari, &told);
    for n in 2..=21 {
        std::thread::sleep(Duration::from_millis(60));
        let told = claude.reads(
            PROPOSE,
            &with(RECORD_BOAT, n, &a_boat(&format!("Boat {n}"))),
        );
        assert_eq!(outcome(&told), "recorded", "{told:?}");
    }
    sari.shown(&hers);
    let show = format!(r#"{{"act": "{first}"}}"#);
    assert_eq!(
        sari.code("/confirm/show", &show),
        (404, "closed".to_owned())
    );

    // Its agent sends it again; or she opens it and approves it there.
    let again = act(&sari, &claude.reads(PROPOSE, &asked));
    assert_eq!(at(&sari.shown(&again), &["proposal", "agent", "name"]), "C");
    let body = format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c41",
            "entities": {{"proposal": [{{"id": "{}"}}]}}}}"#,
        at(&told, &["new", "0", "id"])
    );
    let (status, link) = sari.say(APPROVE, &body);
    assert_eq!(status, 200, "{link:?}");
    let own = at(&link, &["link"]).strip_prefix("/confirm#act=");
    let (_, done) = sari.confirms(own.expect("its own page"));
    assert_eq!(at(&done, &["carried_out", "outcome"]), "recorded");
}

#[test]
fn a_new_persons_name_is_proposed_and_one_there_is_not_changed() {
    let Some((sari, _)) = with_sari("proposes-person") else {
        return;
    };
    let claude = Agent::of(&sari);
    let dewi = r#"{"person": [{"given": {"name": {"text": "Dewi"}}}]}"#;
    let told = claude.reads(PROPOSE, &with("uniti-base/system/record_person", 1, dewi));
    let (_, done) = sari.confirms(&act(&sari, &told));
    let dewi = at(&done, &["carried_out", "new", "0", "id"]).to_owned();

    // F-71: rejected as closed, whether the value is what is there or not, so
    // that it learns nothing by guessing.
    let change = "uniti-base/system/change_person";
    let renames = |n, name: &str| {
        let of = format!(
            r#"{{"person": [{{"id": "{dewi}", "given": {{"name": {{"text": "{name}"}}}}}}]}}"#
        );
        let told = claude.refused(PROPOSE, &with(change, n, &of));
        assert_eq!(outcome(&told), "rejected", "{told:?}");
        assert!(told.get("approve").is_none());
        assert_eq!(at(&told, &["reasons", "0", "name"]), "closed");
        at(&told, &["reasons", "0", "message", "text"]).to_owned()
    };
    let (right, wrong) = (renames(2, "Dewi"), renames(3, "Ayu"));
    assert_eq!(right, wrong);
    assert!(!right.contains("Dewi"), "{right}");
    assert!(claude.finds().iter().all(|t| t["address"] != change));
}

#[test]
fn what_no_agent_may_do_is_rejected_and_what_is_not_there_is_not_told_of() {
    let Some((sari, _)) = with_sari("proposes-not") else {
        return;
    };
    let claude = Agent::of(&sari);
    let told = claude.reads(PROPOSE, &with(RECORD_BOAT, 1, &a_boat("Camar")));
    let waits = at(&told, &["new", "0", "id"]).to_owned();

    // It approves nothing (F-62): that kind holds what no reader is shown
    // (F-66), and is as one that is not there. The others, the write gate
    // rejects.
    let all = claude.finds();
    let approve = format!(r#"{{"proposal": [{{"id": "{waits}"}}]}}"#);
    let kinds = [
        ("uniti-base/approvals/approve", &*approve, "closed"),
        ("uniti-base/approvals/propose", "{}", "rejected"),
        ("uniti-base/system/revoke_passkey", "{}", "rejected"),
        ("uniti-base/permissions/found", "{}", "rejected"),
    ];
    for (n, (kind, entities, is)) in (2..).zip(kinds) {
        assert!(all.iter().all(|t| t["address"] != kind), "{kind} is listed");
        let told = claude.refused(PROPOSE, &with(kind, n, entities));
        assert_eq!(outcome(&told), is, "{kind}: {told:?}");
    }
    let boats = format!("{:?}", claude.reads(BOATS, "{}"));
    assert!(!boats.contains("Camar"), "{boats}");

    // One that is not there is as one closed to it; and by a name of its own
    // it is no tool.
    let none = claude.refused(PROPOSE, &with("demo/boat-hire/sink", 9, "{}"));
    assert_eq!(at(&none, &["code"]), "closed");
    let none = claude.calls("demo_boat-hire_sink", "{}");
    assert_eq!(none["error"]["code"], -32602, "{none}");

    // A thousand facts, and no more (F-95).
    let one = r#"{"id": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c99", "given": {"name": {"text": "x"}}}"#;
    let many = format!(r#"{{"boat": [{}]}}"#, vec![one; 1001].join(","));
    let over = claude.refused(PROPOSE, &with(RECORD_BOAT, 10, &many));
    assert_eq!(at(&over, &["code"]), "too_large");
    let not = claude.refused(PROPOSE, &format!(r#"{{"address": "{RECORD_BOAT}"}}"#));
    assert_eq!(at(&not, &["code"]), "not_readable");
}

/// The limits of mechanism (C6): what slows guessing through a rule.
#[test]
fn an_agent_rejected_again_and_again_is_held_back_and_its_person_is_not() {
    let Some((sari, _)) = with_sari("proposes-held") else {
        return;
    };
    // Two of her agents are counted as one.
    let agents = [Agent::of(&sari), Agent::of(&sari)];
    let wrong = r#"{"boat": [{"given": {"name": {"text": "x"}, "seats": {"text": "six"}}}]}"#;
    let (mut rejected, mut n, since) = (0, 0, Instant::now());
    let held = loop {
        n += 1;
        assert!(rejected <= 100, "never held back");
        let claude = &agents[n as usize % 2];
        let (refused, told) = claude.told(PROPOSE, &with(RECORD_BOAT, n, wrong));
        match told.get("code").and_then(Json::as_text) {
            None => {
                assert!(refused, "an error of the tool's");
                assert_eq!(outcome(&told), "rejected");
                rejected += 1;
            }
            Some("rate_limit") => {}
            Some("held_back") => break told,
            _ => panic!("{told:?}"),
        }
        assert!(since.elapsed() < Duration::from_secs(300), "too slow");
        std::thread::sleep(Duration::from_millis(60));
    };
    assert_eq!(rejected, 100);
    assert!(held.get("wait").is_some(), "{held:?}");
    // A right one too; but it still reads, and she still records.
    for claude in &agents {
        let told = claude.refused(PROPOSE, &with(RECORD_BOAT, 900, &a_boat("Camar")));
        assert_eq!(at(&told, &["code"]), "held_back");
        claude.reads(BOATS, "{}");
    }
    super::readings::boat(&sari, 1, "Hers");
}

#[test]
fn a_proposal_broken_off_is_not_known_and_recorded_once() {
    let Some((sari, faults)) = with_sari("proposes-broken") else {
        return;
    };
    let claude = Agent::of(&sari);
    let asked = with(RECORD_BOAT, 1, &a_boat("Camar"));
    // Its token is known by then, which is asked of identity first.
    claude.reads("my-task", "{}");
    faults.breaks.store(true, SeqCst);
    // It was recorded, and the server cannot say so (F-32).
    let (status, answer) = claude.sends(PROPOSE, &asked);
    assert_eq!(status, 503);
    assert!(answer.contains("recording_unknown"), "{answer}");
    let again = until_open(|| {
        let (status, answer) = claude.sends(PROPOSE, &asked);
        let answer: serde_json::Value = serde_json::from_str(&answer).expect("JSON");
        if status != 200 {
            let of = answer["error"]["data"].to_string();
            return (status, shared::json::read(&of).expect("our JSON"));
        }
        let told = answer["result"]["content"][0]["text"].as_str();
        (
            status,
            shared::json::read(told.expect("told")).expect("our JSON"),
        )
    });
    assert_eq!(outcome(&again), "first_result");
    // The link it never got is in the answer to the second.
    sari.shown(&act(&sari, &again));
}

/// The kinds of action "find tools" finds for an agent, by their addresses.
fn kinds(of: &Agent) -> Vec<String> {
    let mut all = of.finds();
    all.retain(|t| t["what"] == "propose");
    let all = all.iter().map(|t| t["address"].as_str());
    all.map(|a| a.expect("an address").to_owned()).collect()
}

/// A list tells only of what may be asked for: what its person may surely not
/// do is left out (F-96), and follows what is recorded.
#[test]
fn an_agent_is_told_of_the_kinds_its_person_may_do() {
    let Some((sari, _)) = with_sari("kinds") else {
        return;
    };
    let budi = budi_too(&sari);
    let theirs = Agent::of(&budi);
    let member = ["demo/boat-hire/record_return", "demo/boat-hire/rent_out"];
    assert_eq!(kinds(&theirs), member);
    // The list is no guard: what is not in it is judged when it is sent.
    let told = theirs.refused(PROPOSE, &with(RECORD_BOAT, 1, &a_boat("Camar")));
    assert_eq!(outcome(&told), "rejected", "{told:?}");

    let all = [
        "demo/boat-hire/change_boat_state",
        "demo/boat-hire/record_boat",
        "demo/boat-hire/record_return",
        "demo/boat-hire/rent_out",
        "uniti-base/permissions/add_member",
        "uniti-base/permissions/allow_direct_writing",
        "uniti-base/permissions/appoint_administrator",
        "uniti-base/permissions/end_direct_writing",
        "uniti-base/permissions/end_membership",
        "uniti-base/permissions/remove_administrator",
        "uniti-base/permissions/withdraw_appointment",
        "uniti-base/permissions/withdraw_direct_writing",
        "uniti-base/permissions/withdraw_membership",
        "uniti-base/system/change_setting",
        "uniti-base/system/correct_value",
        "uniti-base/system/record_person",
        "uniti-base/system/retract_value",
    ];
    assert_eq!(kinds(&Agent::of(&sari)), all);
    // An administrator from now on, they may do the same, and at once.
    let page = r#"{"page": {"model": "uniti-base/system/Organisation"}}"#;
    let (_, page) = sari.say("/api/page", page);
    let organisation = at(&page, &["regions", "rows", "0", "entity"]);
    let appoints = format!(
        r#"{{"request_key": "{}", "entities": {{"organisation": [{{"id": "{organisation}"}}],
            "person": [{{"id": "{}"}}]}}}}"#,
        key(2),
        budi.is()
    );
    let path = "/api/action/uniti-base/permissions/appoint_administrator";
    let (_, told) = sari.say(path, &appoints);
    assert_eq!(outcome(&told), "recorded", "{told:?}");
    assert_eq!(kinds(&theirs), all);
}

/// A list of a concept holds those of one below it, for a person and for
/// their agent.
#[test]
fn a_list_at_the_doors_holds_those_of_a_concept_below() {
    let Some(mut documents) = documents() else {
        return;
    };
    let hire = r#""module": "demo/boat-hire""#;
    let hire = documents.iter_mut().find(|d| d.contains(hire));
    let hire = hire.expect("the boat hire");
    let mut of: serde_json::Value = serde_json::from_str(hire).expect("JSON");
    let content = &mut of["content"];
    let mut sails = content["Boat"].clone();
    sails["parent"] = "Boat".into();
    sails.as_object_mut().expect("a concept").remove("title");
    let mut records = content["record_boat"].clone();
    records["entities"]["boat"]["concept"] = "SailBoat".into();
    content["SailBoat"] = sails;
    content["record_sail_boat"] = records;
    *hire = of.to_string();
    let (sari, _) = with_sari_of(documents, "below", |_, _| {});
    let camar = super::readings::boat(&sari, 1, "Camar");
    let sent = with("demo/boat-hire/record_sail_boat", 2, &a_boat("Layar"));
    let sent: serde_json::Value = serde_json::from_str(&sent).expect("JSON");
    let path = "/api/action/demo/boat-hire/record_sail_boat";
    let (_, told) = sari.say(path, &sent["with"].to_string());
    assert_eq!(outcome(&told), "recorded", "{told:?}");
    let layar = at(&told, &["new", "0", "id"]).to_owned();

    let claude = Agent::of(&sari);
    let page = r#"{"page": {"model": "demo/boat-hire/Boat"}}"#;
    for list in [
        claude.reads(BOATS, "{}"),
        sari.say("/api/list/demo/boat-hire/Boat", "{}").1,
        sari.say("/api/page", page).1,
    ] {
        let list = format!("{list:?}");
        assert!(list.contains(&camar) && list.contains(&layar), "{list}");
    }
    let below = claude.reads("demo_boat-hire_SailBoat-list", "{}");
    let below = format!("{below:?}");
    assert!(!below.contains(&camar) && below.contains(&layar), "{below}");
}

/// What is told of a proposal is judged for its agent, not for the person: no
/// installed rule closes to agents alone what a kind fixes, so one is added.
#[test]
fn a_rejection_names_nothing_that_is_open_to_the_person_alone() {
    let Some(mut documents) = documents() else {
        return;
    };
    let rule = r#""content": {"closed_to_agents": {"form": "read_rule", "closes": true,
        "applies_to": {"concept": "Rental", "properties": ["returned"]},
        "label": {"en": "Closed to agents"},
        "definition": {"en": "Whether a boat is back, to people alone."},
        "condition": {"op": "in", "a": {"op": "reader"}, "b": {"op": "call", "name": "all",
            "args": [{"op": "name", "name": "Agent"}]}}},"#;
    let hire = r#""module": "demo/boat-hire""#;
    let hire = documents.iter_mut().find(|d| d.contains(hire));
    let hire = hire.expect("the boat hire");
    *hire = hire.replacen(r#""content": {"#, rule, 1);
    let (sari, _) = with_sari_of(documents, "names-nothing", |_, _| {});
    let camar = super::readings::boat(&sari, 1, "Camar");
    let rents = format!(
        r#"{{"request_key": "{}", "entities": {{"rental": [{{"given": {{
            "boat": {{"entity": "{camar}"}}, "from": {{"date": "2026-12-01"}},
            "until": {{"date": "2026-12-02"}}}}}}]}}}}"#,
        key(2)
    );
    let (_, told) = sari.say("/api/action/demo/boat-hire/rent_out", &rents);
    let rental = at(&told, &["new", "0", "id"]);
    let back = with(
        "demo/boat-hire/record_return",
        3,
        &format!(r#"{{"rental": [{{"id": "{rental}"}}]}}"#),
    );
    let told = Agent::of(&sari).refused(PROPOSE, &back);
    let reason = |path: &[&str]| at(&told, &[&["reasons", "0"], path].concat()).to_owned();
    assert_eq!(reason(&["name"]), "closed");
    assert_eq!(reason(&["entity"]), rental);
    // Its time is a value's, and the value is closed to the agent.
    assert_eq!(reason(&["at", "signal"]), "closed");
    // It is there for her.
    let rentals = r#"{"page": {"model": "demo/boat-hire/Rental"}}"#;
    let (_, page) = sari.say("/api/page", rentals);
    assert!(format!("{page:?}").contains("demo/boat-hire/returned"));
}
