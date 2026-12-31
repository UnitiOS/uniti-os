//! Which kinds of action an agent is told of, and the schema of their call.

use model_store::door_1::SetFingerprint;
use model_store::door_22::{Concept, LinkedType};
use model_store::door_23::Which;

use super::*;
use crate::tools::{Does, FIND, MY_TASK, Names, PROPOSE, READ};

fn a(of: &str) -> Address {
    format!("a/b/{of}")
}

fn property(personal: bool) -> Property {
    Property {
        of: Some(LinkedType {
            kind: TypeKind::Text,
            to: None,
            quantity: None,
            direction: None,
            many: false,
        }),
        computed: false,
        searchable: false,
        personal: Some(personal),
        choices: Vec::new(),
    }
}

fn concept(name: &str, properties: &[&str]) -> (Address, Concept) {
    let of = Concept {
        above: vec![a(name)],
        title: None,
        properties: properties.iter().map(|p| (a(p), false)).collect(),
        referring: Vec::new(),
    };
    (a(name), of)
}

/// Boats, with a name and a berth, and people, whose name is personal.
fn whole() -> Schema {
    let set = format!("sha256:{}", "0".repeat(64));
    Schema {
        set: SetFingerprint::parse(&set).expect("a set"),
        concepts: [
            concept("Boat", &["name", "berth"]),
            concept("Person", &["person_name", "nick"]),
        ]
        .into(),
        properties: [
            (a("name"), property(false)),
            (a("berth"), property(false)),
            (a("nick"), property(true)),
            (a("person_name"), property(true)),
        ]
        .into(),
        words: BTreeMap::new(),
    }
}

/// As the read gate opens it to an agent of who may see it all.
fn to_agent() -> Schema {
    let mut of = whole();
    let person = of.concepts.get_mut(&a("Person")).expect("there");
    person.properties.clear();
    of.properties.retain(|_, p| p.personal != Some(true));
    of
}

fn kind(is: EntityIs, concept: Option<&str>, given: &[(&str, bool)]) -> Kind {
    let entity = Entity {
        concept: concept.map(a),
        is: Some(is),
        ..Entity::default()
    };
    let given = given.iter().map(|(p, required)| {
        let of = Given {
            entity: Some("it".into()),
            property: Some(a(p)),
            required: *required,
            ..Given::default()
        };
        ((*p).to_owned(), of)
    });
    Kind {
        entities: [("it".to_owned(), entity)].into(),
        given: given.collect(),
        reason_required: false,
    }
}

fn kinds() -> Kinds {
    let mend = Kind {
        given: [(
            "value".to_owned(),
            Given {
                entity: Some("it".into()),
                which: Some(Which::Any),
                required: true,
                repairs: true,
                ..Given::default()
            },
        )]
        .into(),
        reason_required: true,
        ..kind(EntityIs::Existing, None, &[])
    };
    let all = [
        ("mend", mend),
        (
            "buy",
            kind(
                EntityIs::New,
                Some("Boat"),
                &[("name", true), ("berth", false)],
            ),
        ),
        ("sell", kind(EntityIs::Existing, Some("Boat"), &[])),
        (
            "meet",
            kind(EntityIs::New, Some("Person"), &[("person_name", true)]),
        ),
        (
            "rename",
            kind(
                EntityIs::Existing,
                Some("Person"),
                &[("person_name", false), ("nick", false)],
            ),
        ),
        ("approve", kind(EntityIs::Existing, Some("Boat"), &[])),
    ];
    Kinds {
        kinds: all.map(|(n, k)| (a(n), k)).into(),
        ..Kinds::default()
    }
}

fn of(open: &Schema, person: Option<&Schema>) -> Acts {
    Acts::of(kinds(), (open, person), &["a/b/approve"])
}

fn short(of: &BTreeSet<Address>) -> Vec<&str> {
    of.iter().map(|a| a.trim_start_matches("a/b/")).collect()
}

#[test]
fn an_agent_is_told_of_what_its_person_may_do_and_it_may_propose() {
    let (whole, agent) = (whole(), to_agent());
    let acts = of(&agent, Some(&whole));
    // A new person's name is proposed; one there is not renamed (F-71): that
    // is always refused. Nor is approving told of. Both are the write gate's
    // to refuse, when they are called.
    assert_eq!(short(&acts.listed), ["buy", "meet", "mend", "sell"]);
    assert_eq!(acts.kinds.len(), 6);

    // What the person may not see, no kind tells of: not the concept, and
    // not one property of it.
    let mut less = whole.clone();
    less.concepts.remove(&a("Person"));
    let mut open = agent.clone();
    open.concepts.remove(&a("Person"));
    let all = of(&open, Some(&less));
    assert_eq!(
        short(&all.kinds.keys().cloned().collect()),
        ["approve", "buy", "mend", "sell"]
    );
    let mut less = whole.clone();
    let mut open = agent.clone();
    for s in [&mut less, &mut open] {
        let boat = s.concepts.get_mut(&a("Boat")).expect("there");
        boat.properties.remove(&a("berth"));
    }
    assert!(!of(&open, Some(&less)).kinds.contains_key(&a("buy")));

    // Personal, and closed to the person too.
    let mut less = whole.clone();
    let person = less.concepts.get_mut(&a("Person")).expect("there");
    person.properties.remove(&a("person_name"));
    let all = of(&agent, Some(&less));
    assert!(!all.kinds.contains_key(&a("meet")) && !all.kinds.contains_key(&a("rename")));
    // Closed to an agent and not personal is closed.
    let mut open = agent.clone();
    let boat = open.concepts.get_mut(&a("Boat")).expect("there");
    boat.properties.remove(&a("berth"));
    assert!(!of(&open, Some(&whole)).kinds.contains_key(&a("buy")));

    // To the person themselves nothing is taken away.
    let own = of(&whole, None);
    assert_eq!(
        short(&own.listed),
        ["buy", "meet", "mend", "rename", "sell"]
    );
}

/// The schema of one part of the call.
fn part<'j>(of: &'j Json, path: &str) -> &'j Json {
    path.split(' ').fold(of, |j, k| {
        j.get(k).unwrap_or_else(|| panic!("{path}: {k} of {j:?}"))
    })
}

fn words(of: &Json) -> Vec<&str> {
    let Json::List(of) = of else { panic!("{of:?}") };
    of.iter().filter_map(Json::as_text).collect()
}

#[test]
fn a_kind_is_told_as_its_call_is_written() {
    let (whole, agent) = (whole(), to_agent());
    let acts = of(&agent, Some(&whole));
    let names = Names::of(&agent, &acts);
    let tools = Tools {
        names: &names,
        open: &agent,
        acts: &acts,
        task: true,
        language: "en",
    };
    let (address, does) = tools.called("a_b_buy").expect("its name");
    assert_eq!((address, does), ("a/b/buy", Does::Acts));
    let buy = tools.acting("a_b_buy", address);
    assert!(buy.acts && buy.description.contains("until your person approves it"));
    assert_eq!(
        words(part(&buy.input, "required")),
        ["request_key", "entities"]
    );
    let it = "properties entities properties it";
    assert_eq!(part(&buy.input, &format!("{it} maxItems")), &number(1));
    let given = format!("{it} items properties given");
    assert_eq!(
        words(part(&buy.input, &format!("{given} required"))),
        ["name"]
    );
    part(
        &buy.input,
        &format!("{given} properties berth properties text"),
    );

    // It corrects: which one, what of it, and why.
    let mend = tools.acting("a_b_mend", "a/b/mend");
    let needed = ["request_key", "entities", "reason"];
    assert_eq!(words(part(&mend.input, "required")), needed);
    assert_eq!(
        words(part(&mend.input, &format!("{it} items required"))),
        ["id", "given"]
    );
    part(
        &mend.input,
        &format!("{it} items properties given properties value properties property"),
    );

    let listed: Vec<String> = tools.listed().into_iter().map(|t| t.name).collect();
    assert!(listed.contains(&"a_b_meet".to_owned()) && !listed.contains(&"a_b_rename".to_owned()));
    assert!(tools.called("a_b_rename").is_some(), "judged by the gate");
    // With no kind of action, there is nothing to propose by the joint way;
    // and with some, above forty, there is.
    let joint = |acts: &Acts| {
        let mut many = agent.clone();
        for n in 0..30 {
            many.concepts.extend([concept(&format!("C{n:02}"), &[])]);
        }
        let names = Names::of(&many, acts);
        let tools = Tools {
            names: &names,
            open: &many,
            acts,
            task: true,
            language: "en",
        };
        tools
            .listed()
            .into_iter()
            .map(|t| t.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(joint(&acts), [FIND, READ, PROPOSE, MY_TASK]);
    assert_eq!(joint(&Acts::default()), [FIND, READ, MY_TASK]);
}
