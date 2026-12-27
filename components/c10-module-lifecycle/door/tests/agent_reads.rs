//! **What an agent reads** (D-180, point 1; F-66), on the birth package:
//! Claude, in a chat with no workflow, sees what the person it works for may
//! see, but nothing personal — and nothing at all once its task has ended.

#[allow(dead_code)]
mod nusantara;
mod package;

use std::collections::BTreeMap;

use evaluator::Value as Shows;
use kernel::{Id, Value};
use reactions_and_clock::door_1 as the_clock;
use read_gate::door_1::{
    Asked, Cell, Entity, List, OnBehalf, Page, Shown, list, model, one, referring, search,
};
use read_gate::{Error, Releases, door_4, door_6};
use write_gate::Answer;
use write_gate::door_1::{After, By, Call, Content, One, Part, Sent, submit};

use nusantara::{EMAIL, NAME, NINE, Nusantara, PERSON};
use package::text;

const HOUR: i64 = 60 * 60;
const ORGANISATION_NAME: &str = "uniti-base/system/name";
const MEMBERS: &str = "uniti-base/permissions/members";
const FOR_PERSON: &str = "uniti-base/system/for_person";

/// A client allowed by a person until then, and under a workflow or none: it,
/// its agent, and the task. `known`: one allowed before.
fn allow(
    n: &mut Nusantara,
    who: &Id,
    (name, known): (&str, Option<(&Id, &Id)>),
    (hours, workflow): (i64, Option<&str>),
) -> (Id, Id, Id) {
    n.now += 60;
    let until = shared::written::write_instant(NINE + hours * HOUR, 7 * HOUR).expect("an instant");
    let one = |id: Option<&Id>, given: Vec<(&str, Value)>| One {
        id: id.cloned(),
        new: id.is_none(),
        given: given
            .into_iter()
            .map(|(k, v)| (k.to_owned(), Part::Value(v)))
            .collect(),
        ..One::default()
    };
    let (client, agent) = match known {
        Some((client, agent)) => (one(Some(client), vec![]), one(Some(agent), vec![])),
        None => (
            one(
                None,
                vec![
                    ("client_name", text(name)),
                    ("identifier", text(&format!("https://{name}.example"))),
                ],
            ),
            one(None, vec![("agent_name", text(name))]),
        ),
    };
    let mut task = one(None, vec![("lives_until", Value::Instant(until))]);
    task.new = false;
    if let Some(w) = workflow {
        task.given.insert("workflow".into(), Part::Value(text(w)));
    }
    let entities = [("client", client), ("agent", agent), ("task", task)];
    let entities = entities.map(|(k, one)| (k.to_owned(), vec![one]));
    let sent = Sent {
        actor: who.clone(),
        task: None,
        approver: None,
        source: "test".into(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Call(Call {
            kind: "uniti-base/system/allow_client".into(),
            valid: None,
            entities: BTreeMap::from(entities),
        }),
    };
    let clock = the_clock::set(n.now);
    let (kernel, by) = (&mut n.kernel, &By::Identity);
    let told = submit(kernel, n.graph, &n.sets, &clock, by, &[sent], After::Stop).pop();
    let Some(Answer::Recorded(done)) = told else {
        panic!("{told:?}")
    };
    let new = |role: &str| {
        let of = done.new.iter().find(|(name, _)| name == role);
        of.map(|(_, id)| id.clone())
    };
    let task = new("task").expect("a task");
    match known {
        Some((client, agent)) => (client.clone(), agent.clone(), task),
        None => (
            new("client").expect("made"),
            new("agent").expect("made"),
            task,
        ),
    }
}

fn asked<'a>(reader: &'a Id, on_behalf: OnBehalf<'a>) -> Asked<'a> {
    Asked {
        reader,
        on_behalf,
        now: None,
        t: None,
        r: None,
    }
}

struct Reading {
    n: Nusantara,
    releases: Releases,
}

impl Reading {
    fn tried(
        &mut self,
        asked: &Asked<'_>,
        of: &Id,
        named: Option<&[&str]>,
    ) -> Result<Option<Entity>, Error> {
        let clock = the_clock::set(self.n.now);
        let at = (&self.n.kernel, self.n.graph);
        let from = (&self.n.sets, &clock);
        one(at, from, &mut self.releases, asked, of, named).map(|one| one.of)
    }

    fn one(&mut self, asked: &Asked<'_>, of: &Id, named: Option<&[&str]>) -> Option<Entity> {
        self.tried(asked, of, named).expect("read")
    }

    fn list(&mut self, asked: &Asked<'_>) -> Vec<Id> {
        let clock = the_clock::set(self.n.now);
        let at = (&self.n.kernel, self.n.graph);
        let from = (&self.n.sets, &clock);
        let page = Page {
            after: None,
            most: 20,
        };
        let found = list(at, from, &mut self.releases, asked, (PERSON, None), page);
        ids(found.expect("read"))
    }

    fn found(&mut self, asked: &Asked<'_>, concept: &str, words: &str) -> (Vec<Id>, bool) {
        let clock = the_clock::set(self.n.now);
        let at = (&self.n.kernel, self.n.graph);
        let from = (&self.n.sets, &clock);
        let of = (concept, &[][..]);
        let found = search(at, from, &mut self.releases, asked, of, (words, 1));
        let found = found.expect("read");
        let more = found.more;
        // Of people it is told that it was not searched by their names.
        let agent = asked.on_behalf != OnBehalf::Themselves;
        assert_eq!(found.closed, agent && concept == PERSON);
        (ids(found), more)
    }

    fn referring(&mut self, asked: &Asked<'_>, to: &Id, by: &str) -> Vec<Id> {
        let clock = the_clock::set(self.n.now);
        let at = (&self.n.kernel, self.n.graph);
        let from = (&self.n.sets, &clock);
        let page = Page {
            after: None,
            most: 20,
        };
        let of = (to, &[(by, &[][..])][..]);
        let found = referring(at, from, &mut self.releases, asked, of, page);
        found.expect("read").into_iter().flat_map(ids).collect()
    }

    /// What was written down of releases.
    fn released(&self) -> String {
        let file = self.n.at.join("kernel/releases.jsonl");
        std::fs::read_to_string(file).expect("the record")
    }
}

fn ids(of: List) -> Vec<Id> {
    of.of.into_iter().map(|e| e.id).collect()
}

#[test]
fn an_agent_sees_what_its_person_may_but_nothing_personal() {
    let Some(mut n) = Nusantara::born("agent-reads") else {
        return;
    };
    let sari = n.born.founder.clone();
    let organisation = n.born.organisation.clone();
    let budi = n.person("Budi", "budi@example");
    let rina = n.person("Rina", "rina@example");
    let joko = n.person("Joko", "joko@example");
    n.role("add_member", &budi);
    n.role("add_member", &rina);
    let (client, claude, for_sari) = allow(&mut n, &sari, ("Claude", None), (8, None));
    let known = ("Claude", Some((&client, &claude)));
    let for_rina = allow(&mut n, &rina, known, (4, None)).2;
    let (_, other, others) = allow(&mut n, &sari, ("Other", None), (8, None));
    let known = ("Claude", Some((&client, &claude)));
    let narrowed = allow(&mut n, &sari, known, (8, Some("demo/assistant/narrow"))).2;
    let releases = read_gate::start::releases(&n.kernel).expect("the record");
    let mut r = Reading { n, releases };
    let hers = asked(&claude, OnBehalf::Task(&for_sari));
    let rinas = asked(&claude, OnBehalf::Task(&for_rina));

    // Budi is there, as he is for Sari; what is personal is not told of, and
    // asked by name it is closed, as what does not exist.
    let seen = r.one(&hers, &budi, None).expect("there");
    assert_eq!(seen.concepts, [PERSON]);
    assert!(!seen.properties.is_empty(), "what is not personal is told");
    assert!(!seen.properties.contains_key(NAME) && !seen.properties.contains_key(EMAIL));
    let named = [NAME, EMAIL, "uniti-base/system/no_such"];
    let seen = r.one(&hers, &budi, Some(&named)).expect("there");
    assert!(
        seen.properties.values().all(|c| *c == Cell::Closed),
        "{seen:?}"
    );
    // Nor of the very person it works for.
    let seen = r.one(&hers, &sari, Some(&[NAME])).expect("there");
    assert_eq!(seen.properties[NAME], Cell::Closed);
    // What is no one's own is shown.
    let of = [ORGANISATION_NAME, MEMBERS];
    let seen = r.one(&hers, &organisation, Some(&of)).expect("there");
    let Cell::Shown(Shown::Value(Shows::Text { text: name, .. })) = &seen.properties[of[0]] else {
        panic!("{seen:?}")
    };
    assert_eq!(&**name, "PT Nusantara Sejahtera");
    assert!(
        matches!(&seen.properties[MEMBERS], Cell::Shown(Shown::List { of, .. }) if of.len() == 3)
    );

    // Never more than its person: Joko is there for Sari, not for Rina. And
    // who is there is the same for the person and for the agent.
    let themselves = |who| asked(who, OnBehalf::Themselves);
    assert!(r.one(&hers, &joko, None).is_some());
    assert_eq!(r.one(&rinas, &joko, None), None);
    assert_eq!(r.list(&hers), r.list(&themselves(&sari)));
    assert_eq!(r.list(&rinas), r.list(&themselves(&rina)));
    assert_eq!((r.list(&hers).len(), r.list(&rinas).len()), (4, 3));
    let before = r.released();

    // A search finds nothing by what is personal, nor says that there is
    // more; by a name that is no person's it finds.
    assert_eq!(r.found(&hers, PERSON, "Budi"), (vec![], false));
    let agents = "uniti-base/system/Agent";
    let (found, _) = r.found(&hers, agents, "Claude");
    assert_eq!(found, std::slice::from_ref(&claude));
    // What refers to Sari: the tasks for her, as she may see them.
    let tasks = r.referring(&themselves(&sari), &sari, FOR_PERSON);
    assert_eq!(r.referring(&hers, &sari, FOR_PERSON), tasks);

    // What an answer to it names is filtered so too, and the words of the
    // model are told.
    let clock = the_clock::set(r.n.now);
    let at = (&r.n.kernel, r.n.graph);
    let from = (&r.n.sets, &clock);
    let of = [(&budi, None), (&budi, Some(EMAIL)), (&joko, None)];
    let told = |asked| door_4::told(at, from, asked, &of).expect("told");
    assert_eq!(told(&hers), [true, false, true]);
    assert_eq!(told(&rinas), [true, false, false]);
    let words = model(at, from, &hers, &[PERSON]).expect("read").words;
    assert!(words.contains_key(PERSON));
    // A person's own page is not for it.
    let act = "uniti-base/system/invite";
    let page = door_6::confirmation(at, from, &mut r.releases, &hers, act, &[], &[]);
    assert!(matches!(page, Err(Error::Agent)));
    let page = door_6::proposal(at, from, &mut r.releases, &hers, (&budi, &budi));
    assert!(matches!(page, Err(Error::Agent)));
    // Nothing personal was shown to it, so none is written down.
    assert_eq!(r.released(), before);
    assert!(!before.contains(claude.as_str()));

    // With no task of its own that lives it reads nothing, and is told so in
    // the same words, whatever is missing.
    let refused = [
        OnBehalf::Themselves,
        OnBehalf::Task(&others),
        OnBehalf::Task(&budi),
        OnBehalf::Task(&no_one()),
    ]
    .map(|on_behalf| {
        let tried = r.tried(&asked(&claude, on_behalf), &organisation, None);
        matches!(tried, Err(Error::TaskLife))
    });
    assert_eq!(refused, [true; 4]);
    assert!(
        r.one(&asked(&other, OnBehalf::Task(&others)), &organisation, None)
            .is_some()
    );
    // One with a workflow reads nothing until workflows are kept.
    let tried = r.tried(&asked(&claude, OnBehalf::Task(&narrowed)), &budi, None);
    assert!(matches!(tried, Err(Error::Agent)));
    // A task lends a person nothing, and an example's word counts there only.
    let tried = r.tried(&asked(&rina, OnBehalf::Task(&for_sari)), &joko, None);
    assert!(matches!(tried, Err(Error::Wrong(_))));
    let tried = r.tried(&asked(&claude, OnBehalf::Example(&sari)), &joko, None);
    assert!(matches!(tried, Err(Error::NotAnExample)));

    // Rina leaves: her agent sees no one, though its task lives.
    r.n.role("end_membership", &rina);
    assert_eq!(r.one(&rinas, &budi, None), None);
    // Its task ends at the second it says; Sari's goes on.
    r.n.now = NINE + 4 * HOUR - 1;
    assert_eq!(r.one(&rinas, &budi, None), None);
    r.n.now += 1;
    let tried = r.tried(&rinas, &budi, None);
    assert!(matches!(tried, Err(Error::TaskLife)));
    assert!(r.one(&hers, &budi, None).is_some());
    let _ = std::fs::remove_dir_all(&r.n.at);
}

fn no_one() -> Id {
    Id::parse("00000000-0000-4000-8000-000000000001").expect("an identifier")
}
