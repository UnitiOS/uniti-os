//! Each rule of linking, shown to hold and shown to refuse.

use model_store_ir::Module;

fn module(text: &str) -> Module {
    let (m, findings) = model_store_read::read_text(text).expect("a document");
    assert!(findings.is_empty(), "{findings:?}");
    m
}

/// A module `owner/name@v1` with the given uses and content.
fn doc(address: &str, uses: &str, content: &str, applies: &str) -> Module {
    let forms = r#""forms":{"module":"1","concept":"1","property":"1","choice_list":"1","choice":"1","applies_to":"1","computed":"1"}"#;
    let mut parts = vec![
        format!(r#""module":"{address}","version":"v1""#),
        forms.to_string(),
    ];
    if !uses.is_empty() {
        parts.push(format!(r#""uses":{{{uses}}}"#));
    }
    if !content.is_empty() {
        parts.push(format!(r#""content":{{{content}}}"#));
    }
    if !applies.is_empty() {
        parts.push(format!(r#""applies_to":{{{applies}}}"#));
    }
    module(&format!("{{{}}}", parts.join(",")))
}

fn checks(root: &str, store: &[&Module]) -> Vec<&'static str> {
    model_store_link::link(&[(root, "v1")], store)
        .findings
        .iter()
        .map(|f| f.check)
        .collect()
}

const TEXT: &str = r#""type":{"type":"text"}"#;

#[test]
fn names_resolve_short_and_full() {
    let item = doc(
        "u/item",
        "",
        &format!(r#""Item":{{"form":"concept"}},"name":{{"form":"property",{TEXT}}}"#),
        "",
    );
    let rental = doc(
        "a/rental",
        r#""u/item":"v1""#,
        r#""Rental":{"form":"concept"},"item":{"form":"property","type":{"type":"reference","to":"Item"}}"#,
        r#""Rental":{"item":{"required":true}},"u/item/Item":{"name":{}}"#,
    );
    let set = model_store_link::link(&[("a/rental", "v1")], &[&item, &rental]);
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    assert_eq!(
        set.properties["a/rental/item"]
            .value_type
            .as_ref()
            .unwrap()
            .to
            .as_deref(),
        Some("u/item/Item")
    );
    assert_eq!(
        set.applies_to("a/rental/Rental").get("a/rental/item"),
        Some(&true)
    );
    assert!(set.applies_to("u/item/Item").contains_key("u/item/name"));
    assert_eq!(set.modules.len(), 2);
}

#[test]
fn a_name_not_found_or_found_twice() {
    let a = doc("u/a", "", r#""Item":{"form":"concept"}"#, "");
    let b = doc("u/b", "", r#""Item":{"form":"concept"}"#, "");
    let c = doc("u/c", "", "", "");
    let both = doc("o/x", r#""u/a":"v1","u/b":"v1""#, "", r#""Item":{}"#);
    assert!(checks("o/x", &[&a, &b, &both]).contains(&"NOTATION-9"));
    let missing = doc("o/y", r#""u/a":"v1""#, "", r#""Thing":{}"#);
    assert!(checks("o/y", &[&a, &missing]).contains(&"CALC-17"));
    let not_used = doc("o/z", r#""u/a":"v1""#, "", r#""u/c/Item":{}"#);
    assert!(checks("o/z", &[&a, &c, &not_used]).contains(&"CALC-17"));
    let wrong_kind = doc(
        "o/w",
        "",
        &format!(r#""Item":{{"form":"concept"}},"name":{{"form":"property",{TEXT}}}"#),
        r#""name":{}"#,
    );
    assert!(checks("o/w", &[&wrong_kind]).contains(&"CALC-17"));
}

#[test]
fn required_only_by_the_owner_of_the_concept() {
    let item = doc(
        "u/item",
        "",
        &format!(r#""Item":{{"form":"concept"}},"name":{{"form":"property",{TEXT}}}"#),
        "",
    );
    let other = doc(
        "o/x",
        r#""u/item":"v1""#,
        "",
        r#""Item":{"name":{"required":true}}"#,
    );
    assert_eq!(checks("o/x", &[&item, &other]), ["CONCEPT-8"]);
}

#[test]
fn choices_added_only_to_an_open_list() {
    let lists = doc(
        "u/lists",
        "",
        r#""Open":{"form":"choice_list","kind":"open","choices":["a"]},"Closed":{"form":"choice_list","kind":"closed","choices":["b"]}"#,
        "",
    );
    let adds = doc(
        "o/x",
        r#""u/lists":"v1""#,
        r#""c":{"form":"choice","list":"Open"},"d":{"form":"choice","list":"Closed"}"#,
        "",
    );
    let set = model_store_link::link(&[("o/x", "v1")], &[&lists, &adds]);
    let found: Vec<_> = set.findings.iter().map(|f| f.check).collect();
    assert_eq!(found, ["VALUE-13"]);
    assert_eq!(
        set.choice_lists["u/lists/Open"].choices,
        ["u/lists/a", "o/x/c"]
    );
    assert_eq!(set.choice_lists["u/lists/Closed"].choices, ["u/lists/b"]);
}

#[test]
fn parents_inherit_and_never_loop() {
    let m = doc(
        "u/m",
        "",
        &format!(
            r#""Party":{{"form":"concept"}},"Person":{{"form":"concept","parent":"Party"}},"name":{{"form":"property",{TEXT}}}"#
        ),
        r#""Party":{"name":{"required":true}}"#,
    );
    let set = model_store_link::link(&[("u/m", "v1")], &[&m]);
    assert!(set.findings.is_empty());
    assert!(set.is_a("u/m/Person", "u/m/Party"));
    assert_eq!(set.applies_to("u/m/Person").get("u/m/name"), Some(&true));
    let looped = doc(
        "u/l",
        "",
        r#""A":{"form":"concept","parent":"B"},"B":{"form":"concept","parent":"A"}"#,
        "",
    );
    assert!(checks("u/l", &[&looped]).contains(&"CONCEPT-10"));
}

#[test]
fn one_version_per_module_and_none_missing() {
    let a1 = doc("u/a", "", "", "");
    let mut a2 = a1.clone();
    a2.version = Some("v2".into());
    let x = doc("o/x", r#""u/a":"v1","o/y":"v1""#, "", "");
    let y = doc("o/y", r#""u/a":"v2""#, "", "");
    assert!(checks("o/x", &[&a1, &a2, &x, &y]).contains(&"CHANGE-16"));
    assert!(checks("o/x", &[&a1, &x]).contains(&"CHANGE-14"));
}

#[test]
fn bridges_connect_content_of_one_kind() {
    let a = doc(
        "u/a",
        "",
        &format!(r#""Item":{{"form":"concept"}},"name":{{"form":"property",{TEXT}}}"#),
        "",
    );
    let ok = doc(
        "o/x",
        r#""u/a":"v1""#,
        r#""Thing":{"form":"concept","bridges":[{"relation":"same_as","target":"u/a/Item"},{"relation":"similar","target":"https://schema.org/Thing"}]}"#,
        "",
    );
    assert!(checks("o/x", &[&a, &ok]).is_empty());
    let wrong = doc(
        "o/y",
        r#""u/a":"v1""#,
        r#""Thing":{"form":"concept","bridges":[{"relation":"same_as","target":"u/a/name"}]}"#,
        "",
    );
    assert_eq!(checks("o/y", &[&a, &wrong]), ["RELATION-12"]);
    let gone = doc(
        "o/z",
        r#""u/a":"v1""#,
        r#""Thing":{"form":"concept","bridges":[{"relation":"same_as","target":"u/a/Nothing"}]}"#,
        "",
    );
    assert_eq!(checks("o/z", &[&a, &gone]), ["RELATION-12"]);
}

#[test]
fn a_title_is_a_property_of_one_value_the_module_applies() {
    let text = r#""module":"u/t","version":"v1","forms":{"module":"1","concept":"1","property":"1","applies_to":"1","title":"1"}"#;
    let ok = module(&format!(
        r#"{{{text},"content":{{"Item":{{"form":"concept","title":"name"}},"name":{{"form":"property",{TEXT}}}}},"applies_to":{{"Item":{{"name":{{}}}}}}}}"#
    ));
    let set = model_store_link::link(&[("u/t", "v1")], &[&ok]);
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    assert_eq!(set.concepts["u/t/Item"].title.as_deref(), Some("u/t/name"));
    let not_applied = module(&format!(
        r#"{{{text},"content":{{"Item":{{"form":"concept","title":"name"}},"name":{{"form":"property",{TEXT}}}}}}}"#
    ));
    assert_eq!(checks("u/t", &[&not_applied]), ["title.1"]);
}

/// `title.2` (F-49): a person is of the standard's module, their name of
/// another.
#[test]
fn a_module_marks_the_title_of_a_concept_of_another() {
    let head = |name: &str, uses: &str| {
        format!(
            r#""module":"{name}","version":"v1","uses":{{{uses}}},"forms":{{"module":"1","concept":"1","property":"1","applies_to":"1","title":"1"}}"#
        )
    };
    let party = |title: &str| {
        module(&format!(
            r#"{{{},"content":{{"Person":{{"form":"concept"{title}}},"number":{{"form":"property",{TEXT}}}}},"applies_to":{{"Person":{{"number":{{}}}}}}}}"#,
            head("u/party", "").replace(
                if title.is_empty() {
                    ",\"title\":\"1\""
                } else {
                    "~"
                },
                ""
            )
        ))
    };
    let names = |module_name: &str, property: &str, of: &str| {
        module(&format!(
            r#"{{{},"content":{{"{property}":{{"form":"property","type":{of}}}}},"applies_to":{{"Person":{{"{property}":{{"title":true}}}}}}}}"#,
            head(module_name, r#""u/party":"v1""#).replace("\"concept\":\"1\",", "")
        ))
    };
    let text = r#"{"type":"text"}"#;
    let (plain, titled) = (party(""), party(r#","title":"number""#));
    let name = names("o/names", "name", text);
    let set = model_store_link::link(&[("o/names", "v1")], &[&plain, &name]);
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    let title = set.concepts["u/party/Person"].title.as_deref();
    assert_eq!(title, Some("o/names/name"));

    assert_eq!(checks("o/names", &[&titled, &name]), ["title.2"]);
    let yes = names("o/names", "name", r#"{"type":"yes_no"}"#);
    assert_eq!(checks("o/names", &[&plain, &yes]), ["title.2"]);
    let other = names("p/nicks", "nick", text);
    let set = model_store_link::link(
        &[("o/names", "v1"), ("p/nicks", "v1")],
        &[&plain, &name, &other],
    );
    let found: Vec<&str> = set.findings.iter().map(|f| f.check).collect();
    assert_eq!(found, ["title.2"]);
}

/// `title.2`: what a parent is named by is not taken over for its children,
/// where the parent's card says it; between two marks the nearest names it.
#[test]
fn a_title_a_concept_inherits_is_not_replaced_by_a_mark() {
    let text = r#"{"type":"text"}"#;
    let party = |title: &str, form: &str| {
        module(&format!(
            r#"{{"module":"u/party","version":"v1","forms":{{"module":"1","concept":"1","property":"1","applies_to":"1"{form}}},"content":{{"Party":{{"form":"concept"{title}}},"Person":{{"form":"concept","parent":"Party"}},"number":{{"form":"property",{TEXT}}}}},"applies_to":{{"Party":{{"number":{{}}}}}}}}"#
        ))
    };
    let names = |name: &str, concept: &str| {
        module(&format!(
            r#"{{"module":"{name}","version":"v1","uses":{{"u/party":"v1"}},"forms":{{"module":"1","property":"1","applies_to":"1","title":"1"}},"content":{{"name":{{"form":"property","type":{text}}}}},"applies_to":{{"{concept}":{{"name":{{"title":true}}}}}}}}"#
        ))
    };
    let plain = party("", "");
    let titled = party(r#","title":"number""#, r#","title":"1""#);
    let person = names("o/names", "Person");
    assert!(checks("o/names", &[&plain, &person]).is_empty());
    assert_eq!(checks("o/names", &[&titled, &person]), ["title.2"]);
    let all = names("p/all", "Party");
    let both = [("o/names", "v1"), ("p/all", "v1")];
    let set = model_store_link::link(&both, &[&plain, &person, &all]);
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    let title = |concept: &str| set.concepts[concept].title.as_deref();
    assert_eq!(title("u/party/Person"), Some("o/names/name"));
    assert_eq!(title("u/party/Party"), Some("p/all/name"));
}

#[test]
fn the_set_fingerprint_is_the_map_of_fingerprints() {
    use model_store_link::{Member, set_fingerprint};
    let member = |f: &str| Member {
        version: "v1".into(),
        fingerprint: f.into(),
    };
    let modules = [
        ("a/c".to_string(), member("sha256:y")),
        ("a/b".to_string(), member("sha256:x")),
    ]
    .into_iter()
    .collect();
    // Computed with Python's json and hashlib, as D-369 states it.
    assert_eq!(
        set_fingerprint(&modules),
        "sha256:1c9d07244a29fba28880c7c4f938cf4a66ae2b800d63dc7de5feb199ba9ac340"
    );
}

/// `example.1` along a chain of `as_in`, across modules.
#[test]
fn an_example_starts_from_another_that_exists() {
    let example = |address: &str, uses: &str, examples: &[(&str, &str)]| {
        let cards: Vec<String> = examples
            .iter()
            .map(|(name, facts)| {
                format!(r#""{name}":{{"form":"example","kind":"compute","facts":{{{facts}}}}}"#)
            })
            .collect();
        module(&format!(
            r#"{{"module":"{address}","version":"v1","forms":{{"module":"1","example":"1"}},"uses":{{{uses}}},"content":{{{}}}}}"#,
            cards.join(",")
        ))
    };
    let rows = |l: &str| format!(r#""rows":[{{"label":"{l}","entity":"e","property":"p"}}]"#);
    let one = example("u/a", "", &[("first", &rows("f1"))]);
    let uses = r#""u/a":"v1""#;
    let from = |other: &str, l: &str| format!(r#""as_in":"{other}",{}"#, rows(l));
    let tried = |examples: &[(&str, &str)]| checks("o/x", &[&one, &example("o/x", uses, examples)]);
    assert!(tried(&[("second", &from("first", "f2"))]).is_empty());
    assert!(tried(&[("second", &from("u/a/first", "f2"))]).is_empty());
    assert_eq!(tried(&[("second", &from("nothing", "f2"))]), ["example.1"]);
    assert_eq!(tried(&[("second", &from("first", "f1"))]), ["example.1"]);
    assert_eq!(
        tried(&[("b", &from("c", "f2")), ("c", &from("b", "f3"))]),
        ["example.1", "example.1"]
    );
}

/// The fingerprint of a version is its document's, also where the document
/// writes what is left out otherwise.
#[test]
fn a_version_is_named_by_its_document() {
    let text = r#"{"module":"o/x","version":"v1","forms":{"module":"1","property":"1"},
        "content":{"n":{"form":"property","searchable":false}}}"#;
    let (m, findings) = model_store_read::read_text(text).expect("a document");
    assert_eq!(findings.len(), 1);
    let doc = model_store_text::read_document(text).expect("a document");
    let set = model_store_link::link(&[("o/x", "v1")], &[&m]);
    assert_eq!(set.modules["o/x"].fingerprint, doc.fingerprint());
}
