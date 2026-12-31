//! **What no example says of who sees what**, on a kernel of our own: an
//! entity of two concepts, a rule that cannot tell because its computing
//! fails, what is told of a property no rule opens, and what is personal
//! only then or only now.

use evaluator::Value as Computed;
use kernel::{Action, AsOf, Fact, FactKind, Id, Kernel, Time, Value, door_1, door_9};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{ModelStore, door_44};
use reactions_and_clock::door_1 as the_clock;
use read_gate::door_1::{
    Asked, Cell, Entity, List, OnBehalf, Page, Scope, Shown, list, one, referring, search,
};
use read_gate::door_1::{Why, why};
use read_gate::door_4::told;
use read_gate::{Error, Releases, start};

const FIRST: &str = include_str!("own/test.ward@v1.json");
const SECOND: &str = include_str!("own/test.ward@v2.json");
const UNITS: &str =
    r#"{"content":{},"forms":{"module":"1"},"module":"uniti/unit","uses":{},"version":"v1"}"#;

/// 1 December 2026, 09:00 in Jakarta, and an hour later.
const THEN: i64 = 1_796_090_400;
const NOW: i64 = THEN + 3600;

/// A doctor; a colleague who is a patient too; one from outside.
const DOCTOR: usize = 1;
const BOTH: usize = 2;
const OUTSIDE: usize = 3;
const VAULT: usize = 4;
const NOTICE: usize = 5;
const CANNOT_TELL: usize = 6;
const LATER: usize = 7;
/// An employee too, for a nurse is one.
const NURSE: usize = 12;
/// Employees with the alias "Sa", and one of them called "Adewina".
const OTHERS: [usize; 4] = [8, 9, 10, 11];

fn id(n: usize) -> Id {
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).expect("an identifier")
}

fn address(name: &str) -> String {
    format!("test/ward/{name}")
}

/// The first version until `NOW`, the second since.
struct Sets(SetFingerprint, SetFingerprint);

impl SetResolver<Kernel> for Sets {
    type Error = std::convert::Infallible;

    fn set(&self, _: &Kernel, at: At) -> Result<Option<SetFingerprint>, Self::Error> {
        Ok(Some(match at {
            At::Current => self.1.clone(),
            At::Known(t) if t >= NOW => self.1.clone(),
            _ => self.0.clone(),
        }))
    }
}

struct Ward {
    at: std::path::PathBuf,
    kernel: Kernel,
    graph: ModelStore,
    first: Sets,
    both: Sets,
    releases: Releases,
}

impl Ward {
    fn new(name: &str) -> Ward {
        let at = std::env::temp_dir().join(format!("uniti-ward-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        let graph = model_store::start::open(&at.join("models")).expect("a store");
        let set = |version, text| {
            let set = door_44::compile(&graph, &[("test/ward", version)], &[text, UNITS]);
            let set = set.expect("a set");
            assert_eq!(set.findings, []);
            set.set
        };
        let (v1, v2) = (set("v1", FIRST), set("v2", SECOND));
        let kernel = kernel(&at.join("kernel"), door_9::Kind::Main);
        let releases = start::releases(&kernel).expect("the record");
        Ward {
            at,
            kernel,
            graph,
            first: Sets(v1.clone(), v1.clone()),
            both: Sets(v1, v2),
            releases,
        }
    }

    fn one(
        &mut self,
        later: bool,
        reader: usize,
        of: usize,
        r: Option<AsOf>,
        named: Option<&[&str]>,
    ) -> Option<Entity> {
        let (reader, clock) = (id(reader), the_clock::set(NOW));
        let asked = Asked {
            reader: &reader,
            on_behalf: OnBehalf::Themselves,
            now: None,
            t: None,
            r,
        };
        let sets = if later { &self.both } else { &self.first };
        let at = (&self.kernel, &self.graph);
        let found = one(
            at,
            (sets, &clock),
            &mut self.releases,
            &asked,
            &id(of),
            named,
        );
        let found = found.expect("read");
        assert_eq!(found.scope, Scope::AsFarAsYouMaySee);
        found.of
    }

    /// Who of a concept is there for a reader.
    fn list(&mut self, reader: usize, concept: &str) -> Vec<Id> {
        let (reader, clock) = (id(reader), the_clock::set(NOW));
        let asked = Asked {
            reader: &reader,
            on_behalf: OnBehalf::Themselves,
            now: None,
            t: None,
            r: None,
        };
        let concept = address(concept);
        let page = Page {
            after: None,
            most: 10,
        };
        let found = list(
            (&self.kernel, &self.graph),
            (&self.first, &clock),
            &mut self.releases,
            &asked,
            (&concept, None),
            page,
        );
        found.expect("read").of.into_iter().map(|e| e.id).collect()
    }

    /// Who a reader finds of a concept by these words, and whether there are
    /// more.
    fn found(&mut self, reader: usize, concept: &str, words: &str, most: usize) -> (Vec<Id>, bool) {
        let (reader, clock) = (id(reader), the_clock::set(NOW));
        let asked = Asked {
            reader: &reader,
            on_behalf: OnBehalf::Themselves,
            now: None,
            t: None,
            r: None,
        };
        let found = search(
            (&self.kernel, &self.graph),
            (&self.first, &clock),
            &mut self.releases,
            &asked,
            (&address(concept), &[]),
            (words, most),
        );
        let List { of, more, .. } = found.expect("read");
        (of.into_iter().map(|e| e.id).collect(), more)
    }

    /// The notices about somebody.
    fn notices(&mut self, reader: usize, about: usize, after: Option<usize>) -> (Vec<Id>, bool) {
        self.referring(reader, about, "whose", after)
    }

    /// What refers to somebody by a property, one at a time.
    fn referring(
        &mut self,
        reader: usize,
        about: usize,
        by: &str,
        after: Option<usize>,
    ) -> (Vec<Id>, bool) {
        let (reader, clock) = (id(reader), the_clock::set(NOW));
        let asked = Asked {
            reader: &reader,
            on_behalf: OnBehalf::Themselves,
            now: None,
            t: None,
            r: None,
        };
        let after = after.map(id);
        let page = Page {
            after: after.as_ref(),
            most: 1,
        };
        let found = referring(
            (&self.kernel, &self.graph),
            (&self.first, &clock),
            &mut self.releases,
            &asked,
            (&id(about), &[(&address(by), &[])]),
            page,
        );
        let List { of, more, .. } = found.expect("read").pop().expect("one property");
        (of.into_iter().map(|e| e.id).collect(), more)
    }

    fn record(&self) -> String {
        std::fs::read_to_string(self.at.join("kernel/releases.jsonl")).expect("the record")
    }
}

impl Drop for Ward {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn kernel(at: &std::path::Path, kind: door_9::Kind) -> Kernel {
    let mut kernel = door_9::birth(at, kind, "+07:00").expect("a kernel");
    let number = |n: &str| Value::Number {
        number: n.into(),
        unit: None,
    };
    let is = |c: &str| Value::Choice(address(c));
    let text = |t: &str| Value::Text {
        text: t.into(),
        lang: None,
    };
    let rows = [
        (DOCTOR, "type", is("Employee")),
        (DOCTOR, "doctor", Value::YesNo(true)),
        (DOCTOR, "called", text("Sandewa")),
        (DOCTOR, "alias", text("Dew")),
        (BOTH, "type", is("Employee")),
        (BOTH, "type", is("Patient")),
        (BOTH, "called", text("Rina Dewi")),
        (BOTH, "alias", text("Sari")),
        (BOTH, "desk", number("12")),
        (BOTH, "phone", number("500")),
        (BOTH, "mute", number("77")),
        (BOTH, "badge", number("7")),
        (BOTH, "ward", number("3")),
        (BOTH, "illness", number("41")),
        (BOTH, "blood", number("9")),
        (BOTH, "locker", number("8")),
        (OUTSIDE, "type", is("Notice")),
        (OUTSIDE, "about", number("3")),
        (VAULT, "type", is("Vault")),
        (NOTICE, "type", is("Notice")),
        (NOTICE, "about", number("2")),
        (NOTICE, "whose", Value::Reference(id(BOTH))),
        (NOTICE, "told_by", Value::Reference(id(BOTH))),
        (NOTICE, "witness", Value::Reference(id(BOTH))),
        (CANNOT_TELL, "type", is("Notice")),
        (CANNOT_TELL, "about", number("1")),
        (CANNOT_TELL, "whose", Value::Reference(id(BOTH))),
        (LATER, "type", is("Notice")),
        (LATER, "about", number("4")),
        (LATER, "whose", Value::Reference(id(BOTH))),
        (NURSE, "type", is("Nurse")),
    ];
    let mut rows = rows.to_vec();
    for other in OTHERS {
        rows.push((other, "type", is("Employee")));
        rows.push((other, "alias", text("Sa")));
    }
    rows.push((OTHERS[0], "called", text("Adewina")));
    let named = |p: &str| match p {
        "type" => "standard/type".to_owned(),
        p => address(p),
    };
    let known = [
        "type", "doctor", "desk", "phone", "badge", "ward", "illness", "notes", "about", "blood",
        "locker", "whose", "called", "alias", "told_by", "witness", "mute",
    ];
    let known = known.map(|p| door_9::Property {
        address: named(p),
        many: matches!(p, "type" | "notes"),
        searchable: matches!(p, "called" | "alias"),
    });
    door_9::register(&mut kernel, &known).expect("registered");
    let facts = rows.into_iter().enumerate().map(|(n, (e, p, v))| Fact {
        id: id(0x1000 + n),
        entity: id(e),
        property: named(p),
        value: Some(v),
        valid: Time::parse("2026-11-01").expect("a date"),
        kind: FactKind::Statement,
        target: None,
        version: "test/ward@v1".into(),
    });
    let action = Action {
        id: id(0x9000),
        recorded: "2026-12-01T09:00:00+07:00".into(),
        actor: id(DOCTOR),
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
        facts: facts.collect(),
    };
    door_1::add(&mut kernel, 0, &[action]).expect("recorded");
    kernel
}

fn shown(e: &Entity, name: &str) -> Option<String> {
    match e.properties.get(&address(name)) {
        Some(Cell::Shown(Shown::Value(Computed::Number(n)))) => Some(n.to_string()),
        Some(Cell::Closed) => None,
        other => panic!("{name}: {other:?}"),
    }
}

/// F-45: whom an employee may see as a colleague is not seen as a patient.
#[test]
fn a_rule_for_one_concept_opens_nothing_of_another() {
    let mut w = Ward::new("two");
    let seen = w.one(false, BOTH, BOTH, None, None).expect("there");
    assert_eq!(seen.concepts, [address("Employee")]);
    assert_eq!(shown(&seen, "desk").as_deref(), Some("12"));
    // Nothing says that they are a patient, nor that there is a badge, which
    // no rule opens.
    for hidden in ["ward", "illness", "notes", "badge", "blood", "locker"] {
        assert!(!seen.properties.contains_key(&address(hidden)), "{hidden}");
    }
    // A rule that names a property opens it to no one to whom none opens its
    // concept (rule 4).
    let named = ["ward", "badge", "blood", "locker", "no_such"].map(address);
    let names: Vec<&str> = named.iter().map(String::as_str).collect();
    let seen = w.one(false, BOTH, BOTH, None, Some(&names)).expect("there");
    assert!(seen.properties.values().all(|c| *c == Cell::Closed));
    assert_eq!(seen.properties.len(), 5);

    // A doctor is a colleague too, and sees both.
    let seen = w.one(false, DOCTOR, BOTH, None, None).expect("there");
    assert_eq!(seen.concepts.len(), 2);
    assert_eq!(shown(&seen, "ward").as_deref(), Some("3"));
    assert_eq!(shown(&seen, "illness").as_deref(), Some("41"));
    assert_eq!(shown(&seen, "blood").as_deref(), Some("9"));
    assert_eq!(shown(&seen, "locker").as_deref(), Some("8"));
    assert_eq!(shown(&seen, "phone"), None);
    assert_eq!(w.list(DOCTOR, "Patient"), [id(BOTH)]);
    assert_eq!(w.list(BOTH, "Patient"), []);
    // An empty collection is no value that was shown.
    let record = w.record();
    assert!(record.contains("illness") && !record.contains("notes"));
    assert!(!record.contains("test/ward/ward"), "{record}");
}

/// Who is of a concept below it is in the list of the one above, though the
/// kernel is asked for the entities of concepts by name (F-97).
#[test]
fn a_list_holds_those_of_a_concept_below() {
    let mut w = Ward::new("below");
    let employees: Vec<Id> = [DOCTOR, BOTH]
        .iter()
        .chain(&OTHERS)
        .map(|n| id(*n))
        .collect();
    let all = [&employees[..], &[id(NURSE)]].concat();
    assert_eq!(w.list(DOCTOR, "Employee"), all);
    assert_eq!(w.list(DOCTOR, "Nurse"), [id(NURSE)]);
}

/// D-119, D-183: what is closed to them is not found, nor said to be more,
/// nor moves what is found.
#[test]
fn a_search_says_nothing_of_what_is_closed() {
    let mut w = Ward::new("search");
    // The alias of another holds the word; one's own is found by it.
    assert_eq!(w.found(DOCTOR, "Employee", "sari", 1), (vec![], false));
    assert!(!w.record().contains("alias"), "{}", w.record());
    assert_eq!(w.found(BOTH, "Employee", "SARI", 1).0, [id(BOTH)]);
    assert!(w.record().contains("alias"), "personal, and told");
    // The doctor's alias is the word itself: it puts them first for them
    // alone, for the other the start of a word stands before a part of one.
    let found = w.found(DOCTOR, "Employee", "dew", 5);
    assert_eq!(found, (vec![id(DOCTOR), id(BOTH), id(OTHERS[0])], false));
    let found = w.found(BOTH, "Employee", "dew", 5);
    assert_eq!(found, (vec![id(BOTH), id(OTHERS[0]), id(DOCTOR)], false));
    // Better matches closed to them, more than are asked for at once, hide
    // none that is open: their own alias is the one more there is.
    assert_eq!(w.found(BOTH, "Employee", "sa", 1), (vec![id(DOCTOR)], true));
    assert_eq!(w.found(OTHERS[3], "Employee", "sar", 1), (vec![], false));
    assert_eq!(w.found(BOTH, "Employee", "dew", 1), (vec![id(BOTH)], true));
    // One who may see no employee finds none, nor does a search of another
    // concept say that somebody is of it, but to a doctor.
    assert_eq!(w.found(OUTSIDE, "Employee", "dew", 5), (vec![], false));
    assert_eq!(w.found(BOTH, "Patient", "dew", 5), (vec![], false));
    assert_eq!(w.found(DOCTOR, "Patient", "dew", 5).0, [id(BOTH)]);
}

/// What refers to somebody is told as far as the reader may see: a notice
/// closed to them is neither given nor counted, and of one who is not there
/// for them nothing is said to refer.
#[test]
fn what_refers_to_an_entity_is_told_as_far_as_the_reader_may_see() {
    let mut w = Ward::new("refers");
    assert_eq!(w.notices(DOCTOR, BOTH, None), (vec![id(NOTICE)], true));
    let next = w.notices(DOCTOR, BOTH, Some(NOTICE));
    assert_eq!(next, (vec![id(LATER)], false));
    assert_eq!(w.notices(DOCTOR, DOCTOR, None), (vec![], false));
    assert_eq!(w.notices(OUTSIDE, BOTH, None), (vec![], false));
    // Nor by a property that no rule opens, of a notice they see.
    let told = w.referring(DOCTOR, BOTH, "told_by", None);
    assert_eq!(told, (vec![], false));
    // That it names them is personal, and written down (D-179).
    let before = w.record().lines().count();
    let told = w.referring(DOCTOR, BOTH, "witness", None);
    assert_eq!(told, (vec![id(NOTICE)], false));
    let record = w.record();
    let new: Vec<&str> = record.lines().skip(before).collect();
    let [line] = new[..] else { panic!("{new:?}") };
    assert!(line.contains(id(NOTICE).as_str()) && line.contains(&address("witness")));
}

/// Rule 6: one that cannot tell does not open, and closes — and an error
/// told instead would say that something is there.
#[test]
fn a_condition_whose_computing_fails_tells_nothing() {
    let mut w = Ward::new("fails");
    assert_eq!(w.one(false, DOCTOR, VAULT, None, None), None);
    assert_eq!(w.list(DOCTOR, "Vault"), []);
    assert_eq!(w.one(false, OUTSIDE, CANNOT_TELL, None, None), None);
    // A value that fails says so in its own place, and stops no other.
    let seen = w.one(false, OUTSIDE, NOTICE, None, None).expect("there");
    assert_eq!(
        seen.properties.get(&address("too_large")),
        Some(&Cell::Failed)
    );
    assert_eq!(shown(&seen, "about").as_deref(), Some("2"));
    // One that fails does not stop the others.
    let notices = [id(OUTSIDE), id(NOTICE), id(LATER)];
    assert_eq!(w.list(OUTSIDE, "Notice"), notices);
}

/// F-42, 2: personal as the card says it now, or said it then.
#[test]
fn what_was_personal_then_or_is_now_is_written_down() {
    let mut w = Ward::new("then");
    let then = Some(AsOf::Instant(THEN));
    let ward = address("ward");
    let seen = w.one(true, DOCTOR, BOTH, then, Some(&[&ward]));
    assert_eq!(shown(&seen.expect("there"), "ward").as_deref(), Some("3"));
    assert!(w.record().contains(&ward), "personal now");
    let phone = address("phone");
    let seen = w.one(true, BOTH, BOTH, then, Some(&[&phone]));
    assert_eq!(
        shown(&seen.expect("there"), "phone").as_deref(),
        Some("500")
    );
    assert!(w.record().contains(&phone), "personal then");
}

/// F-66: closed to an agent with no workflow by the wider of the two, asked
/// by name; left out, and found by no search, otherwise.
#[test]
fn what_was_personal_then_or_is_now_is_closed_to_an_agent() {
    let mut w = Ward::new("agent");
    // An example: its agent reads for whom it names.
    let example = kernel(&w.at.join("example"), door_9::Kind::Example);
    let (doctor, both, agent) = (id(DOCTOR), id(BOTH), id(0xa9e7));
    let clock = the_clock::set(NOW);
    let [ward, phone, desk, alias] = ["ward", "phone", "desk", "alias"].map(address);
    let mut seen = |on_behalf, person: &Id, named: Option<&[&str]>| {
        let asked = Asked {
            reader: if on_behalf { &agent } else { person },
            on_behalf: match on_behalf {
                true => OnBehalf::Example(person),
                false => OnBehalf::Themselves,
            },
            now: None,
            t: None,
            r: Some(AsOf::Instant(THEN)),
        };
        let at = (&example, &w.graph);
        let from = (&w.both, &clock);
        let found = one(at, from, &mut w.releases, &asked, &both, named);
        found.expect("read").of.expect("there")
    };
    // The ward is personal now, the phone was then, the desk never.
    for (person, property, open) in [
        (&doctor, &ward, false),
        (&both, &phone, false),
        (&both, &desk, true),
    ] {
        let of = seen(false, person, Some(&[property]));
        assert_ne!(of.properties[property], Cell::Closed, "to the person");
        let of = seen(true, person, Some(&[property]));
        assert_eq!(of.properties[property] != Cell::Closed, open, "{property}");
        let of = seen(true, person, None);
        assert_eq!(of.properties.contains_key(property), open, "{property}");
    }
    // What passed the ward on before it was personal is closed with it, and
    // one whose card says nothing.
    let place = address("place");
    let of = seen(false, &doctor, Some(&[&place]));
    assert_eq!(shown(&of, "place").as_deref(), Some("3"));
    let of = seen(true, &doctor, Some(&[&place, &desk]));
    assert_eq!(shown(&of, "place"), None);
    assert_eq!(shown(&of, "desk").as_deref(), Some("12"));
    let of = seen(true, &doctor, None);
    assert_eq!(of.properties[&place], Cell::Closed, "nor left out unsaid");
    // Whatever is asked says the same of it.
    let then = Asked {
        reader: &agent,
        on_behalf: OnBehalf::Example(&doctor),
        now: None,
        t: None,
        r: Some(AsOf::Instant(THEN)),
    };
    let (at, from) = ((&example, &w.graph), (&w.both, &clock));
    let reason = why(at, from, &then, &both, Some(&place)).expect("told");
    assert_eq!(reason, Some(Why::Floor));
    let of = [(&both, Some(&*place)), (&both, Some(&*desk))];
    assert_eq!(told(at, from, &then, &of).expect("told"), [false, true]);
    let silent = address("silent");
    let mut read = |reader: &Id, on_behalf| {
        let asked = Asked {
            reader,
            on_behalf,
            now: None,
            t: None,
            r: None,
        };
        let (at, from) = ((&example, &w.graph), (&w.first, &clock));
        let named = Some(&[silent.as_str()][..]);
        let found = one(at, from, &mut w.releases, &asked, &id(NOTICE), named);
        shown(&found.expect("read").of.expect("there"), "silent")
    };
    let hers = read(&doctor, OnBehalf::Themselves);
    assert_eq!(hers.as_deref(), Some("500"));
    assert_eq!(read(&agent, OnBehalf::Example(&doctor)), None);
    // A draft may leave unsaid that a recorded one is personal: taken as
    // such, and what passes it on, though called not personal, closed too.
    let (mute, copy) = (address("mute"), address("mute_copy"));
    let mut read = |reader: &Id, on_behalf, named: Option<&[&str]>| {
        let asked = Asked {
            reader,
            on_behalf,
            now: None,
            t: None,
            r: None,
        };
        let (at, from) = ((&example, &w.graph), (&w.first, &clock));
        let found = one(at, from, &mut w.releases, &asked, &both, named);
        found.expect("read").of.expect("there").properties
    };
    let hers = read(&doctor, OnBehalf::Themselves, Some(&[&copy]));
    assert!(matches!(hers[&copy], Cell::Shown(_)));
    for named in [Some(&[&*mute, &*copy][..]), None] {
        let told = read(&agent, OnBehalf::Example(&doctor), named);
        assert_eq!(told[&copy], Cell::Closed);
        assert_eq!(told.get(&mute), named.map(|_| &Cell::Closed));
    }
    let mut found = |on_behalf| {
        let asked = Asked {
            reader: &agent,
            on_behalf,
            now: None,
            t: None,
            r: None,
        };
        let (at, from) = ((&example, &w.graph), (&w.both, &clock));
        let of = (&*address("Employee"), &[&*alias][..]);
        let found = search(at, from, &mut w.releases, &asked, of, ("Sa", 10));
        let found = found.expect("read");
        assert!(found.closed, "not told as if no one had such an alias");
        let of = found.of.into_iter();
        of.map(|e| e.id).collect::<Vec<_>>()
    };
    // Sandewa, by a name that is not personal; no one by an alias.
    assert_eq!(found(OnBehalf::Example(&doctor)), [id(DOCTOR)]);
    // Whose witness somebody is is personal: closed, and said to be, also of
    // one of whom nothing says so, or who is not there.
    let asked = Asked {
        reader: &agent,
        on_behalf: OnBehalf::Example(&doctor),
        now: None,
        t: None,
        r: None,
    };
    let (witness, whose) = (address("witness"), address("whose"));
    let page = Page {
        after: None,
        most: 9,
    };
    for (about, notices) in [(BOTH, 2), (DOCTOR, 0), (0xffff, 0)] {
        let of = (&id(about), &[(&*witness, &[][..]), (&*whose, &[][..])][..]);
        let (at, from) = ((&example, &w.graph), (&w.both, &clock));
        let told = referring(at, from, &mut w.releases, &asked, of, page).expect("read");
        assert_eq!((told[0].closed, told[0].of.len()), (true, 0));
        assert_eq!((told[1].closed, told[1].of.len()), (false, notices));
    }
}

/// F-42, 8: a notice that shows somebody's number names them too.
#[test]
fn whose_a_value_is_that_another_carries_is_written_down() {
    let mut w = Ward::new("carries");
    let desk = address("desk_to_find");
    // Read, computed and personal itself, and told only by its failing.
    for (carries, of, value) in [
        ("to_call", "phone", Some("500")),
        ("risk_to_know", "risk", Some("120")),
        ("guess", "phone", None),
        // Worked out, and then refused by its own card.
        ("third_to_know", "third", None),
    ] {
        let named = address(carries);
        let named = Some(&[named.as_str(), desk.as_str()][..]);
        let seen = w.one(false, OUTSIDE, NOTICE, None, named).expect("there");
        match value {
            Some(v) => assert_eq!(shown(&seen, carries).as_deref(), Some(v)),
            None => assert!(matches!(
                seen.properties[&address(carries)],
                Cell::Failed | Cell::NotComputable(_)
            )),
        }
        assert_eq!(shown(&seen, "desk_to_find").as_deref(), Some("12"));
        let record = w.record();
        let line = record.lines().last().expect("a line");
        let line = shared::json::read(line).expect("an object");
        for (part, e, p) in [("read", NOTICE, carries), ("used", BOTH, of)] {
            let written = format!(
                r#"[{{"entity":"{}","properties":["{}"]}}]"#,
                id(e).as_str(),
                address(p)
            );
            let found = shared::canonical::canonical(line.get(part).expect(part));
            assert_eq!(String::from_utf8(found).expect("text"), written);
        }
    }
    // One with no number carries nobody's.
    let named = address("to_call");
    let seen = w.one(false, NOTICE, OUTSIDE, None, Some(&[&named]));
    assert!(seen.expect("there").properties.contains_key(&named));
    assert_eq!(w.record().lines().count(), 4);
    // That nobody has a number is told of everyone.
    let named = address("who_has_it");
    let seen = w.one(false, OUTSIDE, NOTICE, None, Some(&[&named]));
    let nobody = Shown::List {
        of: Vec::new(),
        ordered: false,
    };
    assert_eq!(seen.expect("there").properties[&named], Cell::Shown(nobody));
    let record = w.record();
    let line = record.lines().nth(4).expect("a fifth line");
    assert!(
        [DOCTOR, BOTH]
            .iter()
            .all(|e| line.contains(id(*e).as_str()))
    );
}

/// The record is one file, open once, and of one organisation.
#[test]
fn nothing_is_released_into_another_record() {
    let mut w = Ward::new("record");
    assert!(start::releases(&w.kernel).is_err());
    let other = kernel(&w.at.join("other"), door_9::Kind::Main);
    let mut releases = start::releases(&other).expect("its own record");
    let (reader, clock) = (id(DOCTOR), the_clock::set(NOW));
    let asked = Asked {
        reader: &reader,
        on_behalf: OnBehalf::Themselves,
        now: None,
        t: None,
        r: None,
    };
    let at = (&w.kernel, &w.graph);
    let found = one(
        at,
        (&w.first, &clock),
        &mut releases,
        &asked,
        &id(BOTH),
        None,
    );
    assert!(matches!(found, Err(Error::Wrong(_))), "{found:?}");
    let written = std::fs::read(w.at.join("other/releases.jsonl")).expect("the record");
    assert_eq!(written, b"");
    assert!(w.one(false, DOCTOR, BOTH, None, None).is_some());
}
