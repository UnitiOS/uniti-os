//! The base modules of the birth package (`content/uniti-base/`), as the
//! system's owner approved their content (F-7, F-9 – F-12; D-392): each is
//! read with no finding, is complete, and the set of all three links with `uniti/party`
//! — the standard's, from the module corpus — with no finding.

use model_store_ir::{Body, Module};
use std::path::{Path, PathBuf};

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content/uniti-base")
}

/// The birth package: the application that holds them, and nothing else.
const PACKAGE: &str = "birth@v1.json";

fn base_modules() -> Vec<Module> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(folder())
        .expect("the folder of the base modules")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    assert_eq!(
        paths.len(),
        4,
        "System, Permissions, Approvals, the package"
    );
    paths
        .iter()
        .filter(|p| !p.ends_with(PACKAGE))
        .map(|p| {
            let text = std::fs::read_to_string(p).expect("a document");
            let (m, findings) = model_store_read::read_text(&text).expect("a document");
            let findings: Vec<String> = findings
                .iter()
                .map(|f| format!("{} at {}: {}", f.check, f.path, f.message))
                .collect();
            assert!(findings.is_empty(), "{}: {findings:#?}", p.display());
            m
        })
        .collect()
}

#[test]
fn every_base_module_reads_with_no_finding() {
    let modules = base_modules();
    let addresses: Vec<&str> = modules
        .iter()
        .map(|m| m.address.as_deref().unwrap_or(""))
        .collect();
    assert_eq!(
        addresses,
        [
            "uniti-base/approvals",
            "uniti-base/permissions",
            "uniti-base/system"
        ]
    );
}

/// Every card holds the parts the standard requires before a module is
/// frozen (F-17).
#[test]
fn every_base_module_is_complete() {
    for m in base_modules() {
        let holes: Vec<String> = model_store_check::complete(&m)
            .iter()
            .map(|f| format!("{} at {}: {}", f.check, f.path, f.message))
            .collect();
        assert!(holes.is_empty(), "{:?}: {holes:#?}", m.address);
    }
}

/// Personal are only what says something about a person (F-17): an agent in
/// a chat with no workflow never sees these, and erasing a person destroys
/// them.
#[test]
fn only_a_persons_own_details_are_personal() {
    let modules = base_modules();
    let mut personal: Vec<&str> = modules
        .iter()
        .flat_map(|m| m.cards.iter().flatten())
        .filter(|(_, c)| match &c.body {
            Body::Property(p) => p.personal == Some(true),
            Body::Computed(c) => c.rule.personal == Some(true),
            _ => false,
        })
        .map(|(name, _)| name.as_str())
        .collect();
    personal.sort_unstable();
    assert_eq!(personal, ["email", "own_language", "person_name"]);
}

/// A rule that opens a concept opens every property of it that is neither
/// personal nor marked `named_only` (D-181): of a person, nothing is left to
/// open so, and a member sees a colleague's name, no more (F-9, F-24).
#[test]
fn nothing_of_a_person_is_opened_unnamed() {
    let modules = base_modules();
    let mut open: Vec<&str> = Vec::new();
    for m in &modules {
        for (name, card) in m.cards.iter().flatten() {
            let Body::Computed(c) = &card.body else {
                continue;
            };
            if c.concept.as_deref() == Some("Person") && !c.named_only {
                open.push(name);
            }
        }
        for (concept, properties) in m.applies_to.iter().flatten() {
            if concept != "Person" {
                continue;
            }
            for name in properties.keys() {
                let closed = modules
                    .iter()
                    .flat_map(|m| m.cards.iter().flatten())
                    .any(|(n, c)| {
                        n == name
                            && matches!(&c.body, Body::Property(p)
                                if p.named_only || p.personal == Some(true))
                    });
                if !closed {
                    open.push(name);
                }
            }
        }
    }
    assert_eq!(open, Vec::<&str>::new());
}

/// Every read rule of the base modules reads who asks: the value `reader` of
/// the read rule, not a name spelt the same, which is nothing (F-24).
#[test]
fn every_read_rule_reads_the_reader() {
    let modules = base_modules();
    let mut rules = 0;
    for (name, card) in modules.iter().flat_map(|m| m.cards.iter().flatten()) {
        if let Body::ReadRule(r) = &card.body {
            rules += 1;
            let condition = format!("{:?}", r.condition);
            assert!(condition.contains("Reader"), "{name}: {condition}");
            assert!(!condition.contains("Name(\"reader\")"), "{name}");
        }
    }
    assert!(rules >= 22, "{rules}");
}

/// The standard's `uniti/party` from the module corpus; `None` outside CI
/// where the corpus is not there.
fn party() -> Option<Module> {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("base modules: UNITI_CORPUS not set; linking skipped (run scripts/ci/check.sh)");
        return None;
    };
    let path = std::fs::read_dir(Path::new(&corpus).join("standard/party"))
        .expect("the standard's party module in the corpus")
        .map(|e| e.expect("an entry").path())
        .find(|p| p.extension().is_some_and(|x| x == "json"))
        .expect("uniti/party");
    let text = std::fs::read_to_string(path).expect("party");
    Some(model_store_read::read_text(&text).expect("party").0)
}

#[test]
fn the_base_modules_link_with_the_standards_party() {
    let Some(party) = party() else { return };
    let modules = base_modules();
    let mut store: Vec<&Module> = modules.iter().collect();
    store.push(&party);
    let set = model_store_link::link(&[("uniti-base/approvals", "v1")], &store);
    let findings: Vec<String> = set
        .findings
        .iter()
        .map(|f| format!("{} at {}: {}", f.check, f.path, f.message))
        .collect();
    assert!(findings.is_empty(), "{findings:#?}");
    assert_eq!(set.modules.len(), 4);
    assert!(set.action_kinds.len() >= 20, "{}", set.action_kinds.len());
}

/// The birth package brings every base module and the standard's party, and
/// has no card of its own.
#[test]
fn the_birth_package_holds_them_all() {
    let Some(party) = party() else { return };
    let modules = base_modules();
    let text = std::fs::read_to_string(folder().join(PACKAGE)).expect("the birth package");
    let (package, findings) = model_store_read::read_text(&text).expect("a document");
    assert!(findings.is_empty(), "{findings:?}");
    assert!(model_store_check::complete(&package).is_empty());
    assert_eq!(package.cards.iter().flatten().count(), 0);
    let mut store: Vec<&Module> = modules.iter().collect();
    store.extend([&party, &package]);
    let set = model_store_link::link(&[("uniti-base/birth", "v1")], &store);
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    let every: Vec<&str> = set.modules.keys().map(String::as_str).collect();
    assert_eq!(
        every,
        [
            "uniti-base/approvals",
            "uniti-base/birth",
            "uniti-base/permissions",
            "uniti-base/system",
            "uniti/party"
        ]
    );
}

/// No module gives more people the right to repair any value of any module
/// (F-13, point 9); another right stays open to it (F-9).
#[test]
fn no_module_widens_the_right_to_repair() {
    let Some(party) = party() else { return };
    let modules = base_modules();
    for (right, refused) in [("may_repair", true), ("may_freeze", false)] {
        let text = format!(
            r#"{{"module":"a/shop","version":"v1",
            "forms":{{"module":"1","contribution":"1","formula":"1"}},
            "uses":{{"uniti-base/permissions":"v1","uniti-base/system":"v1","uniti/party":"v1"}},
            "content":{{"cashiers":{{"form":"contribution",
                "to":{{"concept":"Person","property":"{right}"}},
                "formula":{{"op":"value","value":{{"yes_no":true}}}}}}}}}}"#
        );
        let (shop, findings) = model_store_read::read_text(&text).expect("a document");
        assert!(findings.is_empty(), "{findings:?}");
        let mut store: Vec<&Module> = modules.iter().collect();
        store.extend([&party, &shop]);
        let set = model_store_link::link(&[("a/shop", "v1")], &store);
        let checks: Vec<&str> = set.findings.iter().map(|f| f.check).collect();
        let expected: &[&str] = if refused { &["CALC-32"] } else { &[] };
        assert_eq!(checks, expected, "{right}: {:?}", set.findings);
    }
}
