//! **What the write gate says a person may surely not do, it refuses,
//! whatever they send** (its door 4; F-96, 4) — and what they can do, it does
//! not name. Over every kind of the base modules and of boat hire, for every
//! kind of reader, each kind sent in more than one way. The same is asked of
//! every step of the stories (`stories.rs`) and of every call of the samples
//! (the examples' own tests).

#[allow(dead_code)]
mod nusantara;
mod package;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use kernel::{Id, Kernel, Time, Value, door_9, door_13};
use module_lifecycle::door_2::{Founding, trial};
use module_lifecycle::start;
use reactions_and_clock::door_1 as the_clock;
use shared::json::{Json, read};
use write_gate::door_1::{
    After, By, CONFIRMED, Call, Content, One, Part, Proposes, Sent, identifier, submit,
};
use write_gate::{Answer, Source, door_4};

use nusantara::{NINE, Nusantara};
use package::{folder, package, store, text};

const BOATS: &str = "demo/boat-hire/";
const RIGHTS: &str = "uniti-base/permissions/";
const SYSTEM: &str = "uniti-base/system/";
const APPROVALS: &str = "uniti-base/approvals/";
const HOUR: i64 = 60 * 60;

/// What only a member may do, and as themselves: no agent for them.
const ALLOW: &str = "uniti-base/system/allow_client";
/// What only an administrator may do.
const ADMINISTRATORS: [&str; 18] = [
    "demo/boat-hire/change_boat_state",
    "demo/boat-hire/record_boat",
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
    "uniti-base/system/correct_time_zone",
    "uniti-base/system/correct_value",
    "uniti-base/system/invite",
    "uniti-base/system/mark_client_kind",
    "uniti-base/system/record_person",
    "uniti-base/system/retract_value",
];

fn demo() -> Vec<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content/demo");
    let files = std::fs::read_dir(folder).expect("the demo's modules");
    let files = files.map(|f| f.expect("a file").path());
    let json = files.filter(|p| p.extension().is_some_and(|x| x == "json"));
    json.map(|p| std::fs::read_to_string(p).expect("a document"))
        .collect()
}

fn existing(id: &Id) -> One {
    given(Some(id), vec![])
}

fn given(id: Option<&Id>, parts: Vec<(&str, Part)>) -> One {
    One {
        id: id.cloned(),
        given: parts.into_iter().map(|(k, v)| (k.to_owned(), v)).collect(),
        ..One::default()
    }
}

fn words(s: &str) -> Part {
    Part::Value(text(s))
}

fn who(id: &Id) -> Part {
    Part::Value(Value::Reference(id.clone()))
}

fn choice(address: String) -> Part {
    Part::Value(Value::Choice(address))
}

fn number(n: &str) -> Part {
    Part::Value(Value::Number {
        number: n.into(),
        unit: None,
    })
}

fn day(d: &str) -> Part {
    Part::Value(Value::Date(d.into()))
}

fn call(kind: &str, entities: Vec<(&str, One)>) -> Call {
    let entities = entities.into_iter();
    Call {
        kind: kind.to_owned(),
        valid: None,
        entities: entities.map(|(k, one)| (k.to_owned(), vec![one])).collect(),
    }
}

/// Nusantara with boat hire, and those who are there.
struct World {
    n: Nusantara,
    sari: Id,
    /// A second administrator.
    eko: Id,
    rina: Id,
    /// A member who may add facts directly.
    dewi: Id,
    /// A member once.
    tom: Id,
    /// Known, and never a member.
    budi: Id,
    claude: Id,
    tasks: BTreeMap<&'static str, Id>,
    things: BTreeMap<&'static str, Id>,
}

impl World {
    fn begun(name: &str) -> Option<(World, BTreeSet<String>)> {
        let mut documents = package()?;
        documents.extend(demo());
        let mut kinds = BTreeSet::new();
        for d in &documents {
            let d = read(d).expect("a document");
            let module = d.get("module").and_then(Json::as_text).expect("a name");
            let cards = d.get("content").and_then(Json::as_object);
            let is = |c: &Json| c.get("form").and_then(Json::as_text) == Some("action_kind");
            let of = cards.unwrap_or_default().iter().filter(|(_, c)| is(c));
            kinds.extend(of.map(|(name, _)| format!("{module}/{name}")));
        }
        let at = folder(name);
        let graph = &*Box::leak(Box::new(store(&at, &documents)));
        let sets = start::sets(graph);
        let kernel = door_9::birth(&at.join("kernel"), door_9::Kind::Test, "+00:00");
        let mut kernel = kernel.expect("a kernel");
        let founding = Founding {
            name: "PT Nusantara Sejahtera".into(),
            time_zone: "+07:00".into(),
            founder_name: "Sari Wulandari".into(),
            founder_email: Some("sari@nusantara.example".into()),
            shell: "https://shell.example".into(),
        };
        let clock = the_clock::set(NINE);
        let of = "demo/trial@v1";
        let born = trial(&mut kernel, graph, &sets, &clock, &founding, of).expect("born");
        let sari = born.founder.clone();
        let mut n = Nusantara {
            at,
            kernel,
            graph,
            sets,
            born,
            now: NINE,
            key: None,
        };
        let mut person = |name: &str, roles: &[&str]| {
            let id = n.person(name, &format!("{name}@nusantara.example"));
            for role in roles {
                n.role(role, &id);
            }
            id
        };
        let eko = person("Eko", &["add_member", "appoint_administrator"]);
        let rina = person("Rina", &["add_member"]);
        let dewi = person("Dewi", &["add_member", "allow_direct_writing"]);
        let tom = person("Tom", &["add_member"]);
        let budi = person("Budi", &[]);
        let mut w = World {
            n,
            claude: sari.clone(),
            sari: sari.clone(),
            eko,
            rina: rina.clone(),
            dewi,
            tom: tom.clone(),
            budi,
            tasks: BTreeMap::new(),
            things: BTreeMap::new(),
        };
        w.fills();
        w.n.role("end_membership", &tom);
        Some((w, kinds))
    }

    /// Boats, rentals, passkeys, clients, and what waits for approval.
    fn fills(&mut self) {
        let (sari, rina, tom) = (self.sari.clone(), self.rina.clone(), self.tom.clone());
        for (name, berth) in [("boat", "A1"), ("other_boat", "A2")] {
            let new = self.done(&sari, None, self.boat(name, berth));
            self.things.insert(name, new[0].1.clone());
        }
        for (name, boat) in [("rental", "boat"), ("other_rental", "other_boat")] {
            let boat = self.things[boat].clone();
            let new = self.done(&rina, None, rental(&boat, ("2026-12-01", "2026-12-02")));
            self.things.insert(name, new[0].1.clone());
        }
        for (holder, name) in [(&sari, "passkey_of_sari"), (&rina, "passkey_of_rina")] {
            let invited = given(None, vec![("person", who(holder))]);
            let kind = format!("{SYSTEM}invite");
            let new = self.done(&sari, None, call(&kind, vec![("invitation", invited)]));
            let invitation = new[0].1.clone();
            let new = self.done(holder, None, passkey(&invitation, name));
            self.things.insert(name, new[0].1.clone());
            let invited = given(None, vec![("person", who(holder))]);
            let new = self.done(&sari, None, call(&kind, vec![("invitation", invited)]));
            let name = if *holder == sari {
                "for_sari"
            } else {
                "for_rina"
            };
            self.things.insert(name, new[0].1.clone());
        }
        let new = self.done(&sari, None, allows("Claude", None));
        let of = |role: &str| {
            let found = new.iter().find(|(name, _)| name == role);
            found.expect("made").1.clone()
        };
        let (client, agent) = (of("client"), of("agent"));
        self.tasks.insert("sari", of("task"));
        for (name, person) in [("rina", &rina), ("tom", &tom)] {
            let new = self.done(person, None, allows("Claude", Some((&client, &agent))));
            self.tasks.insert(name, new[0].1.clone());
        }
        self.claude = agent;
        self.things.insert("client", client);
        let task = self.tasks["sari"].clone();
        let claude = self.claude.clone();
        let boat = self.boat("proposed", "A9");
        let new = self.done(&claude, Some(&task), boat);
        self.things.insert("proposal", new[0].1.clone());
    }

    fn boat(&self, name: &str, berth: &str) -> Call {
        let parts = vec![
            ("name", words(name)),
            ("berth", words(berth)),
            ("seats", number("4")),
        ];
        let kind = format!("{BOATS}record_boat");
        call(&kind, vec![("boat", given(None, parts))])
    }

    fn send(&mut self, actor: &Id, task: Option<&Id>, call: Call) -> Answer {
        self.n.now += 60;
        let clock = the_clock::set(self.n.now);
        let by = match task {
            None if CONFIRMED.contains(&call.kind.as_str()) => By::Identity,
            _ => By::Doors,
        };
        let content = match task {
            None => Content::Call(call),
            Some(_) => Content::Propose(Box::new(Proposes {
                call,
                reason: Some("a test".into()),
                ..Proposes::default()
            })),
        };
        let sent = Sent {
            actor: actor.clone(),
            task: task.cloned(),
            approver: None,
            source: "test".into(),
            request_key: None,
            name: None,
            reason: task.is_none().then(|| "a test".into()),
            confidence: None,
            authority: None,
            attachments: Vec::new(),
            content,
        };
        let n = &mut self.n;
        let (sent, after) = ([sent], After::Stop);
        let mut told = submit(&mut n.kernel, n.graph, &n.sets, &clock, &by, &sent, after);
        told.pop().expect("one answer")
    }

    /// Recorded: what it made.
    fn done(&mut self, actor: &Id, task: Option<&Id>, call: Call) -> Vec<(String, Id)> {
        let kind = call.kind.clone();
        assert!(!self.may_not(actor, task).contains_key(&kind), "{kind}");
        match self.send(actor, task, call) {
            Answer::Recorded(r) => r.new,
            other => panic!("{kind}: {other:?}"),
        }
    }

    fn may_not(&self, actor: &Id, task: Option<&Id>) -> BTreeMap<String, Vec<String>> {
        let clock = the_clock::set(self.n.now + 60);
        let n = &self.n;
        let told = door_4::may_not(&n.kernel, n.graph, &n.sets, &clock, (actor, task));
        let told = told.expect("known");
        for reason in told.values().flatten() {
            assert!(!reason.message.is_empty(), "{reason:?}");
        }
        let by = |all: Vec<_>| all.iter().map(source).collect();
        told.into_iter()
            .map(|(kind, all)| (kind, by(all)))
            .collect()
    }

    /// Ways to send a kind that are right in all but who sends it; the first
    /// is recorded, sent by an administrator.
    fn ways(&self, kind: &str) -> Vec<Call> {
        let t = |name: &str| &self.things[name];
        let of = |role: &str, ones: Vec<One>| -> Vec<Call> {
            let ones = ones.into_iter();
            ones.map(|one| call(kind, vec![(role, one)])).collect()
        };
        let organisation = &self.n.born.organisation;
        let person = |of: [&Id; 2]| -> Vec<Call> {
            let one = |p| {
                vec![
                    ("organisation", existing(organisation)),
                    ("person", existing(p)),
                ]
            };
            of.into_iter().map(|p| call(kind, one(p))).collect()
        };
        let named = |id: &Id, part: &str, property: &str, value: Option<Value>| {
            let part = (part, Part::Of(property.to_owned(), value));
            given(Some(id), vec![part])
        };
        let other = [&self.eko, &self.rina, &self.dewi, &self.budi, &self.tom];
        let [eko, rina, dewi, budi, tom] = other;
        let (name, mail) = (format!("{SYSTEM}person_name"), format!("{SYSTEM}email"));
        if let Some(role) = kind.strip_prefix(RIGHTS) {
            return match role {
                "add_member" => person([budi, tom]),
                "appoint_administrator" => person([rina, dewi]),
                "allow_direct_writing" => person([rina, eko]),
                "end_direct_writing" | "withdraw_direct_writing" => person([dewi, eko]),
                "end_membership" => person([rina, dewi]),
                "withdraw_membership" => person([dewi, rina]),
                "remove_administrator" | "withdraw_appointment" => person([eko, &self.sari]),
                // Of the birth alone, whoever asks.
                "found" => vec![],
                other => panic!("no way to send {other}"),
            };
        }
        if let Some(of_boats) = kind.strip_prefix(BOATS) {
            let state = |s: &str| {
                let to = choice(format!("{BOATS}{s}"));
                given(Some(t("other_boat")), vec![("state", to)])
            };
            return match of_boats {
                "record_boat" => vec![self.boat("third", "B1"), self.boat("fourth", "B2")],
                "change_boat_state" => of("boat", vec![state("under_repair"), state("ready")]),
                "rent_out" => vec![
                    rental(t("boat"), ("2027-01-01", "2027-01-02")),
                    rental(t("boat"), ("2027-02-01", "2027-02-02")),
                ],
                "record_return" => of(
                    "rental",
                    vec![existing(t("rental")), existing(t("other_rental"))],
                ),
                other => panic!("no way to send {other}"),
            };
        }
        if let Some(of_approval) = kind.strip_prefix(APPROVALS) {
            let approval = given(None, vec![("confirmation", words("sha256:1"))]);
            let parts = vec![
                ("approval", approval),
                ("proposal", existing(t("proposal"))),
            ];
            return match of_approval {
                "approve" => vec![call(kind, parts)],
                // Sent as itself by nobody (F-11).
                "propose" => vec![],
                other => panic!("no way to send {other}"),
            };
        }
        match kind.strip_prefix(SYSTEM).expect("a kind of a module known") {
            "change_setting" => {
                let to = |l: &str| {
                    let property = format!("{SYSTEM}language");
                    named(organisation, "setting", &property, Some(text(l)))
                };
                of("subject", vec![to("en"), to("id")])
            }
            "correct_time_zone" => {
                let to = |z: &str| given(Some(organisation), vec![("time_zone", words(z))]);
                of("organisation", vec![to("+08:00"), to("+09:00")])
            }
            "correct_value" => {
                let to = |who, of: &str, v: &str| named(who, "value", of, Some(text(v)));
                let ways = vec![
                    to(budi, &name, "Budi S"),
                    to(rina, &mail, "r@nusantara.example"),
                    named(
                        t("other_boat"),
                        "value",
                        &format!("{BOATS}berth"),
                        Some(text("C3")),
                    ),
                ];
                of("subject", ways)
            }
            "retract_value" => {
                let member = format!("{SYSTEM}members");
                let rina = Some(Value::Reference(rina.clone()));
                let ways = vec![
                    named(budi, "value", &mail, None),
                    named(tom, "value", &mail, Some(text("Tom@nusantara.example"))),
                    named(organisation, "value", &member, rina),
                ];
                of("subject", ways)
            }
            "invite" => {
                let of_one = |p| given(None, vec![("person", who(p))]);
                of("invitation", vec![of_one(budi), of_one(dewi)])
            }
            "mark_client_kind" => {
                let to = |k: &str| {
                    let to = choice(format!("{SYSTEM}{k}"));
                    given(Some(t("client")), vec![("kind", to)])
                };
                of("client", vec![to("agent_platform"), to("own_application")])
            }
            "record_person" => {
                let of_one = vec![("name", words("Ana"))];
                let of_other = vec![("name", words("Ari")), ("email", words("a@else.example"))];
                of("person", vec![given(None, of_one), given(None, of_other)])
            }
            "change_person" => {
                let to = |p, of: &str| given(Some(p), vec![(of, words("id"))]);
                of(
                    "person",
                    vec![to(&self.sari, "own_language"), to(rina, "name")],
                )
            }
            "register_passkey" => vec![passkey(t("for_sari"), "third")],
            "revoke_passkey" => of("passkey", vec![existing(t("passkey_of_sari"))]),
            "allow_client" => vec![
                allows("Other", None),
                allows("Claude", Some((t("client"), &self.claude))),
            ],
            other => panic!("no way to send {other}"),
        }
    }
}

fn rental(boat: &Id, (from, until): (&str, &str)) -> Call {
    let parts = vec![
        ("boat", who(boat)),
        ("from", day(from)),
        ("until", day(until)),
    ];
    let kind = format!("{BOATS}rent_out");
    call(&kind, vec![("rental", given(None, parts))])
}

fn passkey(invitation: &Id, handle: &str) -> Call {
    let key = given(None, vec![("handle", words(handle))]);
    let parts = vec![("invitation", existing(invitation)), ("passkey", key)];
    call(&format!("{SYSTEM}register_passkey"), parts)
}

fn allows(name: &str, known: Option<(&Id, &Id)>) -> Call {
    let until = shared::written::write_instant(NINE + 8 * HOUR, 7 * HOUR).expect("an instant");
    let task = given(
        None,
        vec![("lives_until", Part::Value(Value::Instant(until)))],
    );
    let (client, agent) = match known {
        Some((client, agent)) => (existing(client), existing(agent)),
        None => {
            let address = words(&format!("https://{name}.example"));
            let client = vec![("client_name", words(name)), ("identifier", address)];
            let agent = vec![("agent_name", words(name))];
            let (mut client, mut agent) = (given(None, client), given(None, agent));
            (client.new, agent.new) = (true, true);
            (client, agent)
        }
    };
    let parts = vec![("client", client), ("agent", agent), ("task", task)];
    call(&format!("{SYSTEM}allow_client"), parts)
}

fn source(r: &write_gate::Reason) -> String {
    match &r.by {
        Source::Constraint { address, .. } => address.clone(),
        Source::Rule(rule) => (*rule).to_owned(),
        Source::Code(code) => code.word().to_owned(),
    }
}

fn at(seconds: i64) -> Time {
    let written = shared::written::write_instant(seconds, 7 * HOUR).expect("an instant");
    Time::parse(&written).expect("a time")
}

fn last(kernel: &Kernel) -> u64 {
    door_13::state(kernel).last
}

#[test]
fn what_is_surely_not_allowed_is_refused_whatever_is_sent() {
    let Some((mut w, kinds)) = World::begun("who-may") else {
        return;
    };
    let claude = w.claude.clone();
    let task = |of: &str| Some(w.tasks[of].clone());
    let readers = [
        ("Sari, an administrator", w.sari.clone(), None, false),
        ("Eko, another", w.eko.clone(), None, false),
        ("Rina, a member", w.rina.clone(), None, true),
        ("Dewi, who adds facts directly", w.dewi.clone(), None, true),
        ("Tom, a member once", w.tom.clone(), None, true),
        ("Budi, never one", w.budi.clone(), None, true),
        ("Claude, for Sari", claude.clone(), task("sari"), false),
        ("Claude, for Rina", claude.clone(), task("rina"), true),
        ("Claude, for Tom", claude.clone(), task("tom"), true),
    ];
    let before = last(&w.n.kernel);
    let mut refused = 0;
    for (name, actor, task, not_all) in &readers {
        let named = w.may_not(actor, task.as_ref());
        // What all of them may do is what no rule asks a role for.
        let expected = if *not_all { &ADMINISTRATORS[..] } else { &[] };
        let mut expected: BTreeSet<String> = expected.iter().map(|k| (*k).to_owned()).collect();
        // A rental is a member's.
        if name.starts_with("Tom") || name.starts_with("Budi") || name.ends_with("Tom") {
            expected.extend(["rent_out", "record_return"].map(|k| format!("{BOATS}{k}")));
            expected.insert(ALLOW.to_owned());
        }
        if task.is_some() {
            expected.insert(ALLOW.to_owned());
        }
        let got: BTreeSet<String> = named.keys().cloned().collect();
        assert_eq!(got, expected, "{name}");
        for (kind, by) in &named {
            assert!(kinds.contains(kind));
            let ways = w.ways(kind);
            assert!(ways.len() > 1, "{kind}: one way tells little");
            let mut so = false;
            // As it is, and as of earlier and of later.
            for valid in [None, Some(at(NINE + HOUR / 2)), Some(at(NINE + 24 * HOUR))] {
                for way in &ways {
                    let mut way = way.clone();
                    way.valid = valid.clone();
                    // Refused, it changed nothing: the next is sent at the
                    // same time, the task still alive.
                    let now = w.n.now;
                    let answer = w.send(actor, task.as_ref(), way);
                    w.n.now = now;
                    let Answer::Rejected(r) = &answer else {
                        panic!("{name}, {kind}: {answer:?}");
                    };
                    refused += 1;
                    let said: Vec<String> = r.reasons.iter().map(source).collect();
                    so |= by.iter().all(|b| said.contains(b));
                    // An agent is refused before the rules what its person
                    // does not see, and what identity alone submits.
                    let earlier = ["not_there", "closed", "not_confirmed"];
                    let earlier = |s: &String| earlier.contains(&s.as_str());
                    so |= task.is_some() && said.iter().any(earlier);
                }
            }
            // For what is said, and not for how it was sent.
            assert!(so, "{name}, {kind}: never refused by {by:?}");
        }
    }
    assert_eq!(last(&w.n.kernel), before, "nothing was recorded");
    assert!(refused > 600, "{refused}");
    let _ = std::fs::remove_dir_all(&w.n.at);
}

/// `done` holds each to it: what is recorded was not named before.
#[test]
fn what_can_be_done_is_never_named() {
    let Some((mut w, mut kinds)) = World::begun("who-can") else {
        return;
    };
    let (sari, rina) = (w.sari.clone(), w.rina.clone());
    for kind in ["rent_out", "record_return"].map(|k| format!("{BOATS}{k}")) {
        let way = w.ways(&kind).remove(1);
        w.done(&rina, None, way);
    }
    let own = given(Some(&rina), vec![("own_language", words("id"))]);
    let own = call(&format!("{SYSTEM}change_person"), vec![("person", own)]);
    w.done(&rina, None, own);
    let (client, agent) = (w.things["client"].clone(), w.claude.clone());
    w.done(&rina, None, allows("Claude", Some((&client, &agent))));
    let (for_rina, own) = (
        w.things["for_rina"].clone(),
        w.things["passkey_of_rina"].clone(),
    );
    w.done(&rina, None, passkey(&for_rina, "another"));
    let revoke = format!("{SYSTEM}revoke_passkey");
    w.done(
        &rina,
        None,
        call(&revoke, vec![("passkey", existing(&own))]),
    );

    // Never sent as themselves, and so not named: by which way a kind is
    // done, the door does not say.
    for never in [format!("{RIGHTS}found"), format!("{APPROVALS}propose")] {
        assert!(kinds.remove(&never));
    }
    // Refused to all until it is built (stage 3), whoever they are.
    let zone = format!("{SYSTEM}correct_time_zone");
    assert!(kinds.remove(&zone));
    let way = w.ways(&zone).remove(0);
    assert!(matches!(w.send(&sari, None, way), Answer::Rejected(_)));
    // Sari does each once, those that take a right away at the end.
    let late = |k: &String| {
        ["end_", "remove_", "withdraw_"]
            .iter()
            .any(|p| k.contains(p))
    };
    let (late, early): (Vec<_>, Vec<_>) = kinds.into_iter().partition(late);
    for kind in early.into_iter().chain(late) {
        let mut way = w.ways(&kind).remove(0);
        // What has not begun yet is withdrawn; and one who has another right
        // stays a member.
        let (first, later): (&[&str], _) = match kind.strip_prefix(RIGHTS) {
            Some("withdraw_appointment") => (&["appoint_administrator"], true),
            Some("withdraw_direct_writing") => (&["allow_direct_writing"], true),
            Some("withdraw_membership") => (&["end_membership", "add_member"], true),
            Some("end_membership") => (&["remove_administrator", "end_direct_writing"], false),
            _ => (&[], false),
        };
        let day = later.then(|| at(NINE + 24 * HOUR));
        for role in first {
            let mut before = way.clone();
            before.kind = format!("{RIGHTS}{role}");
            before.valid = day.clone().filter(|_| !role.starts_with("end_"));
            w.done(&sari, None, before);
        }
        way.valid = day;
        w.done(&sari, None, way);
    }
    let _ = std::fs::remove_dir_all(&w.n.at);
}

/// It follows what is recorded: a right given or taken away, and a task that
/// has ended, at the very next asking.
#[test]
fn it_follows_the_role() {
    let Some((mut w, _)) = World::begun("who-now") else {
        return;
    };
    // And "allow a client", which no agent does.
    const FOR_A_MEMBER: usize = ADMINISTRATORS.len() + 1;
    let (rina, claude, task) = (w.rina.clone(), w.claude.clone(), w.tasks["rina"].clone());
    assert_eq!(w.may_not(&claude, Some(&task)).len(), FOR_A_MEMBER);
    w.n.role("appoint_administrator", &rina);
    assert!(w.may_not(&rina, None).is_empty());
    let left: Vec<String> = w.may_not(&claude, Some(&task)).into_keys().collect();
    assert_eq!(left, [ALLOW]);
    w.n.role("remove_administrator", &rina);
    assert_eq!(w.may_not(&claude, Some(&task)).len(), FOR_A_MEMBER);
    // An agent with no task that is its own, or with one that has ended, may
    // do nothing: nothing is told of it.
    assert!(w.may_not(&claude, None).is_empty());
    assert!(
        w.may_not(&claude, Some(&identifier().expect("one")))
            .is_empty()
    );
    w.n.now += 9 * HOUR;
    assert!(w.may_not(&claude, Some(&task)).is_empty());
    let _ = std::fs::remove_dir_all(&w.n.at);
}
