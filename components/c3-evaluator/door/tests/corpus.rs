//! **Every example of the standard's corpus, computed** (PROOF-6, D-13):
//! its facts recorded in a kernel of its own, its action held against the
//! constraints, its questions asked — through the doors alone. An example
//! rejected by a rule of the form (`CONCEPT-18`) is the write gate's, and is
//! counted here, not run.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use evaluator::{door_3, door_6};
use kernel::{Action, Fact, FactKind, Id, Time, Value as Held, door_1, door_9, door_13};
use model_store::door_1::SetFingerprint;
use model_store::door_14::Value as Written;
use model_store::door_16::{self, Example, ExampleFact, ExampleKind};
use model_store::{ModelStore, door_14, door_44};

const LIBRARY: &[&str] = &[
    "calc",
    "card-templates",
    "code-lists",
    "item",
    "party",
    "payment",
];

fn id(n: usize) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).expect("an identifier")
}

fn folder(name: &str) -> PathBuf {
    let name = format!("uniti-evaluator-{}-{name}", std::process::id());
    let path = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&path);
    path
}

/// A unit as a fact shows it: `IDR/day`.
fn unit(powers: &door_14::Powers) -> String {
    let one = |(code, p): (&String, &i64)| {
        let power = ["", "", "²", "³"][usize::try_from(p.unsigned_abs()).expect("small")];
        format!("{code}{power}")
    };
    let above: Vec<String> = powers.iter().filter(|x| *x.1 > 0).map(one).collect();
    let below = powers.iter().filter(|x| *x.1 < 0).map(one);
    above.join("·") + &below.map(|b| format!("/{b}")).collect::<String>()
}

struct Run<'a> {
    names: BTreeMap<String, Id>,
    labels: BTreeMap<&'a str, Id>,
    next: usize,
}

impl<'a> Run<'a> {
    /// Each entity an identifier in the order of its local name (PROOF-31).
    fn new(e: &'a Example) -> Run<'a> {
        let mut names: BTreeSet<&str> = BTreeSet::new();
        for f in e.facts.iter().chain(e.action.iter().flat_map(|a| &a.facts)) {
            names.insert(&f.entity);
            if let Some(Written::Entity(other)) = &f.value {
                names.insert(other);
            }
        }
        if let Some(a) = &e.action {
            names.extend(a.actor.as_deref());
            names.extend(a.approver.as_deref());
        }
        names.extend(e.questions.iter().map(|q| q.entity.as_str()));
        let names = names.iter().enumerate();
        Run {
            names: names.map(|(n, e)| ((*e).to_owned(), id(n + 1))).collect(),
            labels: BTreeMap::new(),
            next: 0x10000,
        }
    }

    fn fresh(&mut self) -> Id {
        self.next += 1;
        id(self.next)
    }

    fn value(&self, v: &Written) -> Held {
        match v {
            Written::Number { number, unit: of } => Held::Number {
                number: number.clone(),
                unit: of.as_ref().map(unit),
            },
            Written::Text { text, lang } => Held::Text {
                text: text.clone(),
                lang: lang.clone(),
            },
            Written::YesNo(x) => Held::YesNo(*x),
            Written::Date(s) => Held::Date(s.clone()),
            Written::Instant(s) => Held::Instant(s.clone()),
            Written::Choice(c) | Written::Concept(c) => Held::Choice(c.clone()),
            Written::Entity(e) => Held::Reference(self.names[e].clone()),
            // 12.5% is a way of writing 0.125.
            Written::Percent(p) => {
                let n = evaluator::Number::percent(p).expect("small");
                let n = n.and_then(|n| n.value.write()).expect("a percentage");
                Held::Number {
                    number: n,
                    unit: None,
                }
            }
        }
    }

    fn fact(&mut self, f: &'a ExampleFact) -> Fact {
        use door_16::FactKind as K;
        let id = self.fresh();
        if !f.label.is_empty() {
            self.labels.insert(&f.label, id.clone());
        }
        Fact {
            id,
            entity: self.names[&f.entity].clone(),
            property: f.property.clone(),
            value: f.value.as_ref().map(|v| self.value(v)),
            valid: Time::parse(&f.valid).expect("a valid time"),
            kind: match f.kind {
                None => FactKind::Statement,
                Some(K::Replacement) => FactKind::Replacement,
                Some(K::Ending) => FactKind::Ending,
                Some(K::Correction) => FactKind::Correction,
                Some(K::Retraction) => FactKind::Retraction,
                Some(K::Redaction) => FactKind::Redaction,
            },
            target: f.target.as_ref().map(|t| self.labels[t.as_str()].clone()),
            version: "example/module@v1".into(),
        }
    }

    fn action(&mut self, recorded: &str, facts: Vec<Fact>) -> Action {
        Action {
            id: self.fresh(),
            recorded: recorded.into(),
            actor: id(0xffff),
            on_behalf_of: None,
            approver: None,
            approval: None,
            source: "example".into(),
            name: None,
            reason: Some("an example".into()),
            confidence: None,
            authority: None,
            task: None,
            request_key: None,
            kind: None,
            attachments: Vec::new(),
            facts,
        }
    }
}

/// What went otherwise than the example expects.
fn run(
    graph: &ModelStore,
    set: &SetFingerprint,
    module: &str,
    e: &Example,
    at: &Path,
) -> Vec<String> {
    let plans = door_14::plans(graph, set).expect("its plans");
    let mut kernel = door_9::birth(at, door_9::Kind::Example, &e.zone).expect("a kernel");
    let mut register = vec![door_9::Property {
        address: "standard/type".into(),
        many: true,
        searchable: false,
    }];
    register.extend(plans.properties.iter().map(|(a, p)| door_9::Property {
        address: a.clone(),
        many: p.many,
        searchable: false,
    }));
    door_9::register(&mut kernel, &register).expect("registered");

    let seconds = |s: &str| {
        let zone = shared::written::offset_seconds(&e.zone).expect("a zone");
        let t = Time::parse(s).expect("a recorded time");
        t.seconds(zone).expect("a recorded time")
    };
    let instant = |s: &str| shared::written::write_instant(seconds(s), 0).expect("an instant");
    let mut run = Run::new(e);
    // A label may be used before the fact it names is written: the order is
    // that of recording.
    let mut facts: Vec<&ExampleFact> = e.facts.iter().collect();
    facts.sort_by_key(|f| seconds(&f.recorded));
    let mut actions = Vec::new();
    for f in facts {
        let fact = run.fact(f);
        actions.push(run.action(&instant(&f.recorded), vec![fact]));
    }
    if !actions.is_empty() {
        door_1::add(&mut kernel, 0, &actions).expect("its facts recorded");
    }

    let mut problems = Vec::new();
    if let Some(a) = &e.action {
        let facts = a.facts.iter().map(|f| run.fact(f)).collect();
        let mut action = run.action(&instant(&a.recorded), facts);
        if let Some(actor) = &a.actor {
            action.actor = run.names[actor].clone();
        }
        action.approver = a.approver.as_ref().map(|x| run.names[x].clone());
        action.kind = a.kind.clone();
        let checked = match door_3::check(&kernel, graph, set, &action) {
            Ok(checked) => checked,
            Err(e) => return vec![e.to_string()],
        };
        let got = format!("{:?}", checked.refused);
        match &a.rejected_by {
            None if checked.refused.is_empty() => {
                let last = door_13::state(&kernel).last;
                door_1::add(&mut kernel, last, &[action]).expect("the action recorded");
            }
            None => problems.push(format!("accepted, got {got}")),
            Some((by, entity, at)) => {
                let by = match by.contains('/') {
                    true => by.clone(),
                    false => format!("{module}/{by}"),
                };
                let one = checked.refused.iter().any(|n| {
                    entity.as_ref().is_none_or(|e| run.names[e] == n.entity)
                        && at.as_ref().is_none_or(|t| n.at.to_string() == *t)
                });
                if !one || checked.refused.iter().any(|n| n.constraint != by) {
                    problems.push(format!("rejected by {by}, got {got}"));
                }
            }
        }
    }
    let asked = match door_6::questions(&kernel, graph, set, &e.questions, &run.names) {
        Ok(asked) => asked,
        Err(e) => return vec![e.to_string()],
    };
    for (q, a) in e.questions.iter().zip(asked) {
        if !a.passed {
            problems.push(format!(
                "{}.{}: expected {:?}, got {:?}",
                q.entity, q.property, q.result, a.given
            ));
        }
    }
    problems
}

#[test]
fn every_example_gives_what_it_expects() {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("corpus: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return;
    };
    let corpus = Path::new(&corpus);
    let list = std::fs::read_to_string(corpus.join("fingerprints.tsv")).expect("the corpus list");
    // The documents of each case, by its folder.
    let mut cases: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for line in list.lines() {
        let path = line.split('\t').next().unwrap_or("");
        let text = std::fs::read_to_string(corpus.join(path)).expect("a document");
        let (case, name) = path.rsplit_once('/').expect("a case");
        let of = cases.entry(case.to_owned()).or_default();
        of.push((name.to_owned(), text));
    }
    let library: Vec<(String, String)> = LIBRARY
        .iter()
        .flat_map(|l| {
            cases
                .get(&format!("standard/{l}"))
                .cloned()
                .unwrap_or_default()
        })
        .collect();
    let at = folder("corpus");
    let (mut kinds, mut form, mut problems) = ([0; 3], 0, Vec::new());
    for (case, modules) in cases.iter().filter(|c| c.0.starts_with("standard/")) {
        let graph = model_store::start::open(&at.join(case).join("models")).expect("a store");
        // Most modules of the standard's cases are written only as far as
        // the case needs: drafts, as the graph knows them.
        let others = library.iter().filter(|l| !modules.contains(l));
        let drafts: Vec<&str> = modules.iter().chain(others).map(|m| &*m.1).collect();
        for (name, _) in modules {
            // `owner.name@v1.json`.
            let (address, version) = name.trim_end_matches(".json").split_once('@').expect(name);
            let module = (&*address.replacen('.', "/", 1), version);
            let compiled = door_44::compile(&graph, &[module], &drafts).expect("a set");
            assert_eq!(compiled.findings, [], "{case}: {name}");
            let set = compiled.set;
            let examples = door_16::examples(&graph, &set, module.0).expect("its examples");
            for (address, e) in &examples {
                let by_form = |a: &door_16::ExampleAction| {
                    let by = a.rejected_by.as_ref().map(|r| r.0.as_str()).unwrap_or("");
                    by.split_once('-').is_some_and(|(rule, n)| {
                        rule.chars().all(|c| c.is_ascii_uppercase()) && n.parse::<u32>().is_ok()
                    })
                };
                if e.action.as_ref().is_some_and(by_form) {
                    form += 1;
                    continue;
                }
                kinds[match e.kind {
                    ExampleKind::Compute => 0,
                    ExampleKind::Accept => 1,
                    _ => 2,
                }] += 1;
                let name = format!("{}-{version}", address.replace('/', "."));
                for p in run(&graph, &set, module.0, e, &at.join(case).join(name)) {
                    problems.push(format!("{case}: {address}: {p}"));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&at);
    eprintln!(
        "corpus: {} compute, {} accept, {} reject by a constraint; {form} reject by a rule of the form, not run here; {} otherwise than expected",
        kinds[0],
        kinds[1],
        kinds[2],
        problems.len()
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(kinds.iter().all(|n| *n > 0));
}
