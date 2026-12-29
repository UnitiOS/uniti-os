//! **What an example may do that nothing else may**, in its own kernel and in
//! no other, whoever asks: its starting facts enter unchecked while that is
//! empty (F-67); and facts written out name the kind of action they are of,
//! each held against it (F-69).

#[allow(dead_code)]
#[path = "../../../c3-evaluator/door/tests/example/mod.rs"]
mod example;
#[allow(dead_code)]
#[path = "../../../c10-module-lifecycle/door/tests/package/mod.rs"]
mod package;
#[allow(dead_code)]
mod started;

use std::path::Path;

use kernel::door_9::{self, Kind};
use kernel::{FactKind, Id, Kernel, Time, Value, door_6, door_8, door_13};
use model_store::ModelStore;
use model_store::door_1::SetFingerprint;
use model_store::door_14;
use model_store::door_16::{Example, ExampleFact};
use module_lifecycle::Sets;
use module_lifecycle::door_2::{Born, Founding, found, trial};
use reactions_and_clock::door_1 as the_clock;
use started::{Of, Started};
use write_gate::door_1::{
    After, By, Call, Content, Given, NotStarted, One, Sent, Starting, identifier, start, submit,
};
use write_gate::{Answer, Source};

const TYPE: &str = "standard/type";
const STATUS: &str = "demo/approval/status";
/// 1 December 2026, 09:00 in Jakarta.
const NINE: i64 = 1_796_090_400;

/// `demo/approval`, and its example of an order approved.
fn with(name: &str, one: impl FnMut(&ModelStore, &SetFingerprint, &Example, &Path)) {
    let of = ("rules/demo.approval", "approved_through_its_kind");
    example_of(name, of, one);
}

/// One example of a module of the system's corpus, with its set and a folder
/// for its kernel.
fn example_of(
    name: &str,
    (module, its): (&str, &str),
    mut one: impl FnMut(&ModelStore, &SetFingerprint, &Example, &Path),
) {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("starting: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return;
    };
    let text = Path::new(&corpus).join(format!("system/{module}@v1.json"));
    let text = std::fs::read_to_string(text).expect("the module");
    let module = module.rsplit_once('/').expect("its folder").1;
    let mut met = 0;
    let at = example::folder(name);
    let mut each = |graph: &ModelStore, set: &SetFingerprint, _: &str, e: &Example, at: &Path| {
        if at.ends_with(format!("{module}.{its}-v1")) {
            met += 1;
            one(graph, set, e, at);
        }
        Vec::new()
    };
    let module = (format!("{module}@v1.json"), text);
    example::examples(&at, name, &[module], &[], &mut each);
    assert_eq!(met, 1);
    let _ = std::fs::remove_dir_all(&at);
}

/// A choice, or a concept, of the module.
fn choice(s: &str) -> Option<Value> {
    Some(Value::Choice(format!("demo/approval/{s}")))
}

fn time(s: &str) -> Time {
    Time::parse(s).expect("a time")
}

const MORNING: &str = "2026-10-10T09:00:00+07:00";

fn stated(entity: &Id, property: &str, value: Option<Value>) -> Starting {
    Starting {
        entity: entity.clone(),
        property: property.into(),
        value,
        valid: time("2026-10-10"),
        recorded: time(MORNING),
        kind: FactKind::Statement,
        target: None,
    }
}

fn touching(entity: &Id, kind: FactKind, value: Option<Value>, target: usize) -> Starting {
    Starting {
        kind,
        target: Some(target),
        ..stated(entity, STATUS, value)
    }
}

/// An organisation in use, and what its kernel is read with.
struct InUse<'a> {
    graph: &'a ModelStore,
    sets: &'a Sets<'a>,
    born: Born,
}

/// Every kernel that is no example's: main and test, empty and in use. What
/// `one` does to it records nothing.
fn others(name: &str, mut one: impl FnMut(&mut Kernel, &str)) {
    kernels(name, |kernel, which, _| {
        let before = door_13::state(kernel).last;
        one(kernel, which);
        assert_eq!(door_13::state(kernel).last, before, "{which}");
    });
}

fn kernels(name: &str, mut one: impl FnMut(&mut Kernel, &str, Option<InUse<'_>>)) {
    let Some(mut package) = package::package() else {
        return;
    };
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content/demo");
    for file in std::fs::read_dir(content).expect("a folder") {
        let path = file.expect("a file").path();
        if path.extension().is_some_and(|x| x == "json") {
            package.push(std::fs::read_to_string(path).expect("a document"));
        }
    }
    let at = package::folder(name);
    let graph = package::store(&at, &package);
    let sets = module_lifecycle::start::sets(&graph);
    let clock = the_clock::set(NINE);
    let founding = Founding {
        name: "PT Nusantara Sejahtera".into(),
        time_zone: "+07:00".into(),
        founder_name: "Sari Wulandari".into(),
        founder_email: None,
        shell: "https://shell.example".into(),
    };
    for (kind, word) in [(Kind::Main, "main"), (Kind::Test, "test")] {
        let at = at.join(word);
        let mut kernel = door_9::birth(&at, kind, "+07:00").expect("a kernel");
        one(&mut kernel, &format!("{word}, empty"), None);
        let born = match kind {
            Kind::Main => found(&mut kernel, &graph, &sets, &clock, &founding),
            _ => trial(
                &mut kernel,
                &graph,
                &sets,
                &clock,
                &founding,
                "demo/trial@v1",
            ),
        };
        let (graph, sets) = (&graph, &sets);
        let born = born.expect("born");
        let in_use = Some(InUse { graph, sets, born });
        one(&mut kernel, &format!("{word}, in use"), in_use);
    }
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn what_an_example_may_no_other_kernel_takes() {
    with("alone", |graph, set, e, at| {
        let mut of = Started::new(graph, set, e, at).expect("started");
        let last = door_13::state(&of.kernel).last;
        assert_eq!(last, 1, "one recorded time, one action");
        let (facts, _) = of.read(e);
        let sets = Of(set.clone());
        let again = start(&mut of.kernel, graph, &sets, &facts);
        assert_eq!(again, Err(NotStarted::Begun));
        assert_eq!(door_13::state(&of.kernel).last, last);
        others("alone", |kernel, which| {
            let refused = start(kernel, graph, &sets, &facts);
            assert_eq!(refused, Err(NotStarted::NotAnExample), "{which}");
            let sari = of.run.names["omar"].clone();
            let status = Given::statement(&sari, STATUS, choice("approved").expect("one"));
            for kind in [None, Some("demo/approval/approve_order".to_owned())] {
                let by = By::Example {
                    kind,
                    on_behalf_of: None,
                };
                let key = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11";
                let sent = Sent {
                    request_key: Some(key.into()),
                    ..sent(&sari, vec![status.clone()])
                };
                let told = one(kernel, (graph, set), &by, &sent);
                let only = "an example's action is recorded in the kernel of an example only";
                assert_eq!(told, Answer::Door(only.into()), "{which}");
                let kept = door_8::by_request_key(kernel, &sari, key).expect("read");
                assert_eq!(kept, None, "{which}: nor is it kept as rejected");
            }
        });
    });
}

/// A value, its replacement, and the correction of that, written in no order
/// and recorded at one time: three actions, what is touched first; what
/// touches nothing is with the first.
#[test]
fn what_is_touched_at_one_recorded_time_is_recorded_before() {
    with("chain", |graph, set, e, at| {
        let mut of = Started::bare(graph, set, e, at);
        let order = of.run.names["o1"].clone();
        let later = |f| Starting {
            valid: time("2026-10-11"),
            ..f
        };
        let facts = [
            later(touching(&order, FactKind::Correction, choice("draft"), 1)),
            later(touching(
                &order,
                FactKind::Replacement,
                choice("submitted"),
                3,
            )),
            Starting {
                recorded: time("2026-10-09"),
                ..stated(&of.run.names["sam"], TYPE, choice("Person"))
            },
            stated(&order, STATUS, choice("draft")),
            stated(&order, TYPE, choice("Order")),
        ];
        let given = start(&mut of.kernel, graph, &Of(set.clone()), &facts);
        let given = given.expect("started");
        let all = door_6::changes(&of.kernel, 1, 100).expect("the journal");
        let place = |id: &Id| given.iter().position(|g| g == id).expect("given");
        let recorded: Vec<(&str, Vec<usize>)> = all
            .iter()
            .map(|(_, a)| {
                let facts = a.facts.iter().map(|f| place(&f.id)).collect();
                (a.recorded.as_str(), facts)
            })
            .collect();
        let expected = [
            // A date is the start of its day in the example's zone.
            ("2026-10-09T00:00:00+07:00", vec![2]),
            (MORNING, vec![3, 4]),
            (MORNING, vec![1]),
            (MORNING, vec![0]),
        ];
        assert_eq!(recorded, expected);
        let names: Vec<&Id> = of.run.names.values().collect();
        for (_, a) in &all {
            assert_eq!(a.source, "example");
            assert!(!names.contains(&&a.actor), "a name for nobody in it");
            let versions = a.facts.iter().all(|f| f.version == "demo/approval@v1");
            assert!(versions, "{:?}", a.facts);
        }
    });
}

#[test]
fn one_that_cannot_be_recorded_records_none() {
    with("none", |graph, set, e, at| {
        let mut of = Started::bare(graph, set, e, at);
        let (order, sam) = (&of.run.names["o1"].clone(), &of.run.names["sam"].clone());
        let (first, submitted) = (stated(order, STATUS, choice("draft")), choice("submitted"));
        let replaces = |target| touching(order, FactKind::Replacement, submitted.clone(), target);
        let earlier = Starting {
            recorded: time("2026-10-09"),
            ..replaces(0)
        };
        let person = stated(order, "demo/approval/position", choice("staff"));
        let unknown = stated(order, "demo/approval/colour", choice("red"));
        let nothing = stated(order, TYPE, choice("Colour"));
        let no_value = stated(order, STATUS, None);
        for (second, rule) in [
            (unknown, "CONCEPT-6"),
            (nothing, "FACT-7"),
            (no_value, "FACT-2"),
            (replaces(7), "FACT-9"),
            (replaces(1), "FACT-9"),
            (earlier, "FACT-9"),
            (touching(sam, FactKind::Ending, None, 0), "FACT-9"),
            (
                Starting {
                    target: Some(0),
                    ..person
                },
                "FACT-9",
            ),
        ] {
            let facts = [first.clone(), second];
            let told = start(&mut of.kernel, graph, &Of(set.clone()), &facts);
            let is = matches!(&told, Err(NotStarted::Fact { which: 1, rule: r, .. }) if *r == rule);
            assert!(is, "{rule}: {told:?}");
            assert_eq!(door_13::state(&of.kernel).last, 0, "none is recorded");
        }
        let told = start(&mut of.kernel, graph, &Of(set.clone()), &[first]);
        assert!(told.is_ok(), "it may still start: {told:?}");
    });
}

/// An order approved, by no kind of action: what a constraint refuses of an
/// action is a starting fact like any other (PROOF-30).
#[test]
fn starting_facts_are_not_checked_and_an_action_is() {
    with("checked", |graph, set, e, at| {
        let mut of = Started::bare(graph, set, e, at);
        let (order, other) = (of.run.names["o1"].clone(), of.run.names["t1"].clone());
        let sets = Of(set.clone());
        let approved = |order: &Id| {
            [
                (order.clone(), TYPE, "Order"),
                (order.clone(), STATUS, "approved"),
            ]
        };
        let facts = approved(&order).map(|(e, p, v)| stated(&e, p, choice(v)));
        start(&mut of.kernel, graph, &sets, &facts).expect("started");
        let facts = approved(&other);
        let facts = facts.map(|(e, p, v)| Given::statement(&e, p, choice(v).expect("one")));
        let sent = sent(&of.run.names["omar"], facts.into());
        let told = one(&mut of.kernel, (graph, set), &By::Doors, &sent);
        let rule = "demo/approval/approved_only_through_its_kind";
        assert_eq!(why(&told), [rule]);
    });
}

fn sent(actor: &Id, facts: Vec<Given>) -> Sent {
    Sent {
        actor: actor.clone(),
        task: None,
        approver: None,
        source: "example".into(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Facts(facts),
    }
}

/// The four examples of `demo/approval` as they are written: what a rule
/// reads of the kind, the task, and on whose behalf is what each states.
#[test]
fn a_rule_reads_what_an_example_states_of_its_action() {
    with("states", |graph, set, e, at| {
        let kind = || Some("demo/approval/approve_order".to_owned());
        let agent = ("helper_agent", Some("t1"));
        let omar = ("omar", None);
        for (n, (kind, (actor, task), behalf, refused)) in [
            (kind(), omar, None, None),
            (None, omar, None, Some("approved_only_through_its_kind")),
            (kind(), agent, Some("dina"), None),
            (
                kind(),
                agent,
                Some("sam"),
                Some("agent_approves_for_a_manager"),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let mut of = Started::new(graph, set, e, &at.join(n.to_string())).expect("started");
            let named = |n: &str| of.run.names[n].clone();
            let (order, actor, on_behalf_of) = (named("o1"), named(actor), behalf.map(named));
            let sent = Sent {
                task: task.map(named),
                ..sent(&actor, vec![approving(&of, &order)])
            };
            let by = By::Example {
                kind: kind.clone(),
                on_behalf_of: on_behalf_of.clone(),
            };
            let told = one(&mut of.kernel, (graph, set), &by, &sent);
            match (refused, &told) {
                (Some(rule), Answer::Rejected(_)) => {
                    assert_eq!(why(&told), [format!("demo/approval/{rule}")]);
                }
                (None, Answer::Recorded(r)) => {
                    let of = door_6::changes(&of.kernel, r.position, 1).expect("it");
                    let a = &of[0].1;
                    let states = (&a.kind, &a.on_behalf_of, &a.task);
                    assert_eq!(states, (&kind, &on_behalf_of, &sent.task));
                }
                _ => panic!("{n}: {told:?}"),
            }
        }
    });
}

/// The order's status, submitted, replaced by approved.
fn approving(of: &Started<'_>, order: &Id) -> Given {
    let last = door_6::changes(&of.kernel, 1, 100).expect("the journal");
    let mut facts = last.into_iter().flat_map(|(_, a)| a.facts);
    let status = facts.find(|f| f.entity == *order && f.property == STATUS);
    Given {
        kind: FactKind::Replacement,
        target: status.map(|f| f.id),
        ..Given::statement(order, STATUS, choice("approved").expect("one"))
    }
}

fn one(
    kernel: &mut Kernel,
    (graph, set): (&ModelStore, &SetFingerprint),
    by: &By,
    sent: &Sent,
) -> Answer {
    let clock = the_clock::set(NINE);
    let (sets, sent) = (Of(set.clone()), std::slice::from_ref(sent));
    let mut told = submit(kernel, graph, &sets, &clock, by, sent, After::Stop);
    told.pop().expect("one answer")
}

/// What refused it, in the words of its sources.
fn why(told: &Answer) -> Vec<String> {
    let Answer::Rejected(r) = told else {
        panic!("not rejected: {told:?}")
    };
    let word = |by: &Source| match by {
        Source::Rule(rule) => rule.clone(),
        Source::Code(code) => code.word().to_owned(),
        Source::Constraint { address, .. } => address.clone(),
    };
    r.reasons.iter().map(|r| word(&r.by)).collect()
}

/// Each of these facts, under the kind named, is one that it could record;
/// or the one named is not, and nothing is recorded.
#[test]
fn facts_a_kind_could_not_record_do_not_fit_it() {
    let of = ("system/demo.registry", "toko_maju_recorded_twice");
    example_of("fits", of, |graph, set, e, at| {
        // Two persons more, who act.
        let mut e = e.clone();
        for who in ["eva", "sari"] {
            e.facts.push(ExampleFact {
                label: String::new(),
                entity: who.into(),
                value: Some(door_14::Value::Concept("demo/registry/Person".into())),
                ..e.facts[0].clone()
            });
        }
        let e = &e;
        let mut n = 0;
        let mut tried = |kind: &str, approver: Option<&str>, facts: &[(&str, &str, Value)]| {
            n += 1;
            let mut of = Started::new(graph, set, e, &at.join(n.to_string())).expect("started");
            // One that the example does not name is new.
            let new = identifier().expect("one");
            let named = |n: &str| of.run.names.get(n).unwrap_or(&new).clone();
            let given = |(e, p, v): &(&str, &str, Value)| {
                let property = match *p {
                    "type" => TYPE.to_owned(),
                    p => format!("demo/registry/{p}"),
                };
                let value = match v {
                    // A reference, by its name in the example.
                    Value::Text {
                        text,
                        lang: Some(_),
                    } => Value::Reference(named(text)),
                    v => v.clone(),
                };
                Given::statement(&named(e), &property, value)
            };
            let sent = Sent {
                approver: approver.map(named),
                reason: Some("a test".into()),
                ..sent(&named("eva"), facts.iter().map(given).collect())
            };
            let by = By::Example {
                kind: Some(format!("demo/registry/{kind}")),
                on_behalf_of: None,
            };
            let before = door_13::state(&of.kernel).last;
            let told = one(&mut of.kernel, (graph, set), &by, &sent);
            let recorded = matches!(told, Answer::Recorded(_));
            let after = before + u64::from(recorded);
            assert_eq!(door_13::state(&of.kernel).last, after);
            match &told {
                Answer::Recorded(_) => None,
                Answer::Rejected(r) => {
                    let parts: Vec<_> = r.reasons.iter().map(|r| r.part.clone()).collect();
                    let short = |p: &Option<String>| {
                        let p = p.as_deref().unwrap_or("");
                        p.rsplit_once('/').map_or(p, |p| p.1).to_owned()
                    };
                    let word = why(&told).join(", ");
                    let parts: Vec<String> = parts.iter().map(short).collect();
                    Some(format!("{word}: {}", parts.join(", ")))
                }
                other => Some(format!("{other:?}")),
            }
        };
        let is = |s: &str| Value::Choice(format!("demo/registry/{s}"));
        let to = |s: &str| Value::Text {
            text: s.into(),
            lang: Some("name".into()),
        };
        let name = || ("new", "name", package::text("Toko Maju"));
        let misfit = |p: &str| Some(format!("action_not_fitting_kind: {p}"));

        // A concept below the declared one, where the kind allows it.
        let company = ("new", "type", is("Organization"));
        let kind = "register_party";
        assert_eq!(tried(kind, None, &[company.clone(), name()]), None);
        let purchase = ("new", "type", is("Purchase"));
        let told = tried(kind, None, &[name(), purchase.clone()]);
        assert_eq!(told, misfit("type"));
        let both = [company.clone(), ("new", "type", is("Person"))];
        assert_eq!(tried(kind, None, &both), misfit("type"));
        // One that is there already is not registered; a part it has not.
        let there = [("a", "name", package::text("Toko Maju"))];
        assert_eq!(tried(kind, None, &there), misfit("name"));
        let supplier = ("new", "supplier", to("a"));
        let told = tried(kind, None, &[company, supplier.clone()]);
        assert_eq!(told, misfit("supplier"));

        // Fixed values, the actor among them; whether all are there is not
        // asked.
        let kind = "request_purchase";
        let draft = ("new", "status", is("draft"));
        let by = |who| ("new", "requested_by", to(who));
        let all = [purchase.clone(), supplier, draft.clone(), by("eva")];
        assert_eq!(tried(kind, None, &all), None);
        assert_eq!(tried(kind, None, &[purchase.clone(), draft]), None);
        let told = tried(kind, None, &[purchase.clone(), by("a")]);
        assert_eq!(told, misfit("requested_by"));
        let approved = ("new", "status", is("approved"));
        let told = tried(kind, None, &[purchase, approved]);
        assert_eq!(told, misfit("status"));

        // The one responsible: the approver where one is named.
        let kind = "approve_purchase";
        let by = |who| [("po1", "approved_by", to(who))];
        assert_eq!(tried(kind, None, &by("eva")), None);
        assert_eq!(tried(kind, Some("sari"), &by("sari")), None);
        let told = tried(kind, Some("sari"), &by("eva"));
        assert_eq!(told, misfit("approved_by"));
        // What is there is of another concept.
        let of_a = [("a", "approved_by", to("eva"))];
        assert_eq!(tried(kind, None, &of_a), misfit("approved_by"));

        let told = tried("no_such_kind", None, &[name()]);
        assert_eq!(told.as_deref(), Some("unknown_action_kind: no_such_kind"));
        // Not told as rejected: an example of it is not run yet.
        let told = tried("merge_entities", None, &[name()]).expect("refused");
        assert!(told.starts_with("Door("), "{told}");
    });
}

#[test]
fn an_example_states_a_kind_beside_written_facts_only() {
    with("beside", |graph, set, e, at| {
        let mut of = Started::new(graph, set, e, at).expect("started");
        let last = door_13::state(&of.kernel).last;
        let by = By::Example {
            kind: Some("demo/approval/approve_order".into()),
            on_behalf_of: None,
        };
        let approved = approving(&of, &of.run.names["o1"]);
        let facts = sent(&of.run.names["omar"], vec![approved]);
        let call = Sent {
            content: Content::Call(Call::default()),
            ..facts.clone()
        };
        let keyed = Sent {
            request_key: Some("one".into()),
            ..facts
        };
        for sent in [call, keyed] {
            let told = one(&mut of.kernel, (graph, set), &by, &sent);
            assert!(matches!(told, Answer::Door(_)), "{told:?}");
        }
        assert_eq!(door_13::state(&of.kernel).last, last);
    });
}

/// In a kernel of an organisation, whatever is written beside facts, none of
/// it becomes the kind they are recorded under, or on whose behalf.
#[test]
fn nothing_sent_beside_written_facts_becomes_their_kind() {
    let kind = "uniti-base/system/change_person";
    kernels("beside", |kernel, which, in_use| {
        let Some(InUse { graph, sets, born }) = in_use else {
            return;
        };
        let sari = born.founder.clone();
        let mut send = |sent: Sent| {
            let clock = the_clock::set(NINE + 60);
            let mut told = submit(
                kernel,
                graph,
                sets,
                &clock,
                &By::Doors,
                &[sent],
                After::Stop,
            );
            told.pop()
        };
        let it = |id: &Id| {
            vec![One {
                id: Some(id.clone()),
                ..One::default()
            }]
        };
        let organisation = ("organisation".to_owned(), it(&born.organisation));
        let allowed = Call {
            kind: "uniti-base/permissions/allow_direct_writing".into(),
            valid: None,
            entities: [organisation, ("person".to_owned(), it(&sari))].into(),
        };
        let allowed = Sent {
            content: Content::Call(allowed),
            ..sent(&sari, Vec::new())
        };
        let told = send(allowed);
        assert!(matches!(told, Some(Answer::Recorded(_))), "{told:?}");
        let language = "uniti-base/system/own_language";
        let language = Given::statement(&sari, language, package::text("id"));
        let word = || Some(kind.to_owned());
        // Every part there is: one added is looked at here first.
        let told = send(Sent {
            actor: sari.clone(),
            task: None,
            approver: None,
            source: kind.into(),
            request_key: word(),
            name: word(),
            reason: word(),
            confidence: word(),
            authority: word(),
            attachments: Vec::new(),
            content: Content::Facts(vec![language]),
        });
        let Some(Answer::Recorded(r)) = told else {
            panic!("{which}: {told:?}")
        };
        let a = &door_6::changes(kernel, r.position, 1).expect("it")[0].1;
        assert_eq!((&a.kind, &a.on_behalf_of), (&None, &None), "{which}");
    });
}
