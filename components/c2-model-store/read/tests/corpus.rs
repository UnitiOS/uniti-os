//! Every document of the corpus is read by the form readers with no
//! finding, and written back from the intermediate representation it has
//! the same fingerprint — nothing written is lost (the module text format,
//! guards 3 and 4). The corpus: `tools/corpus/translate.py`, made by
//! `scripts/ci/check.sh` into the folder named by `UNITI_CORPUS`.

use model_store_ir::Body;
use std::path::Path;

#[test]
fn every_document_reads_and_writes_back() {
    let Some(folder) = std::env::var_os("UNITI_CORPUS") else {
        assert!(
            std::env::var_os("CI").is_none(),
            "UNITI_CORPUS is not set: in CI the corpus must be made first"
        );
        eprintln!("corpus: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return;
    };
    let folder = Path::new(&folder);
    let list = std::fs::read_to_string(folder.join("fingerprints.tsv")).expect("the corpus list");
    let mut problems = Vec::new();
    let (mut documents, mut read, mut later) = (0, 0, 0);
    for line in list.lines() {
        let (path, expected) = line.split_once('\t').expect("path, tab, fingerprint");
        let text = std::fs::read_to_string(folder.join(path)).expect("a document");
        let (module, findings) = match model_store_read::read_text(&text) {
            Ok(x) => x,
            Err(e) => {
                problems.push(format!("{path}: {e}"));
                continue;
            }
        };
        documents += 1;
        for f in &findings {
            problems.push(format!("{path}: {} at {}: {}", f.check, f.path, f.message));
        }
        if module.document_fingerprint() != expected {
            problems.push(format!("{path}: written back, the fingerprint differs"));
        }
        for card in module.cards.iter().flat_map(|c| c.values()) {
            match card.body {
                Body::NotYetRead { .. } => later += 1,
                _ => read += 1,
            }
        }
    }
    eprintln!(
        "corpus: {documents} documents; {read} cards read, {later} of forms read in later stages; {} problems",
        problems.len()
    );
    assert!(documents > 0, "the corpus is empty");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
