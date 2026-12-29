//! **What an agent in a chat is told beyond its person's rights** (F-66), on
//! a module of our own: a value worked out of what is personal only where
//! that is of many people, and what the organisation closes to agents.

use kernel::{Action, Fact, FactKind, Id, Kernel, Time, Value, door_1, door_9};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::door_44;
use reactions_and_clock::door_1 as the_clock;
use read_gate::door_1::{Asked, Cell, OnBehalf, Why, one, why};
use read_gate::start;

const PAY: &str = include_str!("own/test.pay@v1.json");
const PARTY: &str = r#"{"content":{"Person":{"form":"concept"}},"forms":{"concept":"1","module":"1"},"module":"uniti/party","uses":{},"version":"v1"}"#;
const UNITS: &str =
    r#"{"content":{},"forms":{"module":"1"},"module":"uniti/unit","uses":{},"version":"v1"}"#;
/// 1 December 2026, 10:00 in Jakarta.
const NOW: i64 = 1_796_094_000;

const LARGE: usize = 1;
const SMALL: usize = 2;
const ITEM: usize = 3;
const AGENT: usize = 4;
/// Five of the large team, and five of the small, one with no salary told.
const FIRST: usize = 10;

fn id(n: usize) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).expect("an identifier")
}

fn address(name: &str) -> String {
    match name {
        "type" => "standard/type".into(),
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
    let mut rows = vec![
        (LARGE, "type", is("Team")),
        (SMALL, "type", is("Team")),
        (ITEM, "type", is("Item")),
        (ITEM, "cost", number("40")),
        (ITEM, "margin", number("9")),
        (AGENT, "type", is("Tool")),
        (AGENT, "made_by", text("Anthropic")),
    ];
    for n in 0..10 {
        let of = FIRST + n;
        let team = if n < 5 { LARGE } else { SMALL };
        rows.push((of, "type", is("Employee")));
        rows.push((of, "team", Value::Reference(id(team))));
        let name = if n == 0 { "Ann" } else { "Bo" };
        rows.push((of, "nickname", text(name)));
        rows.push((of, "role", text(["purchasing", "sales"][n % 2])));
        if n < 9 {
            rows.push((of, "salary", number("100")));
        }
    }
    let known = [
        "type", "team", "nickname", "role", "salary", "cost", "margin", "made_by",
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
fn an_agent_is_told_what_is_of_many_and_not_closed_to_agents() {
    let at = std::env::temp_dir().join(format!("uniti-pay-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = model_store::start::open(&at.join("models")).expect("a store");
    let set = door_44::compile(&graph, &[("test/pay", "v1")], &[PAY, PARTY, UNITS]);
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

    // The salaries of five people tell none of them; those of four do, one
    // more counted who has none; and one person's, times twelve, does.
    assert_eq!(closed(buyer, LARGE, "total"), [None, None]);
    assert_eq!(closed(buyer, SMALL, "total"), [None, Some(Why::Floor)]);
    assert_eq!(closed(buyer, buyer, "yearly"), [None, Some(Why::Floor)]);
    // Many names read on the way do not make one salary many.
    assert_eq!(
        closed(buyer, LARGE, "total_of_ann"),
        [None, Some(Why::Floor)]
    );
    // Nor do others beside the salary of the very one asked about.
    assert_eq!(
        closed(buyer, buyer, "total_and_own"),
        [None, Some(Why::Floor)]
    );

    // A closing about agents holds in a chat; one about the person's role is
    // judged by the person, and cannot tell of an agent, which has none.
    assert_eq!(
        closed(buyer, ITEM, "margin"),
        [None, by("margin_is_not_for_agents")]
    );
    assert_eq!(closed(buyer, ITEM, "cost"), [None, None]);
    let role = "cost_is_for_purchasing";
    assert_eq!(closed(seller, ITEM, "cost"), [by(role), by(role)]);
    let _ = std::fs::remove_dir_all(&at);
}
