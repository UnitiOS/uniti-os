//! Door 1 on a small example: one that asks for the set, and the one that
//! answers calls it in turn — which two crates built on each other could not
//! (B-7). The kernel is a stand-in, as it is to the graph.

use model_store::door_1::{At, SetFingerprint, SetResolver};

/// The order numbers at which a set was installed, and when.
struct Kernel(Vec<(u64, i64, SetFingerprint)>);

/// Stands for the evaluator: built knowing only the question.
fn ask<E>(sets: &dyn SetResolver<Kernel, Error = E>, kernel: &Kernel, at: At) -> Result<String, E> {
    Ok(match sets.set(kernel, at)? {
        Some(set) => format!("computed with {}", &set.as_str()[..10]),
        None => "no model yet".to_owned(),
    })
}

/// Stands for the module lifecycle: answers the question, and calls `ask`.
struct Lifecycle;

impl SetResolver<Kernel> for Lifecycle {
    type Error = &'static str;

    fn set(&self, kernel: &Kernel, at: At) -> Result<Option<SetFingerprint>, Self::Error> {
        if kernel.0.iter().any(|(position, ..)| *position == 0) {
            return Err("an installation without its place");
        }
        let installed = kernel.0.iter().rev().find(|(position, time, _)| match at {
            At::Current => true,
            At::Known(r) => *time <= r,
            At::Position(n) => *position <= n,
        });
        Ok(installed.map(|(.., set)| set.clone()))
    }
}

impl Lifecycle {
    fn run_an_example(&self, kernel: &Kernel, at: At) -> Result<String, &'static str> {
        ask(self, kernel, at)
    }
}

fn set(digit: char) -> SetFingerprint {
    SetFingerprint::parse(&format!("sha256:{}", digit.to_string().repeat(64))).unwrap()
}

#[test]
fn asked_from_below_and_answered_from_above() {
    let kernel = Kernel(vec![(1, 100, set('a')), (7, 200, set('b'))]);
    for (at, answer) in [
        (At::Current, "computed with sha256:bbb"),
        (At::Known(199), "computed with sha256:aaa"),
        (At::Position(6), "computed with sha256:aaa"),
        (At::Position(7), "computed with sha256:bbb"),
        (At::Known(99), "no model yet"),
    ] {
        assert_eq!(
            Lifecycle.run_an_example(&kernel, at).unwrap(),
            answer,
            "{at:?}"
        );
    }
}

#[test]
fn a_kernel_that_cannot_be_read_is_never_one_with_no_set() {
    assert!(
        Lifecycle
            .run_an_example(&Kernel(vec![(0, 1, set('a'))]), At::Current)
            .is_err()
    );
}

#[test]
fn a_fingerprint_is_written_one_way() {
    assert!(SetFingerprint::parse("sha256:AB").is_none());
    assert!(SetFingerprint::parse(&format!("sha256:{}", "A".repeat(64))).is_none());
    assert!(SetFingerprint::parse(&"a".repeat(64)).is_none());
}
