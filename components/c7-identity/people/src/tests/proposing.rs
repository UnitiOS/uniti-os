//! The page on which a person approves what an agent proposes (door 12), and
//! the name the agent gave itself (F-74).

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

fn at<'j>(of: &'j Json, path: &[&str]) -> Option<&'j Json> {
    path.iter().try_fold(of, |of, key| of.get(key))
}

impl Trial {
    /// A client by that name allowed by who reads, whose agent proposes to
    /// record a person; what the page shows of it.
    fn proposed(&mut self, sari: &Id, name: &str, identifier: &str) -> Shown {
        let new = || super::identifier().expect("one").as_str().to_owned();
        let now = self.now;
        let until = shared::written::write_instant(now + 8 * HOUR, 0).expect("a time");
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
        let allowing = own_act(sari.clone(), &new(), None, kind);
        let (people, mut with) = self.with();
        let Answer::Recorded(done) = submitted(&mut with, allowing) else {
            panic!("allowed")
        };
        let of = |role: &str| {
            let found = done.new.iter().find(|(name, _)| name == role);
            found.expect("made").1.clone()
        };
        let mut sent = own_act(of("agent"), &new(), None, ("", BTreeMap::new()));
        sent.task = Some(of("task"));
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
