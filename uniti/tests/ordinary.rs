//! **What is for a trial alone is not in the program as it is released**: the
//! stand-in for an agent, whose client a trial knows (F-75), and the agent that
//! has proposed something already (B-32).

use std::path::Path;
use std::process::Command;

/// Of the stand-in's identifier, of the client of the agent identity makes in
/// a trial, and of the modules tried.
const ALONE: [&str; 3] = [
    "stand-in.example",
    "https://claude.example",
    "demo/trial@v1",
];

fn holds(program: &Path) -> [bool; 3] {
    let program = std::fs::read(program).expect("the program, built");
    ALONE.map(|of| program.windows(of.len()).any(|w| w == of.as_bytes()))
}

#[test]
fn what_a_trial_has_is_in_a_trial_alone() {
    // Looked for where it is first, or not finding it would say nothing.
    let this = Path::new(env!("CARGO_BIN_EXE_uniti"));
    assert_eq!(holds(this), [cfg!(feature = "trial"); 3]);
    // As `scripts/ci/build.sh` builds it: with nothing said of features;
    // beside what is built already, so that little is made anew. The test
    // after this one runs it: the program as it is released.
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).parent();
    let at = at.expect("the folder of what is built");
    let built = Command::new(env!("CARGO"))
        .args(["build", "--locked", "--offline", "--package", "uniti"])
        .arg("--manifest-path")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .arg("--target-dir")
        .arg(at)
        .status();
    assert!(built.expect("cargo").success());
    assert_eq!(holds(&at.join("debug/uniti")), [false; 3]);
}
