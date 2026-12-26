//! The examples of the standard's corpus, each prepared in a kernel of its
//! own: shared by the tests of the evaluator and of the two gates.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use kernel::{Action, Fact, FactKind, Id, Kernel, Time, Value as Held, door_1, door_9};
use model_store::door_1::SetFingerprint;
use model_store::door_14::Value as Written;
use model_store::door_16::{self, Example, ExampleAction, ExampleFact};
use model_store::{ModelStore, door_14, door_44};

const LIBRARY: &[&str] = &[
    "calc",
    "card-templates",
    "code-lists",
    "item",
    "party",
    "payment",
];

pub fn id(n: usize) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).expect("an identifier")
}

pub fn folder(name: &str) -> PathBuf {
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

pub struct Run<'a> {
    pub names: BTreeMap<String, Id>,
    labels: BTreeMap<&'a str, Id>,
    next: usize,
}

impl<'a> Run<'a> {
    /// Each entity an identifier in the order of its local name (PROOF-31).
    pub fn new(e: &'a Example) -> Run<'a> {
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
        if let Some(sees) = &e.sees {
            names.insert(&sees.reader);
            names.extend(sees.questions.iter().map(|q| q.entity.as_str()));
        }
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

    pub fn fact(&mut self, f: &'a ExampleFact) -> Fact {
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

    pub fn action(&mut self, recorded: &str, facts: Vec<Fact>) -> Action {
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
            sent: None,
            kind: None,
            proposed: None,
            attachments: Vec::new(),
            facts,
        }
    }
}

/// The kernel of an example, its starting facts recorded, never checked
/// (PROOF-30).
pub fn prepare<'a>(
    graph: &ModelStore,
    set: &SetFingerprint,
    e: &'a Example,
    at: &Path,
) -> (Kernel, Run<'a>) {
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
    let mut run = Run::new(e);
    // A label may be used before the fact it names is written: the order is
    // that of recording.
    let mut facts: Vec<&ExampleFact> = e.facts.iter().collect();
    facts.sort_by_key(|f| seconds(e, &f.recorded));
    let mut actions = Vec::new();
    for f in facts {
        let fact = run.fact(f);
        actions.push(run.action(&instant(e, &f.recorded), vec![fact]));
    }
    if !actions.is_empty() {
        door_1::add(&mut kernel, 0, &actions).expect("its facts recorded");
    }
    (kernel, run)
}

/// A recorded time of an example, in seconds.
pub fn seconds(e: &Example, s: &str) -> i64 {
    let zone = shared::written::offset_seconds(&e.zone).expect("a zone");
    let t = Time::parse(s).expect("a recorded time");
    t.seconds(zone).expect("a recorded time")
}

pub fn instant(e: &Example, s: &str) -> String {
    shared::written::write_instant(seconds(e, s), 0).expect("an instant")
}

/// Whether a rule of the form refuses it, as `CONCEPT-18`.
pub fn by_form(a: &ExampleAction) -> bool {
    let by = a.rejected_by.as_ref().map(|r| r.0.as_str()).unwrap_or("");
    by.split_once('-').is_some_and(|(rule, n)| {
        rule.chars().all(|c| c.is_ascii_uppercase()) && n.parse::<u32>().is_ok()
    })
}

/// Runs `one` on every example of the cases of the corpus whose folder
/// begins with `which`; gives what went otherwise.
/// `None` where there is no corpus, and no need of one.
pub fn each(
    name: &str,
    which: &str,
    mut one: impl FnMut(&ModelStore, &SetFingerprint, &str, &Example, &Path) -> Vec<String>,
) -> Option<Vec<String>> {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("corpus: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return None;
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
    let of = |l: &&str| cases.get(&format!("standard/{l}")).cloned();
    let library: Vec<(String, String)> = LIBRARY.iter().filter_map(of).flatten().collect();
    let at = folder(name);
    let mut problems = Vec::new();
    for (case, modules) in cases.iter().filter(|c| c.0.starts_with(which)) {
        let others = library.iter().filter(|l| !modules.contains(l));
        let others: Vec<&str> = others.map(|m| &*m.1).collect();
        problems.extend(examples(&at.join(case), case, modules, &others, &mut one));
    }
    let _ = std::fs::remove_dir_all(&at);
    Some(problems)
}

/// Every example of these modules, each named `owner.name@v1.json`.
pub fn examples(
    at: &Path,
    case: &str,
    modules: &[(String, String)],
    others: &[&str],
    one: &mut impl FnMut(&ModelStore, &SetFingerprint, &str, &Example, &Path) -> Vec<String>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let graph = model_store::start::open(&at.join("models")).expect("a store");
    // Most modules of the standard's cases are written only as far as the
    // case needs: drafts, as the graph knows them.
    let own = modules.iter().map(|m| &*m.1);
    let drafts: Vec<&str> = own.chain(others.iter().copied()).collect();
    for (name, _) in modules {
        let (address, version) = name.trim_end_matches(".json").split_once('@').expect(name);
        let module = (&*address.replacen('.', "/", 1), version);
        let compiled = door_44::compile(&graph, &[module], &drafts).expect("a set");
        assert_eq!(compiled.findings, [], "{case}: {name}");
        let set = compiled.set;
        for (address, e) in &door_16::examples(&graph, &set, module.0).expect("its examples") {
            let name = format!("{}-{version}", address.replace('/', "."));
            for p in one(&graph, &set, module.0, e, &at.join(name)) {
                problems.push(format!("{case}: {address}: {p}"));
            }
        }
    }
    problems
}
