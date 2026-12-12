//! Every document of the corpus is read, passes the checks of the whole
//! document, and has the fingerprint the reference tool gives (the module
//! text format, guards 3 and 4; "One writing, and the fingerprint").
//!
//! The corpus is made by `tools/corpus/translate.py` — the standard's
//! conformance cases and content through the translator, and the system's
//! samples — into the folder named by `UNITI_CORPUS`. `scripts/ci/check.sh`
//! makes it before the tests; in CI a missing corpus fails.

use model_store_text::{Json, canonical, read_document};
use std::path::Path;

#[test]
fn every_document_of_the_corpus() {
    let Some(folder) = std::env::var_os("UNITI_CORPUS") else {
        assert!(
            std::env::var_os("CI").is_none(),
            "UNITI_CORPUS is not set: in CI the corpus must be made first"
        );
        eprintln!("corpus: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return;
    };
    let folder = Path::new(&folder);
    let list = std::fs::read_to_string(folder.join("fingerprints.tsv"))
        .expect("fingerprints.tsv of the corpus");
    let mut problems = Vec::new();
    let (mut standard, mut system) = (0, 0);
    for line in list.lines() {
        let (path, expected) = line.split_once('\t').expect("path, tab, fingerprint");
        let text = std::fs::read_to_string(folder.join(path)).expect("a document of the corpus");
        let doc = match read_document(&text) {
            Ok(doc) => doc,
            Err(e) => {
                problems.push(format!("{path}: not a document: {e}"));
                continue;
            }
        };
        for f in &doc.findings {
            problems.push(format!("{path}: {} at {}: {}", f.check, f.path, f.message));
        }
        if doc.fingerprint() != expected {
            problems.push(format!(
                "{path}: fingerprint differs from the reference tool's"
            ));
        }
        // One writing: the canonical form read again gives the same document.
        let again = String::from_utf8(canonical(&doc.json)).expect("UTF-8");
        let again: Json = model_store_text::json::read(&again).expect("canonical form reads");
        if canonical(&again) != canonical(&doc.json) {
            problems.push(format!(
                "{path}: the canonical form does not read back the same"
            ));
        }
        if path.starts_with("standard/") {
            standard += 1;
        } else {
            system += 1;
        }
    }
    eprintln!(
        "corpus: {standard} documents of the standard, {system} of the system's samples; {} problems",
        problems.len()
    );
    assert!(standard > 0 && system > 0, "the corpus is empty");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
