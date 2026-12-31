//! **What is for a trial alone is not in identity as a release has it**: the
//! founding of a trial, the founder's link once more, and an agent let in on
//! the founder's word (door 13). As `uniti/tests/ordinary.rs`, of the library
//! a release will link.

use std::path::Path;
use std::process::Command;

/// Of each library, what a trial alone has: a name of a door, or a text.
const ALONE: [(&str, &str); 3] = [
    ("identity", "invite_again"),
    ("identity", "example_correcting"),
    ("identity_people", "https://claude.example"),
];

/// The libraries built with these features, and whether each holds its own.
fn holds(features: &[&str]) -> [bool; 3] {
    // Beside what is built already: of these alone something is made anew.
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent();
    let built = Command::new(env!("CARGO"))
        .args(["build", "--locked", "--offline", "--package", "identity"])
        .args(["--message-format", "json"])
        .args(features)
        .arg("--manifest-path")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .arg("--target-dir")
        .arg(target.expect("the folder of what is built"))
        .stderr(std::process::Stdio::inherit())
        .output()
        .expect("cargo");
    assert!(built.status.success());
    let told = String::from_utf8(built.stdout).expect("text");
    let of = |line| serde_json::from_str::<serde_json::Value>(line).expect("a message");
    let all: Vec<serde_json::Value> = told.lines().map(of).collect();
    ALONE.map(|(library, own)| {
        let is = |m: &&serde_json::Value| {
            m["reason"] == "compiler-artifact" && m["target"]["name"] == library
        };
        let files = all.iter().find(is).expect("it is built")["filenames"].as_array();
        let files = files.expect("its files").iter().filter_map(|f| f.as_str());
        let mut read = files.map(|f| std::fs::read(f).expect("a file"));
        read.any(|file| file.windows(own.len()).any(|w| w == own.as_bytes()))
    })
}

#[test]
fn what_a_trial_has_is_in_a_trial_alone() {
    // Looked for where it is first, or not finding it would say nothing.
    assert_eq!(holds(&["--features", "trial"]), [true; 3]);
    assert_eq!(holds(&[]), [false; 3]);
}
