//! The page on which a person approves what an agent proposes (door 12), and
//! the name the agent gave itself (F-74).

use read_gate::door_1::{Asked, Cell, OnBehalf, one as read};
use shared::json::Json;
use write_gate::door_1::{APPROVE, After, By, Proposes, submit};

use super::*;
use crate::confirming::Shown;

const HOUR: i64 = 60 * 60;

fn text(of: &str) -> Part {
    Part::Value(kernel::Value::Text {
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

fn new() -> String {
    identifier().expect("one").as_str().to_owned()
}

fn at<'j>(of: &'j Json, path: &[&str]) -> Option<&'j Json> {
    path.iter().try_fold(of, |of, key| of.get(key))
}

impl Trial {
    /// A client by that name allowed by this person, for eight hours: its
    /// agent, and the task.
    fn lets_in(&mut self, person: &Id, name: &str, identifier: &str) -> (Id, Id) {
        let until = shared::written::write_instant(self.now + 8 * HOUR, 0).expect("a time");
        let made = |given| {
            let mut of = one(None, given);
            of[0].new = true;
            of
        };
        let client = vec![
            ("client_name", text(name)),
            ("identifier", text(identifier)),
        ];
        let until = Part::Value(kernel::Value::Instant(until));
        let entities = [
            ("client".to_owned(), made(client)),
            ("agent".to_owned(), made(vec![("agent_name", text(name))])),
            ("task".to_owned(), one(None, vec![("lives_until", until)])),
        ];
        let kind = ("uniti-base/system/allow_client", entities.into());
        let allowing = own_act(person.clone(), &new(), None, kind);
        let (_, mut with) = self.with();
        let Answer::Recorded(done) = submitted(&mut with, allowing) else {
            panic!("allowed")
        };
        let of = |role: &str| {
            let found = done.new.iter().find(|(name, _)| name == role);
            found.expect("made").1.clone()
        };
        (of("agent"), of("task"))
    }

    /// What the page shows of a person to be recorded, as such an agent
    /// proposes it.
    fn proposed(&mut self, sari: &Id, name: &str, identifier: &str) -> Shown {
        let (agent, task) = self.lets_in(sari, name, identifier);
        let now = self.now;
        let (people, mut with) = self.with();
        let mut sent = own_act(agent, &new(), None, ("", BTreeMap::new()));
        sent.task = Some(task);
        let person = one(None, vec![("name", text("Dewi"))]);
        sent.content = Content::Propose(Box::new(Proposes {
            call: Call {
                kind: "uniti-base/system/record_person".to_owned(),
                valid: None,
                entities: [("person".to_owned(), person)].into(),
            },
            reason: Some("you asked for it".to_owned()),
            ..Proposes::default()
        }));
        let (graph, sets, clock) = (with.graph, with.sets, with.clock);
        let (by, after) = (&By::Doors, After::Stop);
        let told = submit(with.kernel, graph, sets, clock, by, &[sent], after).pop();
        let Some(Answer::Recorded(done)) = told else {
            panic!("{told:?}")
        };
        let entities = [("proposal".to_owned(), one(Some(&done.new[0].1), vec![]))];
        let approving = own_act(sari.clone(), &new(), None, (APPROVE, entities.into()));
        let act = people.link(approving, now).expect("a link");
        people.shown(&mut with, (sari, &act), now).expect("shown")
    }
}

/// An agent that calls itself as a colleague is called: the page says that it
/// is its own claim, and where it comes from; and that is a part of what the
/// person's touch is bound to.
#[test]
fn the_name_an_agent_gave_itself_is_told_as_its_own_claim() {
    let Some(mut t) = Trial::new("claims") else {
        return;
    };
    let (_, sari) = t.in_with(&mut Device::new(1, HERE));
    let name = "Budi Santoso";
    let shown = t.proposed(&sari, name, "https://evil.example/client");
    let proposal = shown.proposal.expect("a proposal");
    let agent = at(&proposal, &["agent"]).expect("the agent");
    let is = |path: &[&str]| at(agent, path).and_then(Json::as_text);
    assert_eq!(is(&["name"]), Some(name));
    assert_eq!(is(&["claims", "from"]), Some("evil.example"));

    // The same name, from elsewhere: another page.
    let other = t.proposed(&sari, name, "https://agent.example/client");
    assert_ne!(other.fingerprint, shown.fingerprint);
    let from = ["agent", "claims", "from"];
    let other = other.proposal.expect("a proposal");
    assert_eq!(
        at(&other, &from).and_then(Json::as_text),
        Some("agent.example")
    );
}

/// Its own task is there for an agent, by its person's right to see the tasks
/// that are for them (`own_tasks`) — and so is each of that person's, but
/// none of another person's.
#[test]
fn an_agent_reads_its_own_task_by_its_persons_right() {
    let Some(mut t) = Trial::new("own-task") else {
        return;
    };
    let (_, sari) = t.in_with(&mut Device::new(1, HERE));
    // No administrator, who would see every task.
    let budi = t.member(&sari, "Budi", &mut Device::new(2, HERE));
    let (agent, own) = t.lets_in(&budi, "Claude", "https://claude.example/client");
    let (_, of_budi) = t.lets_in(&budi, "Other", "https://other.example/client");
    let (_, of_sari) = t.lets_in(&sari, "Third", "https://third.example/client");
    let (_, with) = t.with();
    let mut reads = |task: &Id| {
        let asked = Asked {
            reader: &agent,
            on_behalf: OnBehalf::Task(&own),
            now: None,
            t: None,
            r: None,
        };
        let (at, from) = ((&*with.kernel, with.graph), (with.sets, with.clock));
        read(at, from, with.releases, &asked, task, None)
            .expect("read")
            .of
    };
    let mine = reads(&own).expect("there");
    let told: Vec<&str> = mine.properties.keys().map(String::as_str).collect();
    assert_eq!(
        told,
        ["agent", "for_person", "lives_until", "workflow"]
            .map(|p| format!("uniti-base/system/{p}"))
    );
    assert!(
        mine.properties
            .values()
            .all(|c| matches!(c, Cell::Shown(_)))
    );
    assert!(reads(&of_budi).is_some());
    assert!(reads(&of_sari).is_none());
}
