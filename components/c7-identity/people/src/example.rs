//! **In a trial only: an agent, and what it proposes** (B-32) — so that the
//! page on which a person approves can be tried before agents have a door of
//! their own. It is recorded as any agent's is, through the write gate, by
//! the founder's leave. *Goes away when agents log in.*

use kernel::{Id, Value};
use shared::written::write_instant;
use write_gate::door_1::{After, By, Call, Content, One, Part, Proposes, Sent, submit};
use write_gate::{Answer, Recorded};

use crate::{SOURCE, With, submitted};

const ALLOW: &str = "uniti-base/system/allow_client";
/// How long its task lives; what it proposed waits on after that (D-95).
const LIVES: i64 = 8 * 60 * 60;

fn text(of: &str) -> Part {
    Part::Value(Value::Text {
        text: of.to_owned(),
        lang: None,
    })
}

fn one(id: Option<&Id>, given: Vec<(&str, Part)>) -> Vec<One> {
    let given = given.into_iter().map(|(k, v)| (k.to_owned(), v));
    vec![One {
        id: id.cloned(),
        given: given.collect(),
        ..One::default()
    }]
}

fn call(kind: &str, entities: Vec<(&str, Vec<One>)>) -> Call {
    let entities = entities.into_iter().map(|(k, of)| (k.to_owned(), of));
    Call {
        kind: kind.to_owned(),
        valid: None,
        entities: entities.collect(),
    }
}

/// One action it proposes: a kind of action, the one entity of its call, and
/// what is given of it.
#[derive(Clone, Debug)]
pub struct Proposed {
    pub kind: &'static str,
    pub entity: &'static str,
    /// Of the founder; else of one it would make.
    pub founder: bool,
    pub given: Vec<(&'static str, Value)>,
    pub reason: &'static str,
}

/// The founder allows the agent, and it proposes; called at a later second
/// than the founding, since a value is replaced from then on (FACT-10).
/// `since`: when its task begins. The proposals, in their order.
pub fn example(
    with: &mut With<'_>,
    (founder, since): (&Id, i64),
    all: Vec<Proposed>,
) -> Result<Vec<Id>, String> {
    let sent = |actor: &Id, task: Option<&Id>, content| -> Result<Sent, String> {
        let key = write_gate::door_1::identifier().map_err(|e| format!("{e:?}"))?;
        Ok(Sent {
            actor: actor.clone(),
            task: task.cloned(),
            approver: None,
            source: SOURCE.to_owned(),
            request_key: Some(key.as_str().to_owned()),
            name: None,
            reason: None,
            confidence: None,
            authority: None,
            attachments: Vec::new(),
            content,
        })
    };
    let done = |answer: Option<Answer>| match answer {
        Some(Answer::Recorded(r)) => Ok(r),
        other => Err(format!("the trial's agent: {other:?}")),
    };
    let new = |of: &Recorded, name: &str| {
        let found = of.new.iter().find(|(n, _)| n == name);
        let found = found.map(|(_, id)| id.clone());
        found.ok_or_else(|| format!("the trial's agent: no {name}"))
    };
    let until = write_instant(since + LIVES, 0).ok_or("no time for its task")?;
    let made = |given| {
        let mut of = one(None, given);
        of[0].new = true;
        of
    };
    let client = vec![
        ("client_name", text("Claude")),
        ("identifier", text("https://claude.example")),
    ];
    let lives = vec![("lives_until", Part::Value(Value::Instant(until)))];
    let allowing = call(
        ALLOW,
        vec![
            ("client", made(client)),
            ("agent", made(vec![("agent_name", text("Claude"))])),
            ("task", one(None, lives)),
        ],
    );
    let allowing = sent(founder, None, Content::Call(allowing))?;
    let allowed = done(Some(submitted(with, allowing)))?;
    let (agent, task) = (new(&allowed, "agent")?, new(&allowed, "task")?);
    let mut out = Vec::new();
    for of in all {
        let given = of.given.into_iter().map(|(k, v)| (k, Part::Value(v)));
        let of_founder = of.founder.then_some(founder);
        let entity = one(of_founder, given.collect());
        let proposes = Content::Propose(Box::new(Proposes {
            call: call(of.kind, vec![(of.entity, entity)]),
            reason: Some(of.reason.to_owned()),
            ..Proposes::default()
        }));
        let sent = [sent(&agent, Some(&task), proposes)?];
        let mut told = submit(
            with.kernel,
            with.graph,
            with.sets,
            with.clock,
            &By::Doors,
            &sent,
            After::Stop,
        );
        let proposed = done(told.pop())?;
        let id = proposed.new.first().map(|(_, id)| id.clone());
        out.push(id.ok_or("the trial's agent: no proposal")?);
    }
    Ok(out)
}
