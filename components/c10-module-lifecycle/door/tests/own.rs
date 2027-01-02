//! **A module the organisation makes for itself** (F-101): drafted step by
//! step, installed, used, changed, and installed again — through the doors
//! alone, with the birth package and a built-in module as they are shipped.

mod package;

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{Id, Kernel, Value, door_9};
use model_store::ModelStore;
use module_lifecycle::door_2::{Founding, found};
use module_lifecycle::door_6::{self, Draft, Is, NotMade, Step};
use module_lifecycle::door_8::{NotInstalled, freeze_and_install, waiting};
use module_lifecycle::door_9::{Installing, install};
use module_lifecycle::{Drafts, Sets, start};
use reactions_and_clock::{Clock, door_1 as the_clock};
use write_gate::Answer;
use write_gate::door_1::{After, By, Call, Content, One, Part, Sent, submit};

use package::{folder, package, store, text};

/// 1 December 2026, 09:00 in Jakarta.
const NINE: i64 = 1_796_090_400;
const PERSON: &str = "uniti/party/Person";

struct World<'a> {
    kernel: Kernel,
    graph: &'a ModelStore,
    sets: Sets<'a>,
    drafts: Drafts,
    seconds: i64,
}

type Parts<'a> = &'a [(&'a str, Value)];

impl World<'_> {
    fn clock(&mut self) -> Clock {
        self.seconds += 1;
        the_clock::set(NINE + self.seconds)
    }

    fn sends(&mut self, who: &Id, kind: &str, entities: BTreeMap<String, Vec<One>>) -> Answer {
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
                kind: kind.into(),
                valid: None,
                entities,
            }),
        };
        let clock = self.clock();
        let (kernel, graph) = (&mut self.kernel, self.graph);
        let by = &By::Doors;
        let mut all = submit(kernel, graph, &self.sets, &clock, by, &[sent], After::Stop);
        all.pop().expect("one answer")
    }

    fn does(&mut self, who: &Id, kind: &str, on: (&str, Option<&Id>), parts: Parts<'_>) -> Answer {
        let given = parts
            .iter()
            .map(|(k, v)| ((*k).to_owned(), Part::Value(v.clone())));
        let one = One {
            id: on.1.cloned(),
            given: given.collect(),
            ..One::default()
        };
        self.sends(who, kind, BTreeMap::from([(on.0.to_owned(), vec![one])]))
    }

    fn made(&mut self, who: &Id, kind: &str, role: &str, parts: Parts<'_>) -> Id {
        match self.does(who, kind, (role, None), parts) {
            Answer::Recorded(r) => r.new.first().expect("a new entity").1.clone(),
            other => panic!("{kind}: {other:?}"),
        }
    }

    fn at<'b>(&'b self, clock: &'b Clock) -> door_6::At<'b> {
        door_6::At {
            kernel: &self.kernel,
            graph: self.graph,
            sets: &self.sets,
            clock,
            drafts: &self.drafts,
        }
    }

    fn step(&mut self, who: &Id, module: &str, step: Step) -> Result<Draft, NotMade> {
        let clock = self.clock();
        door_6::step(self.at(&clock), who, module, step)
    }

    fn steps(&mut self, who: &Id, module: &str, all: Vec<Step>) -> Draft {
        let made = all.into_iter().map(|s| self.step(who, module, s));
        made.last().expect("a step").expect("made")
    }

    fn waits(&mut self, who: &Id) -> Vec<Draft> {
        let clock = self.clock();
        let with = (self.graph, &self.sets, &clock);
        waiting(&self.kernel, with, &self.drafts, who).expect("read")
    }

    fn installs(&mut self, who: &Id, draft: &Draft) -> Result<String, NotInstalled> {
        let clock = self.clock();
        let with = (self.graph, &self.sets, &clock);
        let asked = (draft, None);
        let done = freeze_and_install(&mut self.kernel, with, &self.drafts, who, asked);
        done.map(|d| d.application)
    }
}

/// Of another organisation than the doors', as the program has it.
fn world<'a>(at: &Path, graph: &'a ModelStore) -> (World<'a>, Id, Id) {
    let sets = start::sets(graph);
    let kernel = door_9::birth(&at.join("kernel"), door_9::Kind::Main, "+00:00");
    let mut kernel = kernel.expect("a kernel");
    let founding = Founding {
        name: "PT Nusantara Sejahtera".into(),
        time_zone: "+07:00".into(),
        founder_name: "Sari Wulandari".into(),
        founder_email: None,
        shell: "https://shell.example".into(),
    };
    let born = found(&mut kernel, graph, &sets, &the_clock::set(NINE), &founding).expect("born");
    let w = World {
        kernel,
        graph,
        sets,
        drafts: start::drafts(&at.join("drafts")),
        seconds: 0,
    };
    (w, born.founder, born.organisation)
}

fn value(label: &str, is: Is) -> Step {
    Step::AddValue {
        thing: "Idea".into(),
        label: label.into(),
        means: None,
        is,
        required: false,
        personal: false,
    }
}

fn to(id: &Id) -> Value {
    Value::Reference(id.clone())
}

#[test]
fn a_module_is_drafted_installed_used_and_changed() {
    let Some(mut package) = package() else { return };
    let corpus = std::env::var_os("UNITI_CORPUS").expect("the corpus");
    let item = Path::new(&corpus).join("standard/item");
    let built_in = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content/built-in");
    let file = std::fs::read_dir(item).expect("a folder").next();
    let file = file.expect("a file").expect("a file").path();
    package.push(std::fs::read_to_string(file).expect("a document"));
    package.push(std::fs::read_to_string(built_in.join("items@v1.json")).expect("a document"));
    let at = folder("own");
    let graph = store(&at, &package);
    let (mut w, sari, organisation) = world(&at, &graph);

    let clock = w.clock();
    let draft = door_6::begin(w.at(&clock), &sari, "Community ideas").expect("begun");
    assert_eq!(draft.module, "community-ideas");
    let again = door_6::begin(w.at(&clock), &sari, "community  Ideas");
    assert!(matches!(again, Err(NotMade::Wrong(_))), "{again:?}");
    let empty = w.installs(&sari, &draft);
    assert!(matches!(empty, Err(NotInstalled::Lacks(_))), "{empty:?}");
    assert!(w.waits(&sari).is_empty());

    // Every type of value, one of them private, and two things of a name
    // that modules it uses have too.
    let thing = |label: &str| Step::AddThing {
        label: label.into(),
        means: Some("Something worth doing.".into()),
    };
    let choices = ["New", "In discussion", "Done"].map(str::to_owned);
    let steps = vec![
        thing("Idea"),
        value("Title", Is::Text),
        value("What it is", Is::Text),
        value("From", Is::Reference(PERSON.into())),
        value("Votes", Is::Number),
        value("Cost", Is::Money),
        value("Since", Is::Date),
        value("Urgent", Is::YesNo),
        value("Status", Is::Choice(choices.into())),
        value("Comes from", Is::Reference("Idea".into())),
        Step::AddValue {
            thing: "Idea".into(),
            label: "Who to call".into(),
            means: None,
            is: Is::Text,
            required: false,
            personal: true,
        },
        thing("Task"),
        Step::AddValue {
            thing: "Task".into(),
            label: "Name".into(),
            means: None,
            is: Is::Text,
            required: true,
            personal: false,
        },
        // The same words in another list.
        Step::AddValue {
            thing: "Task".into(),
            label: "Status".into(),
            means: None,
            is: Is::Choice(["Done", "New", "標題"].map(str::to_owned).into()),
            required: false,
            personal: false,
        },
    ];
    let draft = w.steps(&sari, "community-ideas", steps);
    assert_eq!(w.waits(&sari), std::slice::from_ref(&draft));

    // Another than the one shown is not installed.
    let other = w.step(&sari, "community-ideas", value("Later", Is::Date));
    let other = other.expect("made");
    assert!(matches!(
        w.installs(&sari, &draft),
        Err(NotInstalled::NotThere(_))
    ));
    let application = w.installs(&sari, &other);
    assert_eq!(application.expect("installed"), "local/application@v1");
    assert!(w.waits(&sari).is_empty());

    let record = "local/community-ideas/record_idea";
    let choice = |c: &str| Value::Choice(format!("local/community-ideas/idea_status_{c}"));
    let first = w.made(
        &sari,
        record,
        "idea",
        &[
            ("p01_idea_title", text("A market day")),
            ("p03_idea_from", to(&sari)),
            ("p08_idea_status", choice("01_new")),
            ("p10_idea_who_to_call", text("Budi, 0812")),
        ],
    );
    let untitled = w.does(&sari, record, ("idea", None), &[]);
    assert!(matches!(untitled, Answer::Rejected(_)), "{untitled:?}");
    let change = "local/community-ideas/change_idea";
    let moved = [("p08_idea_status", choice("02_in_discussion"))];
    let moved = w.does(&sari, change, ("idea", Some(&first)), &moved);
    assert!(matches!(moved, Answer::Recorded(_)), "{moved:?}");

    // Changed: one value more, that points to what another module records
    // once it is installed, and one choice more. Its old ones stay.
    let clock = w.clock();
    let of = |w: &World<'_>, clock: &Clock| -> Vec<String> {
        let all = door_6::others(w.at(clock)).expect("read");
        all.into_iter().map(|c| c.address).collect()
    };
    assert_eq!(of(&w, &clock), [PERSON]);
    let items = Installing {
        person: sari.clone(),
        module: "uniti-base/items".into(),
        version: "v1".into(),
        request_key: None,
    };
    install(&mut w.kernel, &graph, &w.sets, &clock, &items).expect("installed");
    assert_eq!(of(&w, &clock), ["uniti/item/Item", PERSON]);
    let stays = Step::RemoveValue {
        value: "idea_title".into(),
    };
    let stays = w.step(&sari, "community-ideas", stays);
    assert!(matches!(stays, Err(NotMade::Wrong(_))), "{stays:?}");
    let next = w.steps(
        &sari,
        "community-ideas",
        vec![
            value("Needs", Is::Reference("uniti/item/Item".into())),
            Step::AddChoice {
                value: "idea_status".into(),
                choice: "Dropped".into(),
            },
        ],
    );
    assert_eq!(next.installed.as_deref(), Some("v1"));
    let application = w.installs(&sari, &next).expect("installed");
    assert_eq!(application, "local/application@v3");
    let dropped = [("p08_idea_status", choice("04_dropped"))];
    let dropped = w.does(&sari, change, ("idea", Some(&first)), &dropped);
    assert!(matches!(dropped, Answer::Recorded(_)), "{dropped:?}");
    let clock = w.clock();
    let discards = door_6::discard(w.at(&clock), &sari, "community-ideas");
    assert!(matches!(discards, Err(NotMade::Wrong(_))), "{discards:?}");

    // Budi is a member, and no administrator: he records with it, and
    // neither drafts nor installs.
    let named = [("name", text("Budi"))];
    let budi = w.made(&sari, "uniti-base/system/record_person", "person", &named);
    let unknown = w.does(
        &budi,
        record,
        ("idea", None),
        &[("p01_idea_title", text("x"))],
    );
    assert!(matches!(unknown, Answer::Rejected(_)), "no member yet");
    let who = |id: &Id| {
        vec![One {
            id: Some(id.clone()),
            ..One::default()
        }]
    };
    let joins = BTreeMap::from([
        ("organisation".into(), who(&organisation)),
        ("person".into(), who(&budi)),
    ]);
    w.sends(&sari, "uniti-base/permissions/add_member", joins);
    w.made(
        &budi,
        record,
        "idea",
        &[("p01_idea_title", text("A choir"))],
    );
    let drafts = w.step(&budi, "community-ideas", value("Mine", Is::Date));
    assert!(matches!(drafts, Err(NotMade::NoRight)), "{drafts:?}");
    let clock = w.clock();
    assert!(matches!(
        door_6::all(w.at(&clock), &budi),
        Err(NotMade::NoRight)
    ));
    let last = w.step(&sari, "community-ideas", value("Mine", Is::Date));
    assert_eq!((w.waits(&sari).len(), w.waits(&budi).len()), (1, 0));
    let refused = w.installs(&budi, &last.expect("made"));
    assert!(matches!(refused, Err(NotInstalled::NoRight)), "{refused:?}");
}

/// What a person calls a thing may be what another module, or the system in
/// this very one, calls something else (ADDRESS-3, NOTATION-9).
#[test]
fn no_ordinary_name_stands_in_the_way() {
    let Some(package) = package() else { return };
    let at = folder("own-names");
    let graph = store(&at, &package);
    let (mut w, sari, _) = world(&at, &graph);
    let clock = w.clock();
    door_6::begin(w.at(&clock), &sari, "System").expect("begun");
    for (thing, values) in [
        ("Person", "Name"),
        ("Client", "Kind"),
        ("Record", "Patient"),
        ("Patient", "Name"),
        ("Request", "Title"),
        ("Change", "Request"),
        ("Member", "At"),
        ("Idea", "Title"),
        ("Private idea", "Title"),
        ("Is", "Member"),
        ("Responsible", "Party"),
        ("Organisation", "Name"),
    ] {
        let add = Step::AddThing {
            label: thing.into(),
            means: None,
        };
        let draft = w.step(&sari, "system", add).expect("a thing");
        let thing = draft.things.last().expect("a thing").name.clone();
        for (label, is, personal) in [
            (values, Is::Text, false),
            (
                "Status",
                Is::Choice(["Done", "Open"].map(str::to_owned).into()),
                false,
            ),
            ("Secret", Is::Text, true),
        ] {
            let add = Step::AddValue {
                thing: thing.clone(),
                label: label.into(),
                means: None,
                is,
                required: false,
                personal,
            };
            w.step(&sari, "system", add).expect("a value");
        }
    }
    let clock = w.clock();
    let draft = door_6::draft(w.at(&clock), &sari, "system").expect("a draft");
    w.installs(&sari, &draft).expect("installed");
    let named = [
        ("p01_person_name", text("Budi")),
        ("p03_person_secret", text("x")),
    ];
    w.made(&sari, "local/system/record_person", "person", &named);
}
