//! **What an agent in a chat is told beyond its person's rights** (F-66), on
//! a module of our own: nothing of a value made of what is personal, and
//! what the organisation closes to agents.

use kernel::{Action, Fact, FactKind, Id, Kernel, Time, Value, door_1, door_9};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::door_44;
use reactions_and_clock::door_1 as the_clock;
use read_gate::door_1::{Asked, Cell, OnBehalf, Why, one, why};
use read_gate::{door_9 as touching, start};

const PAY: &str = include_str!("own/test.pay@v1.json");
const PARTY: &str = r#"{"content":{"Person":{"form":"concept"}},"forms":{"concept":"1","module":"1"},"module":"uniti/party","uses":{},"version":"v1"}"#;
const SYSTEM: &str = r#"{"applies_to":{"Agent":{"client":{}},"Client":{"client_kind":{}}},"content":{"Agent":{"form":"concept"},"Client":{"form":"concept"},"client":{"form":"property","personal":false,"type":{"to":"Client","type":"reference"}},"client_kind":{"form":"property","personal":false,"type":{"type":"text"}}},"forms":{"applies_to":"1","concept":"1","module":"1","property":"1"},"module":"uniti-base/system","uses":{},"version":"v1"}"#;
const UNITS: &str =
    r#"{"content":{},"forms":{"module":"1"},"module":"uniti/unit","uses":{},"version":"v1"}"#;
/// 1 December 2026, 10:00 in Jakarta.
const NOW: i64 = 1_796_094_000;

const LARGE: usize = 1;
const SMALL: usize = 2;
const ITEM: usize = 3;
const AGENT: usize = 4;
const CLIENT: usize = 5;
const SECRET: usize = 6;
/// Five of the large team, and five of the small.
const FIRST: usize = 10;

fn id(n: usize) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).expect("an identifier")
}

fn address(name: &str) -> String {
    match name {
        "type" => "standard/type".into(),
        "client" | "client_kind" => format!("uniti-base/system/{name}"),
        name => format!("test/pay/{name}"),
    }
}

struct Always(SetFingerprint);

impl SetResolver<Kernel> for Always {
    type Error = std::convert::Infallible;

    fn set(&self, _: &Kernel, _: At) -> Result<Option<SetFingerprint>, Self::Error> {
        Ok(Some(self.0.clone()))
    }
}

fn kernel(at: &std::path::Path) -> Kernel {
    let mut kernel = door_9::birth(at, door_9::Kind::Example, "+07:00").expect("a kernel");
    let number = |n: &str| Value::Number {
        number: n.into(),
        unit: None,
    };
    let text = |t: &str| Value::Text {
        text: t.into(),
        lang: None,
    };
    let is = |c: &str| Value::Choice(address(c));
    let system = |c: &str| Value::Choice(format!("uniti-base/system/{c}"));
    let mut rows = vec![
        (LARGE, "type", is("Team")),
        (LARGE, "lead", Value::Reference(id(FIRST))),
        (SMALL, "type", is("Team")),
        (ITEM, "type", is("Item")),
        (ITEM, "cost", number("40")),
        (ITEM, "margin", number("9")),
        (SECRET, "type", is("Secret")),
        (AGENT, "type", system("Agent")),
        (AGENT, "client", Value::Reference(id(CLIENT))),
        (CLIENT, "type", system("Client")),
    ];
    for n in 0..10 {
        let of = FIRST + n;
        let team = if n < 5 { LARGE } else { SMALL };
        rows.push((of, "type", is("Employee")));
        rows.push((of, "team", Value::Reference(id(team))));
        let name = if n == 0 { "Ann" } else { "Bo" };
        rows.push((of, "nickname", text(name)));
        rows.push((of, "role", text(["purchasing", "sales"][n % 2])));
        rows.push((of, "salary", number("100")));
    }
    let known = [
        "type",
        "team",
        "nickname",
        "role",
        "salary",
        "cost",
        "margin",
        "client",
        "lead",
        "client_kind",
    ];
    let known = known.map(|p| door_9::Property {
        address: address(p),
        many: p == "type",
        searchable: false,
    });
    door_9::register(&mut kernel, &known).expect("registered");
    let facts = rows.into_iter().enumerate().map(|(n, (e, p, v))| Fact {
        id: id(0x1000 + n),
        entity: id(e),
        property: address(p),
        value: Some(v),
        valid: Time::parse("2026-11-01").expect("a date"),
        kind: FactKind::Statement,
        target: None,
        version: "test/pay@v1".into(),
    });
    let action = Action {
        id: id(0x9000),
        recorded: "2026-12-01T09:00:00+07:00".into(),
        actor: id(FIRST),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: "test".into(),
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        task: None,
        request_key: None,
        sent: None,
        kind: None,
        proposed: None,
        attachments: Vec::new(),
        facts: facts.collect(),
    };
    door_1::add(&mut kernel, 0, &[action]).expect("recorded");
    kernel
}

#[test]
fn an_agent_is_told_nothing_made_of_what_is_personal_or_closed_to_agents() {
    let at = std::env::temp_dir().join(format!("uniti-pay-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = model_store::start::open(&at.join("models")).expect("a store");
    let set = door_44::compile(&graph, &[("test/pay", "v1")], &[PAY, PARTY, SYSTEM, UNITS]);
    let set = set.expect("a set");
    assert_eq!(set.findings, []);
    let (sets, clock) = (Always(set.set), the_clock::set(NOW));
    let kernel = kernel(&at.join("example"));
    let mut releases = start::releases(&kernel).expect("the record");
    // Why it is closed to the person, and to the agent that reads for them;
    // and that a reading of it says the same.
    let mut closed = |person: usize, of: usize, property: &str| {
        let (person, agent, of, property) = (id(person), id(AGENT), id(of), address(property));
        [
            (&person, OnBehalf::Themselves),
            (&agent, OnBehalf::Example(&person)),
        ]
        .map(|(reader, on_behalf)| {
            let asked = Asked {
                reader,
                on_behalf,
                now: None,
                t: None,
                r: None,
            };
            let (at, from) = ((&kernel, &graph), (&sets, &clock));
            let why = why(at, from, &asked, &of, Some(&property)).expect("told");
            let named = Some(&[&*property][..]);
            let read = one(at, from, &mut releases, &asked, &of, named).expect("read");
            let cell = &read.of.expect("there").properties[&property];
            assert_eq!(*cell == Cell::Closed, why.is_some(), "{property}");
            assert!(
                why.is_some() || matches!(cell, Cell::Shown(_)),
                "{property}: {cell:?}"
            );
            why
        })
    };
    let (buyer, seller) = (FIRST, FIRST + 1);
    let by = |rule: &str| Some(Why::ClosedBy(address(rule)));

    // What was, or may have been, made of what is personal is not told: whose
    // values made it is not known, be they one person's or a whole team's.
    let floor = Some(Why::Floor);
    assert_eq!(closed(buyer, LARGE, "total"), [None, floor.clone()]);
    assert_eq!(closed(buyer, buyer, "yearly"), [None, floor.clone()]);
    // Nor where only what is added to it by another card is.
    assert_eq!(closed(buyer, LARGE, "bonus"), [None, floor]);
    // What is made of nothing personal is.
    assert_eq!(closed(buyer, LARGE, "size"), [None, None]);
    assert_eq!(closed(buyer, ITEM, "doubled"), [None, None]);

    // A closing about agents holds in a chat, also where it cannot tell: of
    // what client it is, nobody has said yet.
    let platforms = by("margin_is_not_for_platforms");
    assert_eq!(closed(buyer, ITEM, "margin"), [None, platforms]);
    // Nor can one tell that asks for a role, which no agent has.
    let role = "cost_is_for_purchasing";
    assert_eq!(closed(buyer, ITEM, "cost"), [None, by(role)]);
    assert_eq!(closed(seller, ITEM, "cost"), [by(role), by(role)]);

    // The write gate is told the same of what an agent may touch at all.
    let (person, agent, secret, item) = (id(buyer), id(AGENT), id(SECRET), id(ITEM));
    let asked = Asked {
        reader: &person,
        on_behalf: OnBehalf::Themselves,
        now: None,
        t: None,
        r: None,
    };
    let (kept, from) = ((&kernel, &graph), (&sets, &clock));
    assert_eq!(why(kept, from, &asked, &secret, None).expect("told"), None);
    let touches = touching::there(kept, from, (&agent, &person), NOW, &[&secret, &item]);
    assert_eq!(touches.expect("told"), [false, true]);
    // And of what it may name a value at all (F-71): as reading it is, one of
    // no card, or of nobody, as one closed; at the time of the change too.
    let of = [
        (LARGE, "lead", true),
        (ITEM, "doubled", true),
        (buyer, "salary", false),
        (seller, "nickname", false),
        (LARGE, "total", false),
        (ITEM, "margin", false),
        (ITEM, "cost", false),
        (ITEM, "zzz", false),
        (ITEM, "type", false),
        (SECRET, "lead", false),
        (0x7777, "lead", false),
    ];
    let named: Vec<_> = of.iter().map(|(e, p, _)| (id(*e), address(p))).collect();
    let named: Vec<(&Id, &str)> = named.iter().map(|(e, p)| (e, p.as_str())).collect();
    let open = |whom: (&Id, &Id), t: Option<&Time>| {
        touching::open(kept, from, whom, (NOW, t), &named).expect("told")
    };
    let told = of.map(|(.., open)| open);
    assert_eq!(open((&agent, &person), None), told);
    let then = |t| Time::parse(t).expect("a date");
    assert_eq!(open((&agent, &person), Some(&then("2026-11-15"))), told);
    let none = [false; 11];
    assert_eq!(open((&agent, &person), Some(&then("2026-10-15"))), none);
    assert_eq!(open((&person, &person), None), none);
    // For one that is no agent, nothing is.
    let none = touching::there(kept, from, (&person, &person), NOW, &[&secret, &item]);
    assert_eq!(none.expect("told"), [false, false]);
    let _ = std::fs::remove_dir_all(&at);
}
