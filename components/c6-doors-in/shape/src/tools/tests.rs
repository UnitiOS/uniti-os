use std::collections::BTreeSet;

use model_store::door_1::SetFingerprint;
use model_store::door_22::{Concept, LinkedType};

use crate::envelope::schemas;

use super::*;

/// A set of these concepts, each with a name, and a reference to the first.
fn set(concepts: &[&str]) -> Schema {
    let set = SetFingerprint::parse(&format!("sha256:{}", "0".repeat(64))).expect("a set");
    let mut out = Schema {
        set,
        concepts: BTreeMap::new(),
        properties: BTreeMap::new(),
        words: BTreeMap::new(),
    };
    let of = |kind, to: Option<&str>| {
        Some(LinkedType {
            kind,
            to: to.map(str::to_owned),
            quantity: None,
            direction: None,
            many: false,
        })
    };
    for (n, address) in concepts.iter().enumerate() {
        let (name, refers) = (format!("a/b/name_{n}"), format!("a/b/refers_{n}"));
        let first = concepts[0];
        for (p, of) in [
            (&name, of(TypeKind::Text, None)),
            (&refers, of(TypeKind::Reference, Some(first))),
        ] {
            let property = Property {
                searchable: p == &name,
                of,
                computed: false,
                personal: Some(false),
                choices: Vec::new(),
            };
            out.properties.insert(p.clone(), property);
        }
        let concept = Concept {
            above: vec![(*address).to_owned()],
            title: Some(name.clone()),
            properties: [(name, true), (refers, false)].into(),
            referring: Vec::new(),
        };
        out.concepts.insert((*address).to_owned(), concept);
        let words = CardWords {
            module: "a/b".into(),
            label: [
                ("id".to_owned(), format!("Perahu {n}")),
                ("en".to_owned(), format!("Boat {n}")),
            ]
            .into(),
            definition: [("en".to_owned(), format!("What floats, the {n}th."))].into(),
        };
        out.words.insert((*address).to_owned(), words);
    }
    let all = (0..concepts.len()).map(|n| format!("a/b/refers_{n}"));
    let all = all.collect();
    if let Some(first) = concepts.first() {
        out.concepts.get_mut(*first).expect("it").referring = all;
    }
    out
}

fn named(of: &[&str]) -> Vec<String> {
    let of = set(of);
    Names::of(&of, &Acts::default())
        .listed
        .into_keys()
        .collect()
}

fn fits(name: &str) -> bool {
    let sign = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    name.len() <= 64 && name.chars().all(sign)
}

fn many(n: usize) -> Vec<String> {
    (0..n).map(|n| format!("a/b/C{n:02}")).collect()
}

fn lent(of: &[String]) -> Vec<&str> {
    of.iter().map(String::as_str).collect()
}

#[test]
fn a_name_is_made_from_the_address() {
    let names = named(&["demo/boat-hire/Boat"]);
    let of = |what| format!("demo_boat-hire_Boat-{what}");
    assert_eq!(names, ["list", "read", "referring"].map(of));
}

#[test]
fn a_long_name_is_cut_and_ends_in_the_fingerprint_of_all_of_it() {
    // Of 63, 64, and 65 signs with "-read"; and two alike in the first 47.
    let long = |n: usize, end: &str| format!("a/b/C{}{end}", "x".repeat(n - 11));
    for (n, whole) in [(63, true), (64, true), (65, false)] {
        let address = long(n, "y");
        let uncut = format!("{}-read", address.replace('/', "_"));
        assert_eq!(uncut.len(), n);
        let names = named(&[&address]);
        assert!(names.iter().all(|n| fits(n)), "{names:?}");
        assert_eq!(names.contains(&uncut), whole, "{n}");
        if !whole {
            let end = &signs(&uncut)[..16];
            let cut = format!("{}-{end}", &uncut[..47]);
            assert!(names.contains(&cut), "{names:?}");
        }
    }
    let two = [long(90, "y"), long(90, "z")];
    // Two of each, and one of the first, which is referred to.
    assert_eq!(named(&lent(&two)).len(), 5, "each its own");
}

#[test]
fn two_names_that_differ_in_large_letters_alone_are_both_told_apart() {
    let names = named(&["a/b/BoatHire", "a/b/Boathire", "a/b/Dock"]);
    assert_eq!(names.len(), 7);
    let folded: std::collections::BTreeSet<_> = names.iter().map(|n| n.to_lowercase()).collect();
    assert_eq!(folded.len(), 7);
    for alike in ["a_b_BoatHire-read", "a_b_Boathire-read"] {
        assert!(!names.contains(&alike.to_owned()));
        let end = &signs(alike)[..16];
        assert!(names.contains(&format!("{alike}-{end}")), "{names:?}");
    }
    // As another program works it out.
    assert_eq!(signs("a_b_BoatHire-read")[..16], *"9d11b7cf15735ec1");
    assert!(names.contains(&"a_b_Dock-read".to_owned()));
}

/// The list of one reader, of what is open to them.
fn listed(whole: &Schema, open: &Schema) -> Vec<String> {
    let names = Names::of(whole, &Acts::default());
    let tools = Tools {
        names: &names,
        open,
        acts: &Acts::default(),
        task: false,
        language: "en",
    };
    tools.listed().into_iter().map(|t| t.name).collect()
}

/// F-94, 6: the fingerprint would tell of a twin that is closed.
#[test]
fn a_twin_is_told_of_only_where_both_are_open() {
    let both = set(&["a/b/Boathire", "a/b/BoatHire"]);
    let mut one = both.clone();
    one.concepts.remove("a/b/Boathire");
    let alone = set(&["a/b/BoatHire"]);
    let list = listed(&one, &one);
    assert_eq!(list, [SEARCH, "a_b_BoatHire-list", "a_b_BoatHire-read"]);
    assert_eq!(list[1], listed(&alone, &alone)[1]);

    // Whichever name its client holds, of before or after a change of rights.
    let marked = format!("a_b_BoatHire-read-{}", &signs("a_b_BoatHire-read")[..16]);
    assert!(listed(&both, &both).contains(&marked));
    for open in [&both, &one] {
        let names = Names::of(open, &Acts::default());
        let tools = Tools {
            names: &names,
            open,
            acts: &Acts::default(),
            task: false,
            language: "en",
        };
        for name in ["a_b_BoatHire-read", &marked] {
            let found = tools.called(name);
            assert_eq!(
                found,
                Some(("a/b/BoatHire", Does::Reads(What::Read))),
                "{name}"
            );
        }
        let twin = tools.called("a_b_Boathire-read").is_some();
        assert_eq!(twin, open.concepts.len() == 2);
    }
}

#[test]
fn above_forty_tools_they_are_found_and_read_by_the_joint_way() {
    // Two of each concept, one more of the first, and the search.
    let all = many(19);
    let of = set(&lent(&all));
    let list = listed(&of, &of);
    assert_eq!(list.len(), 40);
    assert_eq!(list[0], SEARCH);
    assert!(!list.contains(&READ.to_owned()) && !list.contains(&FIND.to_owned()));

    let all = many(20);
    let of = set(&lent(&all));
    assert_eq!(listed(&of, &of), [FIND, READ, SEARCH]);

    // Who works under a task is told of it too, and it counts as one.
    let own = |of: &Schema| {
        let names = Names::of(of, &Acts::default());
        let tools = Tools {
            names: &names,
            open: of,
            acts: &Acts::default(),
            task: true,
            language: "en",
        };
        let list = tools.listed().into_iter().map(|t| t.name);
        list.collect::<Vec<_>>()
    };
    assert_eq!(own(&of), [FIND, READ, MY_TASK, SEARCH]);
    let forty = set(&lent(&many(19)));
    assert_eq!(own(&forty), [FIND, READ, MY_TASK, SEARCH]);
    let less = own(&set(&lent(&many(18))));
    assert_eq!((less.len(), &*less[0], &*less[1]), (39, MY_TASK, SEARCH));

    // It is the reader's own list that is counted; and a tool the list does
    // not hold is there all the same.
    let few = set(&lent(&all[..3]));
    assert_eq!(listed(&of, &few).len(), 8);
    let names = Names::of(&of, &Acts::default());
    let none = Acts::default();
    let tools = |open| Tools {
        names: &names,
        open,
        acts: &none,
        task: false,
        language: "en",
    };
    assert_eq!(
        tools(&of).called("a_b_C19-list"),
        Some(("a/b/C19", Does::Reads(What::List)))
    );
    // Closed, or not there: the same.
    for not in ["a_b_C19-list", "a_b_C99-list", "a_b_C01-referring", "read"] {
        assert_eq!(tools(&few).called(not), None, "{not}");
    }
}

#[test]
fn tools_are_found_by_what_people_call_them() {
    let all = many(20);
    let of = set(&lent(&all));
    let names = Names::of(&of, &Acts::default());
    let tools = Tools {
        names: &names,
        open: &of,
        acts: &Acts::default(),
        task: false,
        language: "en",
    };
    let found = |words: Option<&str>, after: Option<&str>| {
        let told = tools.found(&Finds {
            words: words.map(str::to_owned),
            after: after.map(str::to_owned),
        });
        let Some(Json::List(found)) = told.get("tools") else {
            panic!("{told:?}")
        };
        let of = |t: &Json| t.get("name").and_then(Json::as_text).map(str::to_owned);
        let after = told.get("after").and_then(Json::as_text).map(str::to_owned);
        assert_eq!(told.get("more"), Some(&Json::YesNo(after.is_some())));
        (found.iter().filter_map(of).collect::<Vec<_>>(), after)
    };
    // In any language of the card, whatever the letters; the best first.
    let (first, _) = found(Some("PERAHU 17th"), None);
    assert_eq!(first[..2], ["a_b_C17-list", "a_b_C17-read"]);
    assert_eq!(found(Some("aeroplane"), None), (Vec::new(), None));
    // What it is called, before what is said of others; and a word as short
    // as "a" is none.
    let (first, _) = found(Some("what a c05"), None);
    assert_eq!(first[..2], ["a_b_C05-list", "a_b_C05-read"]);
    assert_eq!(found(Some("a aeroplane"), None), (Vec::new(), None));
    // Every one, page by page, each once.
    let (mut all, mut after) = found(None, None);
    assert_eq!(all.len(), 10);
    while let Some(last) = after {
        let (more, next) = found(None, Some(&last));
        all.extend(more);
        after = next;
    }
    let listed: Vec<String> = tools.all().map(|(name, ..)| name.to_owned()).collect();
    assert_eq!(all, listed);
    assert_eq!(found(None, Some("not_there")).0, Vec::<String>::new());
}

/// Each schema is one of JSON's, of an object, that takes nothing it does not
/// name; and it stands without looking anything up elsewhere.
#[test]
fn every_schema_is_whole_in_itself() {
    let few = many(3);
    let many = many(20);
    for of in [set(&lent(&few)), set(&lent(&many))] {
        let names = Names::of(&of, &Acts::default());
        let tools = Tools {
            names: &names,
            open: &of,
            acts: &Acts::default(),
            task: false,
            language: "en",
        };
        let titles: BTreeSet<_> = tools.listed().into_iter().map(|t| t.title).collect();
        assert_eq!(titles.len(), tools.listed().len(), "{titles:?}");
        if of.concepts.len() == 3 {
            // What it does stands in the title (F-94, 2).
            for does in ["read one", "list them", "find what refers to one"] {
                assert!(titles.contains(&format!("Boat 0: {does}")), "{titles:?}");
            }
        }
        for t in tools.listed() {
            assert!(fits(&t.name), "{}", t.name);
            assert_eq!(t.name.contains('_'), t.address.is_some(), "{}", t.name);
            assert!(!t.title.is_empty() && !t.description.is_empty());
            let input = &t.input;
            assert_eq!(input.get("type").and_then(Json::as_text), Some("object"));
            assert_eq!(input.get("additionalProperties"), Some(&Json::YesNo(false)));
            let parts = input.get("properties").and_then(Json::as_object);
            let parts = parts.expect("its parts");
            for (name, of) in parts {
                assert!(of.get("type").is_some(), "{} {name}", t.name);
                assert!(of.get("description").is_some(), "{} {name}", t.name);
            }
            if let Some(Json::List(required)) = input.get("required") {
                let there = |r: &Json| parts.iter().any(|(k, _)| Some(&**k) == r.as_text());
                assert!(!required.is_empty() && required.iter().all(there));
            }
            // The limits it is held to, as numbers.
            let written = schemas(input);
            assert!(!written.contains("u0000"), "{written}");
            for (part, says) in [
                ("properties", r#""maxItems":100"#),
                ("properties", r#""maxLength":200"#),
                ("text", r#""maxLength":200"#),
                ("words", r#""maxLength":200"#),
            ] {
                let there = parts.iter().any(|(k, _)| k == part);
                assert!(!there || written.contains(says), "{part}: {written}");
            }
            let pages = r#""dependentRequired":{"after":["by"],"most":["by"]}"#;
            assert_eq!(written.contains(pages), t.name.ends_with("-referring"));
            assert!(!written.contains("$ref"), "{written}");
        }
    }
}

/// What is given is judged as its schema says: every part it names is taken,
/// no other, and none it requires may be left out.
#[test]
fn what_a_tool_is_given_is_judged_by_its_schema() {
    use crate::reading::{finds, joint, reads, searches};

    let one = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11";
    let given = |name: &str| match name {
        "entity" | "after" => text(one),
        "valid" | "known" => text("2026-12-01T09:00:00+07:00"),
        "most" => text("500"),
        "properties" => Json::List(vec![text("a/b/c")]),
        "with" => Json::Object(Vec::new()),
        "what" => text("list"),
        _ => text("a/b/c"),
    };
    let few = set(&["a/b/C"]);
    let names = Names::of(&few, &Acts::default());
    let tools = Tools {
        names: &names,
        open: &few,
        acts: &Acts::default(),
        task: false,
        language: "en",
    };
    let mut all = tools.listed();
    all.extend([find(), read()]);
    assert_eq!(all.len(), 6);
    for t in all {
        let takes = |of: &[(String, Json)]| {
            let of = Json::Object(of.to_vec());
            match (tools.called(&t.name), t.name.as_str()) {
                (Some((_, Does::Reads(what))), _) => reads(what, &of).is_ok(),
                (_, FIND) => finds(&of).is_ok(),
                (_, READ) => joint(&of).is_ok(),
                _ => searches(&of).is_ok(),
            }
        };
        let parts = t.input.get("properties").and_then(Json::as_object);
        let parts = parts.expect("its parts").iter();
        let whole: Vec<_> = parts.map(|(k, _)| (k.clone(), given(k))).collect();
        assert!(takes(&whole), "{}", t.name);
        let more = [&whole[..], &[("more".to_owned(), text("a"))]].concat();
        assert!(!takes(&more), "{}", t.name);
        let required = match t.input.get("required") {
            Some(Json::List(of)) => of.clone(),
            _ => Vec::new(),
        };
        let required: Vec<_> = required.iter().filter_map(Json::as_text).collect();
        // What needs another part is not taken without it.
        if let Some(Json::Object(needs)) = t.input.get("dependentRequired") {
            for (k, _) in needs {
                let of = ["entity", k].map(|k| (k.to_owned(), given(k)));
                assert!(!takes(&of), "{} {k}", t.name);
            }
        }
        let least = |without: &str| {
            let of = required.iter().filter(|k| **k != without);
            let of: Vec<_> = of.map(|k| ((*k).to_owned(), given(k))).collect();
            takes(&of)
        };
        assert!(least(""), "{}", t.name);
        for k in &required {
            assert!(!least(k), "{} without {k}", t.name);
        }
    }
}

/// F-91, point 2.
#[test]
fn a_reference_to_what_is_cut_says_that_it_refers_and_not_to_what() {
    let whole = set(&["a/b/Vault", "a/b/Good"]);
    let mut open = whole.clone();
    open.concepts.remove("a/b/Vault");
    open.words.remove("a/b/Vault");
    let refers = open.properties.get_mut("a/b/refers_1").expect("it");
    refers.of.as_mut().expect("its type").to = None;
    let names = Names::of(&whole, &Acts::default());
    let tools = Tools {
        names: &names,
        open: &open,
        acts: &Acts::default(),
        task: false,
        language: "en",
    };
    let all = tools.listed();
    let list: Vec<_> = all.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(list, [SEARCH, "a_b_Good-list", "a_b_Good-read"]);
    let read = &all[2].description;
    assert!(read.contains("refers to something"), "{read}");
    assert!(!format!("{all:?}").contains("Vault"));
}
