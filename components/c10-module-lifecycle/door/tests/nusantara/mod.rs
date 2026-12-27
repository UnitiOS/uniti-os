//! Nusantara, born with Sari as its founder, and how its people send what
//! they do; shared by the tests of what is refused and of who sees whom.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kernel::{FactKind, Id, Kernel, Time, Value, door_6, door_9};
use model_store::ModelStore;
use module_lifecycle::door_2::{Born, Founding, found};
use module_lifecycle::{Sets, start};
use reactions_and_clock::door_1 as the_clock;
use write_gate::Answer;
use write_gate::door_1::{After, By, Call, Content, Given, One, Part, Sent, submit};

use crate::package::{folder, package, store, text};

/// 1 December 2026, 09:00 in Jakarta.
pub const NINE: i64 = 1_796_090_400;
pub const PERSON: &str = "uniti/party/Person";
pub const EMAIL: &str = "uniti-base/system/email";
pub const NAME: &str = "uniti-base/system/person_name";

pub struct Nusantara {
    pub at: PathBuf,
    pub kernel: Kernel,
    pub graph: &'static ModelStore,
    pub sets: Sets<'static>,
    pub born: Born,
    /// Each action a minute after the one before.
    pub now: i64,
    /// The request key of what is sent, until it is changed.
    pub key: Option<String>,
}

pub fn concept(address: &str) -> Value {
    Value::Choice(address.into())
}

impl Nusantara {
    /// `None` outside CI where the corpus is not there.
    pub fn born(name: &str) -> Option<Nusantara> {
        Self::born_with(name, |_| ())
    }

    /// Born of the package as `change` leaves its documents.
    pub fn born_with(name: &str, change: impl Fn(&mut Vec<String>)) -> Option<Nusantara> {
        let mut package = package()?;
        change(&mut package);
        let at = folder(name);
        // Kept for the whole test: the sets read from it.
        let graph: &'static ModelStore = Box::leak(Box::new(store(&at, &package)));
        let sets = start::sets(graph);
        let mut kernel = kernel_at(&at);
        let founding = Founding {
            name: "PT Nusantara Sejahtera".into(),
            time_zone: "+07:00".into(),
            founder_name: "Sari Wulandari".into(),
            founder_email: Some("sari@nusantara.example".into()),
            shell: "https://shell.example".into(),
        };
        let clock = the_clock::set(NINE);
        let born = found(&mut kernel, graph, &sets, &clock, &founding).expect("born");
        Some(Nusantara {
            at,
            kernel,
            graph,
            sets,
            born,
            now: NINE,
            key: None,
        })
    }

    pub fn send(&mut self, actor: &Id, approver: Option<&Id>, content: Content) -> Answer {
        self.now += 60;
        let sent = Sent {
            actor: actor.clone(),
            task: None,
            approver: approver.cloned(),
            source: "test".into(),
            request_key: self.key.clone(),
            name: None,
            reason: Some("a test".into()),
            confidence: None,
            authority: None,
            attachments: Vec::new(),
            content,
        };
        let clock = the_clock::set(self.now);
        let (kernel, graph, sets) = (&mut self.kernel, self.graph, &self.sets);
        let sent = [sent];
        let mut answers = submit(kernel, graph, sets, &clock, &By::Doors, &sent, After::Stop);
        answers.pop().expect("one answer")
    }

    /// A person recorded by Sari; gives who.
    pub fn person(&mut self, name: &str, email: &str) -> Id {
        let one = One {
            given: BTreeMap::from([
                ("name".into(), Part::Value(text(name))),
                ("email".into(), Part::Value(text(email))),
            ]),
            ..One::default()
        };
        let call = Call {
            kind: "uniti-base/system/record_person".into(),
            valid: None,
            entities: BTreeMap::from([("person".into(), vec![one])]),
        };
        let sari = self.born.founder.clone();
        match self.send(&sari, None, Content::Call(call)) {
            Answer::Recorded(r) => r.new[0].1.clone(),
            other => panic!("{other:?}"),
        }
    }

    /// A role given, or taken, by Sari: `add_member`, `allow_direct_writing`.
    pub fn role(&mut self, kind: &str, person: &Id) {
        let one = |id: &Id| {
            vec![One {
                id: Some(id.clone()),
                ..One::default()
            }]
        };
        let call = Call {
            kind: format!("uniti-base/permissions/{kind}"),
            valid: None,
            entities: BTreeMap::from([
                ("organisation".into(), one(&self.born.organisation)),
                ("person".into(), one(person)),
            ]),
        };
        let sari = self.born.founder.clone();
        let answer = self.send(&sari, None, Content::Call(call));
        assert!(matches!(answer, Answer::Recorded(_)), "{kind}: {answer:?}");
    }

    /// Facts as written, through the general door.
    pub fn facts(&mut self, actor: &Id, facts: Vec<Given>) -> Answer {
        self.send(actor, None, Content::Facts(facts))
    }

    /// The last fact recorded of a property of an entity.
    pub fn last(&self, entity: &Id, property: &str) -> Id {
        let all = door_6::changes(&self.kernel, 1, 1000).expect("the journal");
        let mut facts = all.into_iter().flat_map(|(_, a)| a.facts);
        let of = |f: &kernel::Fact| f.entity == *entity && f.property == property;
        facts.rfind(of).expect("a fact of it").id
    }
}

fn kernel_at(at: &Path) -> Kernel {
    door_9::birth(&at.join("kernel"), door_9::Kind::Main, "+00:00").expect("a kernel")
}

/// A fact that touches another.
pub fn touching(
    kind: FactKind,
    entity: &Id,
    property: &str,
    target: Id,
    value: Option<Value>,
) -> Given {
    Given {
        entity: entity.clone(),
        property: property.into(),
        value,
        valid: None,
        kind,
        target: Some(target),
    }
}

pub fn since(t: &str, given: Given) -> Given {
    Given {
        valid: Some(Time::parse(t).expect("a time")),
        ..given
    }
}
