//! **The stories of the base modules' rules, through the write gate**: each
//! starts at the founding of Nusantara by Sari, and goes on step by step.
//! The rules that refuse a step are those the story says
//! (`tools/base-rules/stories.py`, judged there by the standard's reference
//! calculator) — unless a check of the gate's own, before the constraints,
//! refuses it first: those are listed here, one by one.
//!
//! *Not yet:* what an agent does, and every step after one that needs it
//! (slice 4 of stage 1) — but in the story of who sees what, where only what
//! is asked of an agent or its task is left out; a value made unreadable
//! (stage 3).

mod package;

use std::collections::{BTreeMap, BTreeSet};

use kernel::{FactKind, Id, Kernel, Time, Value, door_9};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{ModelStore, door_44};
use module_lifecycle::door_2::{Founding, found};
use module_lifecycle::start;
use reactions_and_clock::door_1 as the_clock;
use read_gate::door_1::{Asked, Cell, one};
use shared::json::Json;
use write_gate::door_1::{After, By, Call, Content, Given, One, Part, Sent, submit};
use write_gate::{Answer, Source};

use package::{folder, package, store};

/// Refused before the constraints are read, in its words: by a fence (stage
/// 3), or by the form (stages 2 and 4).
const EARLIER: &[(&str, &[&str])] = &[
    // A type is never ended, and what the system rests on stays what it is
    // (F-18, F-27).
    ("Dewi ends the organisation itself", &["CONCEPT-14"]),
    (
        "Dewi ends the organisation, the system, and founds her own in one action",
        &["CONCEPT-14"],
    ),
    (
        "Dewi ends the types of the organisation, the system, and Sari's passkey from 2030",
        &["CONCEPT-14"],
    ),
    (
        "Sari says she was a club in 2019, with an e-mail",
        &["before_its_concept"],
    ),
    // A setting is changed by "change a setting" alone (C2, settings, 5;
    // F-47, 3), never directly.
    ("Dewi changes the language", &["action_not_fitting_kind"]),
    (
        "Dewi states the club fee directly",
        &["action_not_fitting_kind"],
    ),
    // So there is no such person.
    ("and the friend records a person", &["FACT-20"]),
    // Founding is no kind of action the doors take (F-10).
    ("Rina founds it again", &["action_not_fitting_kind"]),
    (
        "Dewi founds her own from that day",
        &["action_not_fitting_kind"],
    ),
];

/// The set of the birth package and the modules a story adds; installing
/// them is stage 5's.
struct With(SetFingerprint);

impl SetResolver<Kernel> for With {
    type Error = std::convert::Infallible;

    fn set(&self, _: &Kernel, _: At) -> Result<Option<SetFingerprint>, Self::Error> {
        Ok(Some(self.0.clone()))
    }
}

fn parts<'j>(x: &'j Json, key: &str) -> &'j [(String, Json)] {
    x.get(key).and_then(Json::as_object).unwrap_or_default()
}

fn list<'j>(x: &'j Json, key: &str) -> &'j [Json] {
    match x.get(key) {
        Some(Json::List(l)) => l,
        _ => &[],
    }
}

fn word<'j>(x: &'j Json, key: &str) -> Option<&'j str> {
    x.get(key).and_then(Json::as_text)
}

/// One fact recorded in the story, to be found as a later step's target.
struct Row {
    entity: Id,
    property: String,
    value: Option<Value>,
    id: Id,
}

struct Story {
    names: BTreeMap<String, Id>,
    rows: Vec<Row>,
}

impl Story {
    fn id(&mut self, name: &str) -> Id {
        let next = self.names.len() + 1;
        let new = || Id::parse(&format!("00000000-0000-4000-8000-{next:012x}"));
        let id = self.names.entry(name.to_owned());
        id.or_insert_with(|| new().expect("an identifier")).clone()
    }

    fn value(&mut self, v: &Json) -> Value {
        let (kind, of) = &v.as_object().expect("a value")[0];
        match (kind.as_str(), of) {
            ("text", Json::Text(t)) => package::text(t),
            ("entity", Json::Text(e)) => Value::Reference(self.id(e)),
            ("choice" | "concept", Json::Text(c)) => Value::Choice(c.clone()),
            ("instant", Json::Text(i)) => Value::Instant(i.clone()),
            ("yes_no", Json::YesNo(x)) => Value::YesNo(*x),
            ("date", Json::Text(d)) => Value::Date(d.clone()),
            ("number", Json::Text(n)) => Value::Number {
                number: n.clone(),
                unit: None,
            },
            other => panic!("{other:?}"),
        }
    }

    /// "entity.property", the last recorded; with "=value", the last with
    /// that value; with "!", the last that states one.
    fn target(&mut self, property: &str, written: &str) -> Id {
        let (name, value) = match written.split_once('=') {
            Some((name, value)) => (name, Some(Value::Reference(self.id(value)))),
            None => (written, None),
        };
        let states = name.ends_with('!');
        let entity = self.id(name.split('.').next().expect("an entity"));
        let is = |r: &&Row| {
            r.entity == entity
                && r.property == property
                && (value.is_none() || r.value == value)
                && (!states || r.value.is_some())
        };
        let row = self.rows.iter().rev().find(is);
        let row = row.unwrap_or_else(|| panic!("{written}: no fact recorded before"));
        row.id.clone()
    }

    fn given(&mut self, f: &Json) -> Given {
        let property = word(f, "property").expect("a property").to_owned();
        Given {
            entity: self.id(word(f, "entity").expect("an entity")),
            value: f.get("value").map(|v| self.value(v)),
            valid: word(f, "valid").map(|t| Time::parse(t).expect("a time")),
            kind: match word(f, "kind") {
                None => FactKind::Statement,
                Some("correction") => FactKind::Correction,
                Some("replacement") => FactKind::Replacement,
                Some("ending") => FactKind::Ending,
                Some("retraction") => FactKind::Retraction,
                Some("redaction") => FactKind::Redaction,
                Some(other) => panic!("{other}"),
            },
            target: word(f, "target").map(|t| self.target(&property, t)),
            property,
        }
    }

    fn call(&mut self, s: &Json) -> Call {
        let mut entities: BTreeMap<String, Vec<One>> = BTreeMap::new();
        for (role, ones) in parts(s, "entities") {
            let Json::List(ones) = ones else { panic!() };
            for one in ones {
                let given = parts(one, "given").iter();
                let given = given.map(|(p, v)| (p.clone(), Part::Value(self.value(v))));
                let given = given.collect();
                let one = One {
                    id: word(one, "id").map(|n| self.id(n)),
                    new: one.get("new") == Some(&Json::YesNo(true)),
                    given,
                    ..One::default()
                };
                entities.entry(role.clone()).or_default().push(one);
            }
        }
        Call {
            kind: word(s, "kind").expect("a kind").to_owned(),
            valid: word(s, "valid").map(|t| Time::parse(t).expect("a time")),
            entities,
        }
    }

    fn sent(&mut self, s: &Json) -> Sent {
        let facts = list(s, "facts");
        Sent {
            actor: self.id(word(s, "actor").expect("an actor")),
            approver: None,
            source: "story".into(),
            request_key: None,
            name: None,
            reason: word(s, "reason").map(str::to_owned),
            confidence: None,
            authority: None,
            attachments: Vec::new(),
            content: if facts.is_empty() {
                Content::Call(self.call(s))
            } else {
                Content::Facts(facts.iter().map(|f| self.given(f)).collect())
            },
        }
    }

    fn recorded(&mut self, kernel: &Kernel, position: u64) {
        let of = kernel::door_6::changes(kernel, position, 1).expect("the journal");
        for f in of.into_iter().flat_map(|(_, a)| a.facts) {
            self.rows.push(Row {
                entity: f.entity,
                property: f.property,
                value: f.value,
                id: f.id,
            });
        }
    }
}

/// Whether a step is done by an agent, or for one: an approver named, a
/// task, facts of a repair proposed.
fn of_an_agent(s: &Json) -> bool {
    s.get("approver").is_some()
        || s.get("task").is_some()
        || word(s, "actor") == Some("claude")
        || (s.get("kind").is_some() && !list(s, "facts").is_empty())
}

fn erases(s: &Json) -> bool {
    let kind = |f: &Json| word(f, "kind") == Some("redaction");
    list(s, "facts").iter().any(kind)
}

/// What refused, each once: a constraint by its own name.
fn refused_by(answer: &Answer) -> Option<BTreeSet<String>> {
    let reasons = match answer {
        Answer::Recorded(_) => return Some(BTreeSet::new()),
        Answer::Rejected(r) => &r.reasons,
        _ => return None,
    };
    let name = |by: &Source| match by {
        Source::Constraint { address, .. } => {
            let name = address.rsplit('/').next();
            name.unwrap_or_default().to_owned()
        }
        Source::Rule(rule) => (*rule).to_owned(),
        Source::Code(code) => code.word().to_owned(),
    };
    Some(reasons.iter().map(|r| name(&r.by)).collect())
}

/// The steps run, those left to a later slice, and what went otherwise.
fn tell(
    graph: &ModelStore,
    at: &std::path::Path,
    told: &Json,
    problems: &mut Vec<String>,
) -> (usize, usize) {
    let title = word(told, "title").expect("a title");
    let steps = list(told, "steps");
    let mut roots = vec![("uniti-base/birth", "v1")];
    for m in list(told, "modules") {
        let document = String::from_utf8(shared::canonical::canonical(m)).expect("text");
        start::bring_in(graph, &[&document]).expect("a module of the story");
        roots.push((word(m, "module").expect("its address"), "v1"));
    }
    let compiled = door_44::compile(graph, &roots, &[]).expect("a set");
    assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
    let with = With(compiled.set);

    let mut kernel = door_9::birth(at, door_9::Kind::Main, "+00:00").expect("a kernel");
    let mut story = Story {
        names: BTreeMap::new(),
        rows: Vec::new(),
    };
    let clock = |s: &Json| {
        let at = word(s, "recorded").expect("when it is recorded");
        the_clock::set(shared::written::instant_seconds(at).expect("an instant"))
    };
    let first = steps[0].get("step").expect("the founding");
    let given = |role: &str, part: &str| {
        let (_, ones) = parts(first, "entities").iter().find(|(r, _)| r == role)?;
        let Json::List(ones) = ones else { return None };
        let part = ones[0].get("given")?.get(part)?;
        word(part, "text").map(str::to_owned)
    };
    let founding = Founding {
        name: given("organisation", "name").expect("a name"),
        time_zone: given("organisation", "time_zone").expect("a time zone"),
        founder_name: given("founder", "founder_name").expect("a name"),
        founder_email: None,
        shell: given("shell", "shell").expect("its address"),
    };
    // As an installation does (door 9), which is not built yet: the
    // properties of the story's own modules.
    for m in list(told, "modules") {
        let module = word(m, "module").expect("its address");
        for (name, card) in parts(m, "content") {
            let Some(of) = card.get("type") else { continue };
            let one = door_9::Property {
                address: format!("{module}/{name}"),
                many: of.get("many").is_some(),
                searchable: false,
            };
            door_9::register(&mut kernel, &[one]).expect("registered");
        }
    }
    let sets = start::sets(graph);
    let born = found(&mut kernel, graph, &sets, &clock(first), &founding).expect("born");
    for (name, id) in [
        ("nusantara", born.organisation),
        ("sari", born.founder),
        ("invitation_sari", born.invitation),
        ("the_system", born.system),
        ("the_shell", born.shell),
    ] {
        story.names.insert(name.into(), id);
    }
    story.recorded(&kernel, 1);

    let mut releases = read_gate::start::releases(&kernel).expect("the record of releases");
    let reads = steps
        .iter()
        .any(|s| s.get("step").is_some_and(|s| s.get("sees").is_some()));
    let (mut run, mut left) = (1, 0);
    for (n, told) in steps.iter().enumerate().skip(1) {
        let s = told.get("step").expect("a step");
        let words = word(told, "words").expect("its words");
        let expected = list(told, "expected").iter().filter_map(Json::as_text);
        let mut expected: BTreeSet<String> = expected.map(str::to_owned).collect();
        if let Some(sees) = s.get("sees") {
            let name = |part: &str| word(sees, part).and_then(|n| story.names.get(n).cloned());
            let (Some(reader), Some(entity)) = (name("reader"), name("entity")) else {
                left += 1;
                continue;
            };
            let at = word(sees, "when").expect("when it is read");
            let clock = the_clock::set(shared::written::instant_seconds(at).expect("an instant"));
            let asked = Asked {
                reader: &reader,
                now: None,
                t: None,
                r: None,
            };
            let (of, from) = ((&kernel, graph), (&with, &clock));
            let found = one(of, from, &mut releases, &asked, &entity, None).expect("read");
            let mut open: BTreeSet<String> = BTreeSet::new();
            if let Some(e) = &found.of {
                open.insert("there".into());
                let shown = e.properties.iter().filter(|(_, c)| **c != Cell::Closed);
                open.extend(shown.map(|(p, _)| p.rsplit('/').next().unwrap_or(p).to_owned()));
            }
            run += 1;
            if open != expected {
                problems.push(format!(
                    "{title} — {words}: expected {expected:?}, got {open:?}"
                ));
            }
            continue;
        }
        if of_an_agent(s) || (erases(s) && expected.is_empty()) {
            // Refused, it changed nothing, and the story goes on without it.
            if expected.is_empty() && !reads {
                return (run, steps.len() - n);
            }
            left += 1;
            continue;
        }
        if let Some((_, earlier)) = EARLIER.iter().find(|(w, _)| *w == words) {
            expected = earlier.iter().map(|e| (*e).to_owned()).collect();
        }
        let sent = story.sent(s);
        // Identity submits what is confirmed on the system's own pages.
        let confirmed = [
            "/invite",
            "/register_passkey",
            "/revoke_passkey",
            "/allow_client",
            "/approve",
        ];
        let kind = word(s, "kind").unwrap_or_default();
        let by = if confirmed.iter().any(|k| kind.ends_with(k)) {
            By::Identity
        } else {
            By::Doors
        };
        let answers = submit(
            &mut kernel,
            graph,
            &with,
            &clock(s),
            &by,
            &[sent],
            After::Stop,
        );
        run += 1;
        let refused = refused_by(&answers[0]);
        if refused.as_ref() != Some(&expected) {
            let got = match &refused {
                Some(r) => format!("{r:?}"),
                None => format!("{:?}", answers[0]),
            };
            problems.push(format!(
                "{title} — {words}: expected {expected:?}, got {got}"
            ));
            // What follows rests on it.
            return (run, steps.len() - n);
        }
        if let Answer::Recorded(r) = &answers[0] {
            story.recorded(&kernel, r.position);
        }
    }
    (run, left)
}

#[test]
fn every_story_goes_as_it_is_told() {
    let Some(package) = package() else { return };
    let corpus = std::env::var("UNITI_CORPUS").expect("the corpus");
    let told = std::path::Path::new(&corpus).join("stories.json");
    let told = std::fs::read_to_string(told).expect("run tools/base-rules/export.py");
    let Json::List(stories) = shared::json::read(&told).expect("JSON") else {
        panic!("not a list")
    };
    let at = folder("stories");
    let (mut run, mut left, mut problems) = (0, 0, Vec::new());
    for (n, story) in stories.iter().enumerate() {
        // A store of its own: two stories may add the same module.
        let at = at.join(n.to_string());
        let graph = store(&at, &package);
        let (r, l) = tell(&graph, &at.join("kernel"), story, &mut problems);
        run += r;
        left += l;
    }
    eprintln!(
        "stories: {} told; {run} steps run, {left} left after one not built yet",
        stories.len()
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(run > 90, "{run}");
    let _ = std::fs::remove_dir_all(&at);
}
