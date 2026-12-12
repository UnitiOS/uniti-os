//! Every module of the corpus is linked as the root of its own set — the
//! module and everything it uses (`form/08` §2.6: an example runs with the
//! module set of its version) — from the modules of its case and the
//! standard's content, as the standard's reference calculator reads them.

use model_store_ir::Module;
use std::collections::BTreeMap;
use std::path::Path;

const LIBRARY: &[&str] = &[
    "calc",
    "card-templates",
    "code-lists",
    "item",
    "party",
    "payment",
];

#[test]
fn every_module_links() {
    let Some(folder) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("corpus: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return;
    };
    let folder = Path::new(&folder);
    let list = std::fs::read_to_string(folder.join("fingerprints.tsv")).expect("the corpus list");
    // The modules of each case, by its folder.
    let mut cases: BTreeMap<String, Vec<Module>> = BTreeMap::new();
    for line in list.lines() {
        let path = line.split('\t').next().unwrap_or("");
        let text = std::fs::read_to_string(folder.join(path)).expect("a document");
        let (module, _) = model_store_read::read_text(&text).expect("a document");
        let case = path
            .rsplit_once('/')
            .map(|(f, _)| f)
            .unwrap_or("")
            .to_string();
        cases.entry(case).or_default().push(module);
    }
    let library: Vec<&Module> = LIBRARY
        .iter()
        .flat_map(|l| cases.get(&format!("standard/{l}")).into_iter().flatten())
        .collect();
    let (mut sets, mut problems) = (0, Vec::new());
    let (mut concepts, mut properties, mut lists, mut kinds, mut rules) = (0, 0, 0, 0, 0);
    for (case, modules) in &cases {
        let mut store: Vec<&Module> = modules.iter().collect();
        if case.starts_with("standard/") {
            store.extend(library.iter().copied().filter(|m| !modules.contains(m)));
        }
        for m in modules {
            let root = (
                m.address.as_deref().unwrap_or(""),
                m.version.as_deref().unwrap_or(""),
            );
            let set = model_store_link::link(&[root], &store);
            sets += 1;
            concepts += set.concepts.len();
            properties += set.properties.len();
            lists += set.choice_lists.len();
            kinds += set.action_kinds.len();
            rules += set.read_rules.len();
            for f in &set.findings {
                problems.push(format!("{case}: {} at {}: {}", f.check, f.path, f.message));
            }
        }
    }
    problems.sort();
    problems.dedup();
    eprintln!(
        "corpus: {sets} sets linked — {concepts} concepts, {properties} properties, {lists} choice lists, {kinds} kinds of action, {rules} read rules in all; {} findings",
        problems.len()
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
