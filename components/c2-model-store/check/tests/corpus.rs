//! Every module of the standard in the corpus is judged complete or not
//! exactly as the standard's reference calculator judges it (appendix A
//! §2.8; `complete.tsv` of `tools/corpus/translate.py`).

use std::path::Path;

#[test]
fn complete_as_the_reference_judges() {
    let Some(folder) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("corpus: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return;
    };
    let folder = Path::new(&folder);
    let list = std::fs::read_to_string(folder.join("complete.tsv")).expect("complete.tsv");
    let (mut complete, mut incomplete, mut differ) = (0, 0, Vec::new());
    for line in list.lines() {
        let (path, judged) = line.split_once('\t').expect("path, tab, judgement");
        let text = std::fs::read_to_string(folder.join(path)).expect("a document");
        let (module, _) = model_store_read::read_text(&text).expect("a document");
        let lacks = model_store_check::complete(&module);
        if lacks.is_empty() {
            complete += 1;
        } else {
            incomplete += 1;
        }
        if lacks.is_empty() != (judged == "complete") {
            let first = lacks
                .first()
                .map(|f| format!("{} {}: {}", f.check, f.path, f.message));
            differ.push(format!(
                "{path}: the reference says {judged}; here {first:?}"
            ));
        }
    }
    eprintln!(
        "corpus: {complete} modules complete, {incomplete} not; {} differ from the reference",
        differ.len()
    );
    assert!(complete > 0 && incomplete > 0);
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}
