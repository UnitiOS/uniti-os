//! **Who sees Budi** (slice 1 of stage 1, its end): recorded through the
//! write gate, read through the read gate — by a colleague his name, by an
//! administrator and himself his details, by one from outside nothing, not
//! even that he is there. And every personal value shown is written down
//! before it leaves.

#[allow(dead_code)]
mod nusantara;
mod package;

use evaluator::Value;
use kernel::{AsOf, Id, Time};
use reactions_and_clock::door_1 as the_clock;
use read_gate::door_1::{Asked, Cell, Entity, List, OnBehalf, Page, Shown, list, one, why};
use read_gate::{Error, Releases};
use shared::json::Json;

use nusantara::{EMAIL, NAME, NINE, Nusantara, PERSON};

fn asked(reader: &Id) -> Asked<'_> {
    Asked {
        reader,
        on_behalf: OnBehalf::Themselves,
        now: None,
        t: None,
        r: None,
    }
}

/// An entity, and properties of it.
type Of = (String, Vec<String>);

struct Reading {
    n: Nusantara,
    releases: Releases,
}

impl Reading {
    fn one(&mut self, asked: &Asked<'_>, entity: &Id, of: Option<&[&str]>) -> Option<Entity> {
        let clock = the_clock::set(self.n.now);
        let at = (&self.n.kernel, self.n.graph);
        let from = (&self.n.sets, &clock);
        one(at, from, &mut self.releases, asked, entity, of)
            .expect("read")
            .of
    }

    fn people(&mut self, reader: &Id, after: Option<&Id>, most: usize) -> List {
        let clock = the_clock::set(self.n.now);
        let at = (&self.n.kernel, self.n.graph);
        let from = (&self.n.sets, &clock);
        let page = Page { after, most };
        let of = (PERSON, Some(&[NAME][..]));
        list(at, from, &mut self.releases, &asked(reader), of, page).expect("read")
    }

    /// The record of releases, as it is on the disk: who read, and which
    /// properties of whom.
    fn released(&self) -> Vec<(String, Vec<Of>)> {
        let file = self.n.at.join("kernel/releases.jsonl");
        let lines = std::fs::read_to_string(file).expect("the record");
        let word = |x: &Json, key: &str| x.get(key).and_then(Json::as_text).map(str::to_owned);
        let items = |x: &Json, key: &str| match x.get(key) {
            Some(Json::List(l)) => l.clone(),
            other => panic!("{other:?}"),
        };
        let one = |line: &str| {
            let x = shared::json::read(line).expect("JSON");
            assert_eq!(word(&x, "format").as_deref(), Some("1"));
            assert!(word(&x, "at").is_some());
            let read = items(&x, "read").into_iter().map(|e| {
                let properties = items(&e, "properties");
                let properties = properties.iter().filter_map(Json::as_text);
                (
                    word(&e, "entity").expect("whose"),
                    properties.map(str::to_owned).collect(),
                )
            });
            (word(&x, "reader").expect("who"), read.collect())
        };
        lines.lines().map(one).collect()
    }
}

fn text(cell: Option<&Cell>) -> &str {
    match cell {
        Some(Cell::Shown(Shown::Value(Value::Text { text, .. }))) => text,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_member_sees_him_and_one_from_outside_does_not() {
    let Some(mut n) = Nusantara::born("read") else {
        return;
    };
    let sari = n.born.founder.clone();
    let budi = n.person("Budi", "budi@example");
    let rina = n.person("Rina", "rina@example");
    let joko = n.person("Joko", "joko@example");
    n.role("add_member", &budi);
    n.role("add_member", &rina);
    let nobody = Id::parse("00000000-0000-4000-8000-000000000001").expect("an identifier");
    let before_rina_left = AsOf::Position(kernel::door_13::state(&n.kernel).last);
    let releases = read_gate::start::releases(&n.kernel).expect("the record");
    let mut r = Reading { n, releases };

    // Rina, a colleague: his name, and that there is more, closed to her.
    let seen = r.one(&asked(&rina), &budi, None).expect("there");
    assert_eq!(seen.concepts, [PERSON]);
    assert_eq!(text(seen.properties.get(NAME)), "Budi");
    assert_eq!(seen.properties.get(EMAIL), Some(&Cell::Closed));
    // His details: to Sari, an administrator, and to himself.
    for reader in [&sari, &budi] {
        let seen = r.one(&asked(reader), &budi, None).expect("there");
        assert_eq!(text(seen.properties.get(EMAIL)), "budi@example");
        assert!(!seen.properties.values().any(|c| *c == Cell::Closed));
    }
    // Joko, no member, sees himself, and nobody else; Rina does not see him.
    assert!(r.one(&asked(&joko), &joko, None).is_some());
    let not_there = [
        (&joko, &budi),
        (&joko, &r.n.born.organisation.clone()),
        (&rina, &joko),
        (&nobody, &budi),
        // The same answer as of one who does not exist.
        (&rina, &nobody),
        (&nobody, &nobody),
    ];
    for (reader, entity) in not_there {
        assert_eq!(r.one(&asked(reader), entity, Some(&[NAME])), None);
    }

    // A list holds those who are there for the reader, and says nothing of
    // the rest; its pages are counted after that.
    let names = |l: &List| -> Vec<String> {
        let names = l.of.iter().map(|e| text(e.properties.get(NAME)).to_owned());
        names.collect()
    };
    let mut all = names(&r.people(&rina, None, 10));
    all.sort();
    assert_eq!(all, ["Budi", "Rina", "Sari Wulandari"]);
    assert_eq!(r.people(&sari, None, 10).of.len(), 4);
    assert_eq!(names(&r.people(&joko, None, 10)), ["Joko"]);
    assert_eq!(r.people(&nobody, None, 10).of, []);
    let first = r.people(&rina, None, 2);
    assert!(first.more && first.of.len() == 2);
    let rest = r.people(&rina, Some(&first.of[1].id), 2);
    assert!(!rest.more && rest.of.len() == 1);

    // The organisation's members: a reference to one not there for the
    // reader says only that it is closed. Sari sees every one.
    let members = "uniti-base/permissions/members";
    let organisation = r.n.born.organisation.clone();
    let seen = r.one(&asked(&rina), &organisation, Some(&[members]));
    let of = match seen.expect("there").properties.remove(members) {
        Some(Cell::Shown(Shown::List { of, .. })) => of,
        other => panic!("{other:?}"),
    };
    assert_eq!((of.len(), of.contains(&Shown::Closed)), (3, false));

    // Rina leaves. Rights are judged now: what she could see then is closed,
    // also where she asks about the time when she could. And who stays sees
    // her no more as a colleague, but as one was then.
    r.n.role("end_membership", &rina);
    let then = Time::parse("2026-12-01T09:30:00+07:00").expect("a time");
    let mut past = asked(&rina);
    (past.t, past.r) = (Some(&then), Some(before_rina_left));
    assert_eq!(r.one(&past, &budi, None), None);
    assert_eq!(r.one(&asked(&rina), &budi, None), None);
    // Nor does a clock gone back bring her right back.
    let now = std::mem::replace(&mut r.n.now, NINE);
    assert_eq!(r.one(&asked(&rina), &budi, None), None);
    r.n.now = now;

    // What was shown of someone is written down: never the value, and not a
    // word of what was closed or empty.
    let released = r.released();
    let id = |id: &Id| id.as_str().to_owned();
    let budis = |of: &[&str]| {
        let of = of.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>();
        vec![(id(&budi), of)]
    };
    assert_eq!(released[0], (id(&rina), budis(&[NAME])));
    assert_eq!(released[1].0, id(&sari));
    let (_, of) = &released[1].1[0];
    assert!(of.contains(&EMAIL.to_owned()) && of.contains(&NAME.to_owned()));
    assert!(!of.iter().any(|p| p.ends_with("/own_language")), "{of:?}");
    assert!(released.iter().all(|(who, _)| *who != id(&nobody)));
    let file = std::fs::read_to_string(r.n.at.join("kernel/releases.jsonl")).expect("read");
    assert!(!file.contains("budi@example") && !file.contains("Budi"));

    // Why something is closed is told of examples only.
    let clock = the_clock::set(r.n.now);
    let at = (&r.n.kernel, r.n.graph);
    let told = why(at, (&r.n.sets, &clock), &asked(&joko), &budi, None);
    assert!(matches!(told, Err(Error::NotAnExample)));
    let _ = std::fs::remove_dir_all(&r.n.at);
}
