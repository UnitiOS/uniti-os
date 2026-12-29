//! **Door 2: the schema of the doors, for one reader** (D-110, D-183,
//! D-186): what is cut of it, that nothing kept names what is cut, and that
//! it never disagrees with door 1.

#[allow(dead_code)]
#[path = "../../../c3-evaluator/door/tests/example/mod.rs"]
mod example;
#[allow(dead_code)]
#[path = "../../../c10-module-lifecycle/door/tests/nusantara/mod.rs"]
mod nusantara;
#[allow(dead_code)]
#[path = "../../../c10-module-lifecycle/door/tests/package/mod.rs"]
mod package;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;

use evaluator::{Value as Computed, door_4};
use kernel::{Action, AsOf, Fact, FactKind, Id, Kernel, Time, Value, door_1, door_9, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::door_22::{Schema, schema as whole_of};
use model_store::door_33::{ReadRule, readable};
use model_store::{ModelStore, door_44};
use reactions_and_clock::{Clock, door_1 as the_clock};
use read_gate::door_1::{Asked, Cell, OnBehalf, Page, Why, one, referring, why};
use read_gate::door_2::schema;
use read_gate::{Error, Releases, start};
use write_gate::Answer;
use write_gate::door_1::{After, By, Call, Content, One, Part, Sent, submit};

use nusantara::{NINE, Nusantara, PERSON};
use package::text;

/// Of everything a door may tell, one that is told and one that is not.
const SHOP: &str = r#"{"module":"test/shop","version":"v1","uses":{"uniti/party":"v1"},
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","title":"1",
      "choice_list":"1","formula":"1","computed":"1","read_rule":"1"},
    "content":{
      "Thing":{"form":"concept","label":{"en":"Thing"}},
      "Good":{"form":"concept","parent":"Thing","title":"called","label":{"en":"Good"}},
      "Vault":{"form":"concept","label":{"en":"Vault"}},
      "called":{"form":"property","personal":false,"searchable":true,"type":{"type":"text"},"label":{"en":"Called"}},
      "code":{"form":"property","personal":false,"named_only":true,"type":{"type":"text"},"label":{"en":"Code"}},
      "price":{"form":"property","personal":false,"named_only":true,"type":{"type":"number","direction":"position"}},
      "owner":{"form":"property","personal":true,"type":{"type":"reference","to":"Person"}},
      "owned":{"form":"computed","concept":"Good","personal":false,"result":{"type":"yes_no"},
        "formula":{"op":"call","name":"exists","args":[{"op":"get","name":"owner","from":{"op":"this"}}]}},
      "kept_in":{"form":"property","personal":false,"type":{"type":"reference","to":"Vault"}},
      "part_of":{"form":"property","personal":false,"type":{"type":"reference","to":"Good"}},
      "guards":{"form":"property","personal":false,"type":{"type":"reference","to":"Good"}},
      "size":{"form":"property","personal":false,"type":{"type":"choice","to":"Sizes"}},
      "Sizes":{"form":"choice_list","kind":"closed","choices":["small","large"],"label":{"en":"Sizes"}},
      "lock":{"form":"property","personal":false,"type":{"type":"choice","to":"Locks"}},
      "Locks":{"form":"choice_list","kind":"closed","choices":["iron","oak"],"label":{"en":"Locks"}},
      "Attic":{"form":"concept"},
      "Cellar":{"form":"concept"},
      "trusted":{"form":"property","personal":false,"type":{"type":"yes_no"}},
      "secret":{"form":"property","personal":false,"named_only":true,"type":{"type":"text"}},
      "margin":{"form":"property","personal":false,"type":{"type":"text"}},
      "rumour":{"form":"property","personal":false,"named_only":true,"type":{"type":"text"}},
      "doubt":{"form":"property","personal":false,"type":{"type":"text"}},
      "people_only":{"form":"property","personal":false,"type":{"type":"text"}},
      "none_see_secrets":{"form":"read_rule","applies_to":{"concept":"Good","properties":["secret"]},
        "condition":{"op":"value","value":{"yes_no":false}}},
      "none_see_attics":{"form":"read_rule","applies_to":{"concept":"Attic"},
        "condition":{"op":"value","value":{"yes_no":false}}},
      "all_see_cellars":{"form":"read_rule","applies_to":{"concept":"Cellar"},
        "condition":{"op":"value","value":{"yes_no":true}}},
      "cellars_closed":{"form":"read_rule","closes":true,"applies_to":{"concept":"Cellar"},
        "condition":{"op":"value","value":{"yes_no":true}}},
      "margins_closed":{"form":"read_rule","closes":true,"applies_to":{"concept":"Good","properties":["margin"]},
        "condition":{"op":"value","value":{"yes_no":true}}},
      "trusted_see_rumours":{"form":"read_rule","applies_to":{"concept":"Good","properties":["rumour"]},
        "condition":{"op":"get","name":"trusted","from":{"op":"reader"}}},
      "doubts_closed":{"form":"read_rule","closes":true,"applies_to":{"concept":"Good","properties":["doubt"]},
        "condition":{"op":"get","name":"trusted","from":{"op":"reader"}}},
      "closed_to_agents":{"form":"read_rule","closes":true,"applies_to":{"concept":"Good","properties":["people_only"]},
        "condition":{"op":"not","x":{"op":"in","a":{"op":"reader"},"b":{"op":"call","name":"all","args":[{"op":"name","name":"Person"}]}}}},
      "all_see_goods":{"form":"read_rule","applies_to":{"concept":"Good"},
        "condition":{"op":"value","value":{"yes_no":true}}},
      "all_see_prices":{"form":"read_rule","applies_to":{"concept":"Good","properties":["price","owner"]},
        "condition":{"op":"value","value":{"yes_no":true}}},
      "all_see_locks":{"form":"read_rule","applies_to":{"concept":"Vault","properties":["lock"]},
        "condition":{"op":"value","value":{"yes_no":true}}}},
    "applies_to":{"Good":{"called":{"required":true},"code":{},"price":{},"owner":{},"kept_in":{},"part_of":{},"size":{},
        "secret":{},"margin":{},"rumour":{},"doubt":{},"people_only":{}},
      "Vault":{"guards":{},"lock":{}},"Attic":{"lock":{}},"Cellar":{"lock":{}},"Person":{"trusted":{}}}}"#;
const PARTY: &str = r#"{"content":{"Person":{"form":"concept"}},"forms":{"concept":"1","module":"1"},"module":"uniti/party","uses":{},"version":"v1"}"#;
const SYSTEM: &str = r#"{"content":{"Agent":{"form":"concept"}},"forms":{"concept":"1","module":"1"},"module":"uniti-base/system","uses":{},"version":"v1"}"#;

struct Always(SetFingerprint);

impl SetResolver<Kernel> for Always {
    type Error = std::convert::Infallible;

    fn set(&self, _: &Kernel, _: At) -> Result<Option<SetFingerprint>, Self::Error> {
        Ok(Some(self.0.clone()))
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

fn id(n: usize) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).expect("an identifier")
}

/// An example kernel with a person and an agent in it, and nothing else.
fn two(at: &std::path::Path) -> Kernel {
    let mut kernel = door_9::birth(at, door_9::Kind::Example, "+07:00").expect("a kernel");
    let known = [("standard/type", true), ("test/shop/trusted", false)];
    let known = known.map(|(address, many)| door_9::Property {
        address: address.into(),
        many,
        searchable: false,
    });
    door_9::register(&mut kernel, &known).expect("registered");
    let facts = [(1, PERSON), (2, "uniti-base/system/Agent")];
    let facts = facts.map(|(n, concept)| Fact {
        id: id(0x100 + n),
        entity: id(n),
        property: "standard/type".into(),
        value: Some(Value::Choice(concept.into())),
        valid: Time::parse("2026-11-01").expect("a date"),
        kind: FactKind::Statement,
        target: None,
        version: "test/shop@v1".into(),
    });
    let action = Action {
        id: id(0x900),
        recorded: "2026-12-01T09:00:00+07:00".into(),
        actor: id(1),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: "test".into(),
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        task: None,
        request_key: None,
        sent: None,
        kind: None,
        proposed: None,
        attachments: Vec::new(),
        facts: facts.into(),
    };
    door_1::add(&mut kernel, 0, &[action]).expect("recorded");
    kernel
}

#[test]
fn what_no_rule_opens_is_cut_and_leaves_no_sign() {
    let at = std::env::temp_dir().join(format!("uniti-schema-cut-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = model_store::start::open(&at.join("models")).expect("a store");
    let roots = [("test/shop", "v1"), ("uniti-base/system", "v1")];
    let set = door_44::compile(&graph, &roots, &[SHOP, PARTY, SYSTEM]).expect("a set");
    assert_eq!(set.findings, []);
    let other = door_44::compile(&graph, &[("uniti/party", "v1")], &[PARTY]).expect("a set");
    let kernel = two(&at.join("example"));
    let (sets, clock) = (Always(set.set.clone()), the_clock::set(NINE + 3600));
    let (here, from) = ((&kernel, &graph), (&sets, &clock));
    let whole = whole_of(&graph, &set.set).expect("the whole");
    let (person, agent) = (id(1), id(2));
    let themselves = asked(&person, OnBehalf::Themselves);
    let through = asked(&agent, OnBehalf::Example(&person));

    let short = |a: &String| a.replace("test/shop/", "");
    let of_person = schema(here, from, &themselves, &whole).expect("cut");
    let of_agent = schema(here, from, &through, &whole).expect("cut");
    let properties = [
        "called",
        "kept_in",
        "owned",
        "owner",
        "part_of",
        "people_only",
        "price",
        "size",
    ];
    for (s, more) in [(&of_person, true), (&of_agent, false)] {
        assert_eq!(s.set, whole.set);
        let concepts: Vec<_> = s.concepts.keys().map(short).collect();
        assert_eq!(concepts, ["Good"]);
        let good = &s.concepts["test/shop/Good"];
        assert_eq!(good.above, ["test/shop/Good"], "not what is above it, cut");
        assert_eq!(good.title.as_deref(), Some("test/shop/called"));
        assert_eq!(good.referring, ["test/shop/part_of"]);
        // Nothing personal for an agent, nor what is made of it, nor what is
        // closed to the agent alone.
        let mut told = properties.to_vec();
        told.retain(|p| more || !["owned", "owner", "people_only"].contains(p));
        let read: Vec<_> = good.properties.keys().map(short).collect();
        assert_eq!(read, told);
        assert!(good.properties["test/shop/called"], "it is required still");
        assert_eq!(s.properties.keys().map(short).collect::<Vec<_>>(), told);
        let words: Vec<_> = s.words.keys().map(short).collect();
        let mut named: Vec<_> = told.iter().map(|p| (*p).to_owned()).collect();
        named.extend(["Good".into(), "Sizes".into()]);
        named.sort();
        assert_eq!(words, named);
        // What refers to entities that are cut says so, not to what.
        let to = |p: &str| {
            let of = s.properties[&format!("test/shop/{p}")].of.as_ref();
            of.expect("a type").to.as_deref()
        };
        assert_eq!(
            (to("kept_in"), to("part_of")),
            (None, Some("test/shop/Good"))
        );
        assert_eq!(s.properties["test/shop/size"].choices.len(), 2);
        // No sign of any other, anywhere in it: of what no rule opens; what
        // the only rule never opens, or cannot tell of this reader; what is
        // closed to everyone, or cannot be told not to be.
        let written = format!("{s:?}");
        for cut in [
            "Thing", "Vault", "code", "guards", "lock", "Locks", "iron", "Person", "secret",
            "Attic", "rumour", "margin", "Cellar", "doubt", "trusted",
        ] {
            assert!(!written.contains(&format!("/{cut}\"")), "{cut}: {written}");
        }
    }

    // Of what is installed now alone: another whole is no part of it.
    let of_other = whole_of(&graph, &other.set).expect("the whole");
    let not_now = Asked {
        r: Some(AsOf::Position(1)),
        ..themselves
    };
    for (asked, whole) in [(&themselves, &of_other), (&not_now, &whole)] {
        let told = schema(here, from, asked, whole);
        let Err(Error::Wrong(why)) = &told else {
            panic!("{told:?}")
        };
        assert!(!why.contains(whole.set.as_str()) && !why.contains(set.set.as_str()));
    }
    let _ = std::fs::remove_dir_all(&at);
}

/// Everything door 1 tells this reader of these entities is in their schema:
/// each with every property there is, named and not, and by what refers to
/// it. How much was told.
fn all_told_is_in_it<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    releases: &mut Releases,
    asked: &Asked<'_>,
    (whole, s): (&Schema, &Schema),
    entities: &[&Id],
) -> usize
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let all: Vec<&str> = whole.properties.keys().map(String::as_str).collect();
    let by: Vec<(&str, &[&str])> = all.iter().map(|p| (*p, &[][..])).collect();
    let mut told = 0;
    for of in entities {
        for named in [None, Some(&all[..])] {
            let read = one(at, from, releases, asked, of, named).expect("read");
            let Some(e) = read.of else { continue };
            let concepts: Vec<_> = e.concepts.iter().map(|c| &s.concepts[c]).collect();
            for (p, cell) in &e.properties {
                if *cell != Cell::Closed {
                    let mut of = concepts.iter();
                    assert!(of.any(|c| c.properties.contains_key(p)), "{p}");
                    assert!(s.properties.contains_key(p), "{p}");
                    told += 1;
                }
            }
        }
        let page = Page {
            after: None,
            most: 20,
        };
        let found = referring(at, from, releases, asked, (of, &by), page).expect("read");
        if found.iter().all(|f| f.of.is_empty()) {
            continue;
        }
        let read = one(at, from, releases, asked, of, None).expect("read");
        let concepts = read.of.expect("there").concepts;
        for (p, _) in all.iter().zip(&found).filter(|(_, f)| !f.of.is_empty()) {
            let mut of = concepts.iter().map(|c| &s.concepts[c].referring);
            assert!(of.any(|r| r.iter().any(|r| r == p)), "{p}");
            told += 1;
        }
    }
    told
}

/// The other way: nothing is in the schema that no entity could ever open to
/// this reader (F-91, 1). The rules are asked here themselves, without the
/// read gate, `rights` those judged, `agent` the one that reads for them. A
/// rule that says that it asks only of the reader is asked of every entity,
/// and must say the same of all. How many fields rested on such a rule.
fn all_in_it_may_be_told(
    (kernel, graph): (&Kernel, &ModelStore),
    (rights, agent): (&Id, Option<&Id>),
    now: i64,
    s: &Schema,
    entities: &[&Id],
) -> usize {
    let rules = readable(graph, &s.set).expect("the rules");
    let state = door_13::state(kernel);
    let zone = shared::written::offset_seconds(&state.zone).expect("a zone");
    let now_written = shared::written::write_instant(now, zone).expect("an instant");
    let t = Time::parse(&now_written).expect("an instant");
    let known = match state.kind {
        door_13::Kind::Example => AsOf::Instant(now),
        _ => AsOf::Position(state.last),
    };
    // Of every rule, whether it may hold, and whether it may not.
    let answers = |who: &Id| -> Vec<(bool, bool)> {
        let asker = (Some(who), Some(&t));
        let asking = door_4::begin(kernel, graph, &s.set, known, asker).expect("asked");
        let of = |r: &ReadRule| {
            if r.asks_of_each {
                return (true, true);
            }
            let mut all = entities
                .iter()
                .map(|e| match door_4::ask(&asking, &r.address, e, &t) {
                    Ok(door_4::Answer::Value(Computed::YesNo(x))) => Some(x),
                    _ => None,
                });
            let first = all.next().expect("an entity");
            assert!(all.all(|x| x == first), "{} asks of each", r.address);
            (first == Some(true), first == Some(false))
        };
        rules.rules.iter().map(of).collect()
    };
    let theirs = answers(rights);
    let of_agent = agent.map(answers);
    let mut rested = 0;
    for (concept, c) in &s.concepts {
        let of = || {
            (0..)
                .zip(&rules.rules)
                .filter(|(_, r)| r.concepts.contains(concept))
        };
        let not_closed = |n: usize| theirs[n].1 && of_agent.as_ref().is_none_or(|a| a[n].1);
        let there = of().any(|(n, r)| r.whole && !r.closes && theirs[n].0)
            && of().all(|(n, r)| !r.whole || !r.closes || not_closed(n));
        assert!(there, "{concept}");
        for p in c.properties.keys() {
            let names = |r: &ReadRule| r.properties.contains(p);
            let mut opens = of().filter(|(n, r)| !r.closes && names(r) && theirs[*n].0);
            let Some((_, by)) = opens.next() else {
                panic!("{concept}: no rule opens {p} to them")
            };
            rested += usize::from(!by.asks_of_each);
            let closed = of().find(|(n, r)| r.closes && !r.whole && names(r) && !not_closed(*n));
            assert_eq!(closed, None, "{concept}: {p}");
        }
    }
    rested
}

/// Nothing an agent is never told of is in its schema.
fn holds_nothing_personal(s: &Schema) {
    let mut of = s.properties.iter();
    assert!(of.all(|(_, p)| p.personal == Some(false)));
}

/// Of the samples: whoever reads in one, and an agent that reads for them.
#[test]
fn it_never_disagrees_with_what_is_told_in_the_samples() {
    let (mut told, mut asks, mut rested) = ([0, 0], 0, 0);
    let problems = example::each("schema", "system/read", |graph, set, _, e, at| {
        let Some(sees) = &e.sees else {
            return Vec::new();
        };
        let (kernel, run) = example::prepare(graph, set, e, at);
        let mut releases = start::releases(&kernel).expect("the record");
        let now = example::seconds(e, &sees.read_at);
        let (sets, clock) = (Always(set.clone()), the_clock::set(now));
        let (here, from) = ((&kernel, graph), (&sets, &clock));
        let whole = whole_of(graph, set).expect("the whole");
        let reader = &run.names[&sees.reader];
        let agent = Id::parse("00000000-0000-4000-8000-00000000a9e7").expect("an identifier");
        let entities: Vec<&Id> = run.names.values().collect();
        let readers = [
            asked(reader, OnBehalf::Themselves),
            asked(&agent, OnBehalf::Example(reader)),
        ];
        for (n, asked) in readers.iter().enumerate() {
            let s = schema(here, from, asked, &whole).expect("cut");
            let of = (&whole, &s);
            told[n] += all_told_is_in_it(here, from, &mut releases, asked, of, &entities);
            let who = (reader, (n == 1).then_some(&agent));
            rested += all_in_it_may_be_told(here, who, now, &s, &entities);
            if n == 0 {
                continue;
            }
            holds_nothing_personal(&s);
            // Nor one that door 1 closes to every agent, by what it is.
            for of in &entities {
                let read = one(here, from, &mut releases, asked, of, None).expect("read");
                let concepts = read.of.map(|e| e.concepts).unwrap_or_default();
                for p in concepts
                    .iter()
                    .flat_map(|c| s.concepts[c].properties.keys())
                {
                    let why = why(here, from, asked, of, Some(p)).expect("told");
                    assert_ne!(why, Some(Why::Floor), "{p}");
                    asks += 1;
                }
            }
        }
        Vec::new()
    });
    if problems.is_some() {
        eprintln!(
            "schema: {told:?} told, {asks} asked of what an agent is told of, \
             {rested} fields by what the reader is alone"
        );
        assert!(told[0] > told[1] && told[1] > 0 && asks > 0 && rested > 0);
    }
}

/// A client allowed by a person for this many hours: its agent, and the task.
fn allow(n: &mut Nusantara, who: &Id, hours: i64) -> (Id, Id) {
    let until = shared::written::write_instant(NINE + hours * 3600, 7 * 3600);
    let until = Value::Instant(until.expect("an instant"));
    let one = |new, given: Vec<(&str, Value)>| {
        let given = given.into_iter();
        vec![One {
            new,
            given: given.map(|(k, v)| (k.to_owned(), Part::Value(v))).collect(),
            ..One::default()
        }]
    };
    let client = vec![
        ("client_name", text("Claude")),
        ("identifier", text("https://claude.example")),
    ];
    let entities = BTreeMap::from([
        ("client".to_owned(), one(true, client)),
        (
            "agent".to_owned(),
            one(true, vec![("agent_name", text("Claude"))]),
        ),
        ("task".to_owned(), one(false, vec![("lives_until", until)])),
    ]);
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
            entities,
        }),
    };
    n.now += 60;
    let clock = the_clock::set(n.now);
    let (kernel, by) = (&mut n.kernel, &By::Identity);
    let told = submit(kernel, n.graph, &n.sets, &clock, by, &[sent], After::Stop).pop();
    let Some(Answer::Recorded(done)) = told else {
        panic!("{told:?}")
    };
    let new = |role: &str| {
        let of = done.new.iter().find(|(name, _)| name == role);
        of.expect("made").1.clone()
    };
    (new("agent"), new("task"))
}

/// Of the base modules: the founder, a member, one who is no member, and an
/// agent of the founder's.
#[test]
fn it_never_disagrees_with_what_is_told_in_the_base_modules() {
    let Some(mut n) = Nusantara::born("schema") else {
        return;
    };
    let sari = n.born.founder.clone();
    let budi = n.person("Budi", "budi@example");
    let joko = n.person("Joko", "joko@example");
    n.role("add_member", &budi);
    let (claude, task) = allow(&mut n, &sari, 8);
    let mut releases = start::releases(&n.kernel).expect("the record");
    let all = kernel::door_6::changes(&n.kernel, 1, 1000).expect("the journal");
    let all: BTreeSet<Id> = all
        .into_iter()
        .flat_map(|(_, a)| a.facts)
        .map(|f| f.entity)
        .collect();
    let entities: Vec<&Id> = all.iter().collect();
    let clock = the_clock::set(n.now);
    let (at, from) = ((&n.kernel, n.graph), (&n.sets, &clock));
    let set = n.sets.set(&n.kernel, At::Current).expect("a set");
    let whole = whole_of(n.graph, &set.expect("installed")).expect("the whole");

    let hers = asked(&claude, OnBehalf::Task(&task));
    let mut told = Vec::new();
    let mut all_of = Vec::new();
    for who in [&sari, &budi, &joko] {
        let asked = asked(who, OnBehalf::Themselves);
        let s = schema(at, from, &asked, &whole).expect("cut");
        all_in_it_may_be_told(at, (who, None), n.now, &s, &entities);
        let title = s.concepts[PERSON].title.as_deref();
        assert_eq!(title, Some(nusantara::NAME));
        let of = (&whole, &s);
        told.push(all_told_is_in_it(
            at,
            from,
            &mut releases,
            &asked,
            of,
            &entities,
        ));
        all_of.push(s);
    }
    // Who may write directly is told of to administrators alone, and one who
    // is no member is told of no more than may be their own.
    let writers = |s: &Schema| format!("{s:?}").contains("direct_writers");
    assert_eq!(
        all_of.iter().map(writers).collect::<Vec<_>>(),
        [true, false, false]
    );
    let short = |a: &String| a.rsplit('/').next().unwrap_or_default().to_owned();
    let of_joko: Vec<_> = all_of[2].concepts.keys().map(short).collect();
    let own = [
        "Approval",
        "Proposal",
        "Invitation",
        "Passkey",
        "Task",
        "Person",
    ];
    assert_eq!(of_joko, own);

    let s = schema(at, from, &hers, &whole).expect("cut");
    all_in_it_may_be_told(at, (&sari, Some(&claude)), n.now, &s, &entities);
    holds_nothing_personal(&s);
    // A person is there for it, but not by their name.
    assert_eq!(s.concepts[PERSON].title, None);
    let written = format!("{s:?}");
    assert!(!written.contains(nusantara::NAME) && !written.contains(nusantara::EMAIL));
    let of = (&whole, &s);
    told.push(all_told_is_in_it(
        at,
        from,
        &mut releases,
        &hers,
        of,
        &entities,
    ));
    let [founder, member, stranger, agent] = told[..] else {
        panic!("{told:?}")
    };
    assert!(founder > member && member > stranger, "{told:?}");
    assert!(founder > agent && agent > 0, "{told:?}");

    // With no task of its own that lives it is told nothing, as at door 1.
    let ended = the_clock::set(NINE + 8 * 3600);
    for (reader, on_behalf, clock) in [
        (&claude, OnBehalf::Themselves, &clock),
        (&claude, OnBehalf::Task(&budi), &clock),
        (&claude, OnBehalf::Task(&task), &ended),
    ] {
        let asked = asked(reader, on_behalf);
        let from = (&n.sets, clock);
        let cut = schema(at, from, &asked, &whole).expect_err("nothing");
        let read = one(at, from, &mut releases, &asked, &budi, None).expect_err("nothing");
        assert!(matches!(cut, Error::TaskLife));
        assert_eq!(cut.to_string(), read.to_string());
    }
    let _ = std::fs::remove_dir_all(&n.at);
}
