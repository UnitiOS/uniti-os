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

/// D-366: drafts are never stored, and no version is left out.
#[test]
fn a_version_follows_the_one_before_it() {
    let at = folder("number");
    let store = Versions::open(&at).expect("a store");
    for version in ["draft", "v0", "v01", "v2"] {
        let of = store.store(&document("a/b", version, "", "Thing"));
        assert!(
            matches!(of, Err(Error::Number(next, is)) if next == "a/b@v1" && is == version),
            "{version}"
        );
    }
    for version in ["v1", "v2"] {
        store
            .store(&document("a/b", version, "", "Thing"))
            .expect(version);
    }
    let far = store.store(&document("a/b", "v7", "", "Thing"));
    assert!(matches!(far, Err(Error::Number(next, _)) if next == "a/b@v3"));
    let _ = fs::remove_dir_all(&at);
}

/// A set that does not compile whole is never read from.
#[test]
fn a_set_with_findings_is_not_used() {
    let at = folder("findings");
    let store = Versions::open(&at).expect("a store");
    let text = document("a/b", "v1", "", "Thing").replace(
        r#""content":{"#,
        r#""content":{"rule":{"form":"constraint","concept":"Nothing","condition":{"op":"value","value":{"yes_no":true}}},"#,
    );
    let set = store.compile(&[("a/b", "v1")], &[&text]).expect("a set").0;
    assert!(!set.set.findings.is_empty());
    let used = store.compiled(&set.set.fingerprint);
    assert!(matches!(used, Err(Error::Findings(_))));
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

/// A card left out because it could not be read is no hole of words alone.
#[test]
fn a_draft_not_wholly_read_is_not_used() {
    let at = folder("unread");
    let store = Versions::open(&at).expect("a store");
    let text = document("a/b", "draft", "", "Thing").replace(
        r#""content":{"#,
        r#""content":{"rule":{"form":"constraint","concept":"Thing","condition":{"op":"nonsense"}},"#,
    );
    let (set, holes) = store.compile(&[("a/b", "draft")], &[&text]).expect("a set");
    assert!(!holes.is_empty());
    let used = store.compiled(&set.set.fingerprint);
    assert!(matches!(used, Err(Error::Findings(_))));
    // Another set, where that draft is not, is used.
    let whole = document("c/d", "draft", "", "Other");
    let (set, _) = store
        .compile(&[("c/d", "draft")], &[&text, &whole])
        .expect("a set");
    assert!(store.compiled(&set.set.fingerprint).is_ok());
    // Nor does it stay with the whole one that takes its place.
    let whole = document("a/b", "draft", "", "Thing");
    let (set, _) = store
        .compile(&[("a/b", "draft")], &[&text, &whole])
        .expect("a set");
    assert!(store.compiled(&set.set.fingerprint).is_ok());
    let _ = fs::remove_dir_all(&at);
}

#[test]
fn a_version_missing_is_found_at_the_start() {
    for (lost, label) in [("a/b@v1", "One"), ("a/b@v2", "Two")] {
        let at = folder("missing");
        let store = Versions::open(&at).expect("a store");
        let keep = |text: &str| store.store(text).expect("stored");
        keep(&document("a/b", "v1", "", "One"));
        keep(&document("a/b", "v2", "", "Two"));
        // `v2` is used, and the last; `v1` is neither.
        keep(&document("c/d", "v1", r#""a/b":"v2""#, "User"));
        drop(store);
        for entry in fs::read_dir(&at).expect("the folder") {
            let path = entry.expect("a file").path();
            let text = fs::read_to_string(&path).expect("a document");
            if text.contains(&format!(r#"{{"en":"{label}"}}"#)) {
                fs::remove_file(path).expect("lost");
            }
        }
        let found = Versions::open(&at);
        assert!(matches!(found, Err(Error::Missing(v)) if v == lost));
        let _ = fs::remove_dir_all(&at);
    }
}

/// The disk could not say that it holds it: an error, and not there.
#[cfg(unix)]
#[test]
fn what_the_disk_did_not_confirm_is_not_stored() {
    use std::os::unix::fs::PermissionsExt;
    let at = folder("sync");
    let store = Versions::open(&at).expect("a store");
    let allow = |mode| fs::set_permissions(&at, fs::Permissions::from_mode(mode));
    // A folder written to, and not read: its names cannot be synced.
    allow(0o300).expect("closed");
    // One who may read everything cannot try this.
    let tried = File::open(&at).is_err();
    let text = document("a/b", "v1", "", "Thing");
    let stored = store.store(&text);
    allow(0o700).expect("open again");
    if tried {
        assert!(matches!(stored, Err(Error::Disk(_))), "{stored:?}");
        assert_eq!(fs::read_dir(&at).expect("the folder").count(), 0);
        let known = store.compile(&[("a/b", "v1")], &[]);
        assert!(matches!(known, Err(Error::Missing(_))));
        store.store(&text).expect("stored at last");
    }
    let _ = fs::remove_dir_all(&at);
}
