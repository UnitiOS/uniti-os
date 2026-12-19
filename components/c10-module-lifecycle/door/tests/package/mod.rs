//! The birth package as it is shipped; shared by the tests
//! of the birth and of the stories.

use std::path::{Path, PathBuf};

use kernel::Value;
use model_store::ModelStore;
use module_lifecycle::start;

pub fn folder(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("uniti-born-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    at
}

/// The birth package, with the standard's `uniti/party` from the corpus;
/// `None` outside CI where the corpus is not there.
pub fn package() -> Option<Vec<String>> {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("born: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return None;
    };
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content/uniti-base");
    let read = |folder: &Path| -> Vec<String> {
        let files = std::fs::read_dir(folder).expect("a folder");
        let files = files.map(|f| f.expect("a file").path());
        let json = files.filter(|p| p.extension().is_some_and(|x| x == "json"));
        json.map(|p| std::fs::read_to_string(p).expect("a document"))
            .collect()
    };
    let mut out = read(&base);
    out.extend(read(&Path::new(&corpus).join("standard/party")));
    Some(out)
}

pub fn store(at: &Path, package: &[String]) -> ModelStore {
    let graph = model_store::start::open(&at.join("models")).expect("a store");
    let documents: Vec<&str> = package.iter().map(String::as_str).collect();
    start::bring_in(&graph, &documents).expect("the birth package stored");
    graph
}

pub fn text(s: &str) -> Value {
    Value::Text {
        text: s.into(),
        lang: None,
    }
}
