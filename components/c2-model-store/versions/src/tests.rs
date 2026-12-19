use super::*;

fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("uniti-versions-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    path
}

fn document(module: &str, version: &str, uses: &str, label: &str) -> String {
    format!(
        r#"{{"module":"{module}","version":"{version}","forms":{{"module":"1","concept":"1"}},"uses":{{{uses}}},
        "content":{{"Thing":{{"form":"concept","label":{{"en":"{label}"}},"definition":{{"en":"a thing"}},
        "includes":{{"en":["a thing"]}},"excludes":{{"en":["no thing"]}}}}}}}}"#
    )
}

#[test]
fn a_version_is_kept_and_never_another_in_its_place() {
    let at = folder("kept");
    let store = Versions::open(&at).expect("a store");
    let text = document("a/b", "v1", "", "Thing");
    store.store(&text).expect("stored");
    store.store(&text).expect("the same again");
    let other = store.store(&document("a/b", "v1", "", "Other"));
    assert!(matches!(other, Err(Error::Exists(v)) if v == "a/b@v1"));
    let set = store.compile(&[("a/b", "v1")], &[]).expect("a set").0;
    drop(store);
    let again = Versions::open(&at).expect("the store again");
    assert!(matches!(
        again.compiled(&set.set.fingerprint),
        Err(Error::UnknownSet(_))
    ));
    let same = again
        .compile(&[("a/b", "v1")], &[])
        .expect("the set again")
        .0;
    assert_eq!(same.set.fingerprint, set.set.fingerprint);
    assert_eq!(same.plans, set.plans);
    let _ = fs::remove_dir_all(&at);
}

#[test]
fn what_is_not_whole_is_not_stored() {
    let at = folder("whole");
    let store = Versions::open(&at).expect("a store");
    let used = store.store(&document("a/b", "v1", r#""c/d":"v2""#, "Thing"));
    assert!(matches!(used, Err(Error::Missing(v)) if v == "c/d@v2"));
    let half = r#"{"module":"a/b","version":"v1","forms":{"module":"1","concept":"1"},"content":{"Thing":{"form":"concept"}}}"#;
    assert!(matches!(store.store(half), Err(Error::Findings(_))));
    assert!(matches!(store.store("{"), Err(Error::NotADocument(_))));
    assert!(matches!(
        store.compile(&[("a/b", "v1")], &[]),
        Err(Error::Missing(_))
    ));
    assert_eq!(fs::read_dir(&at).expect("the folder").count(), 0);
    let _ = fs::remove_dir_all(&at);
}

#[test]
fn a_file_changed_is_found_at_the_start() {
    let at = folder("changed");
    let store = Versions::open(&at).expect("a store");
    store
        .store(&document("a/b", "v1", "", "Thing"))
        .expect("stored");
    let file = fs::read_dir(&at).expect("the folder").next();
    let file = file.expect("a file").expect("a file").path();
    let text = fs::read_to_string(&file).expect("the document");
    fs::write(&file, text.replace("Thing", "Thong")).expect("changed");
    assert!(matches!(Versions::open(&at), Err(Error::Damaged(p)) if p == file));
    // One cut off while it was written was never confirmed.
    fs::write(&file, text).expect("as it was");
    fs::write(file.with_extension("tmp"), "{").expect("half");
    assert!(Versions::open(&at).is_ok());
    assert_eq!(fs::read_dir(&at).expect("the folder").count(), 1);
    let _ = fs::remove_dir_all(&at);
}

#[test]
fn a_draft_compiles_with_its_holes_told_and_is_not_stored() {
    let at = folder("draft");
    let store = Versions::open(&at).expect("a store");
    store
        .store(&document("a/b", "v1", "", "Thing"))
        .expect("stored");
    let half = r#"{"module":"c/d","version":"draft","forms":{"module":"1","concept":"1"},"uses":{"a/b":"v1"},
        "content":{"Other":{"form":"concept","parent":"Thing"}}}"#;
    let (set, holes) = store.compile(&[("c/d", "draft")], &[half]).expect("a set");
    assert!(!holes.is_empty() && set.set.findings.is_empty());
    assert!(set.plans.is_a("c/d/Other", "a/b/Thing"));
    assert!(store.compiled(&set.set.fingerprint).is_ok());
    assert_eq!(fs::read_dir(&at).expect("the folder").count(), 1);
    let _ = fs::remove_dir_all(&at);
}
