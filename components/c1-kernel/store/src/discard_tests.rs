//! Discarding a kernel (door 9): an example's only, and nothing but what is
//! the kernel's own.

use std::fs;

use crate::tests::{action, born, folder};
use crate::{Error, Kernel, Kind, Property};

/// The names of everything there, by their paths under the folder.
fn there(dir: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_owned()];
    while let Some(at) = todo.pop() {
        for entry in fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            out.push(path.strip_prefix(dir).unwrap().display().to_string());
            if path.is_dir() {
                todo.push(path);
            }
        }
    }
    out.sort();
    out
}

#[test]
fn a_main_or_a_test_kernel_is_never_discarded() {
    for kind in [Kind::Main, Kind::Test] {
        let dir = folder("never");
        let mut k = Kernel::birth(&dir, kind, "+07:00").unwrap();
        k.register(&[
            Property::new("alex/rental/customer_name", false, false),
            Property::new("alex/rental/rental_date", false, false),
        ])
        .unwrap();
        k.add(0, &[action(1), action(2)]).unwrap();
        assert!(matches!(k.discard(), Err(Error::NotAnExample(of)) if of == kind));
        // It is whole, and goes on.
        let mut k = Kernel::open(&dir).unwrap();
        assert_eq!((k.last(), k.state().kind), (2, kind));
        assert_eq!(k.changes(1, 9).unwrap(), [(1, action(1)), (2, action(2))]);
        assert_eq!(k.add(2, &[action(3)]), Ok(3));
        drop(k);
        fs::remove_dir_all(&dir).unwrap();
    }
}

/// Refused with nothing touched: not a file less, though it is empty.
#[test]
fn a_refusal_touches_nothing() {
    let dir = folder("untouched");
    drop(born(&dir));
    let before = there(&dir);
    assert!(Kernel::open(&dir).unwrap().discard().is_err());
    assert_eq!(there(&dir), before);
    fs::remove_dir_all(&dir).unwrap();
}

fn example(dir: &std::path::Path) -> Kernel {
    let mut k = Kernel::birth(dir, Kind::Example, "+07:00").unwrap();
    k.register(&[
        Property::new("alex/rental/customer_name", false, false),
        Property::new("alex/rental/rental_date", false, false),
    ])
    .unwrap();
    k.add(0, &[action(1)]).unwrap();
    k
}

#[test]
fn an_example_kernel_leaves_nothing() {
    let dir = folder("discarded");
    let k = example(&dir);
    k.discard().unwrap();
    assert!(!dir.exists());
    assert!(matches!(Kernel::open(&dir), Err(Error::NotBorn)));
    // Its place is free for the next.
    example(&dir).discard().unwrap();
    assert!(!dir.exists());
}

/// Its folder may hold what another put there.
#[test]
fn what_is_not_the_kernels_stays() {
    let dir = folder("beside");
    let k = example(&dir);
    fs::write(dir.join("notes.txt"), "mine").unwrap();
    k.discard().unwrap();
    assert_eq!(there(&dir), ["notes.txt"]);
    fs::remove_dir_all(&dir).unwrap();
}

/// Cut off half way, what is left is still an example's, and is discarded.
#[test]
fn a_discarding_cut_off_is_done_again() {
    let dir = folder("half");
    drop(example(&dir));
    fs::remove_dir_all(dir.join("journal")).unwrap();
    fs::remove_file(dir.join("index.sqlite")).unwrap();
    let k = Kernel::open(&dir).unwrap();
    assert_eq!(k.state().kind, Kind::Example);
    k.discard().unwrap();
    assert!(!dir.exists());
}
