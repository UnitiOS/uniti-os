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
        let refused = k.discard().unwrap_err();
        assert!(matches!(refused.why, Error::NotAnExample(of) if of == kind));
        // It is handed back, still open: nobody else took it meanwhile. It is
        // whole, and goes on.
        assert!(matches!(Kernel::open(&dir), Err(Error::InUse)));
        let mut k = *refused.kernel.unwrap();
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

/// Another kernel stands where the example's stood when it was opened: it is
/// not the one held, and nothing of it is touched.
#[test]
fn a_kernel_put_in_its_place_is_never_discarded() {
    for kind in [Kind::Main, Kind::Example] {
        let (dir, away, other) = (folder("swapped"), folder("away"), folder("other"));
        let k = example(&dir);
        let mut o = Kernel::birth(&other, kind, "+07:00").unwrap();
        o.register(&[
            Property::new("alex/rental/customer_name", false, false),
            Property::new("alex/rental/rental_date", false, false),
        ])
        .unwrap();
        o.add(0, &[action(1), action(2)]).unwrap();
        drop(o);
        fs::rename(&dir, &away).unwrap();
        fs::rename(&other, &dir).unwrap();
        let before = there(&dir);
        let refused = k.discard().unwrap_err();
        assert!(matches!(refused.why, Error::AnotherFolder));
        assert_eq!(there(&dir), before);
        assert_eq!(Kernel::open(&dir).unwrap().last(), 2);
        // The one held is whole where it went; back in its place, it goes.
        fs::rename(&dir, &other).unwrap();
        assert!(matches!(
            refused.kernel.unwrap().discard().unwrap_err().why,
            Error::AnotherFolder
        ));
        fs::rename(&away, &dir).unwrap();
        Kernel::open(&dir).unwrap().discard().unwrap();
        assert!(!dir.exists());
        fs::rename(&other, &dir).unwrap();
        fs::create_dir_all(&away).unwrap();
        for d in [dir, away] {
            fs::remove_dir_all(&d).unwrap();
        }
    }
}

/// Reached through a link, the folder itself could not be removed: refused
/// before anything of it is emptied, and handed back.
#[test]
fn a_folder_reached_through_a_link_is_not_emptied() {
    let (dir, link) = (folder("linked"), folder("link"));
    drop(example(&dir));
    std::os::unix::fs::symlink(&dir, &link).unwrap();
    let k = Kernel::open(&link).unwrap();
    let before = there(&dir);
    let refused = k.discard().unwrap_err();
    assert_eq!(there(&dir), before);
    assert!(matches!(refused.why, Error::AnotherFolder));
    drop(refused);
    Kernel::open(&dir).unwrap().discard().unwrap();
    fs::remove_file(&link).unwrap();
}

/// Swapped after it was looked at: what is reached is still the folder that
/// was opened, not the one its path leads to now.
#[test]
fn a_folder_opened_stays_the_same_one() {
    let (dir, away) = (folder("opened"), folder("opened-away"));
    for (at, text) in [(&away, "other"), (&dir, "its own")] {
        fs::create_dir_all(at.join("journal")).unwrap();
        fs::write(at.join("journal/1"), text).unwrap();
    }
    let opened = crate::discard::Opened::of(&dir).unwrap();
    let between = folder("opened-between");
    fs::rename(&dir, &between).unwrap();
    fs::rename(&away, &dir).unwrap();
    let own = fs::read_to_string(opened.at("journal").join("1")).unwrap();
    assert_eq!(own, "its own");
    fs::remove_dir_all(opened.at("journal")).unwrap();
    assert_eq!(there(&dir), ["journal", "journal/1"]);
    assert!(there(&between).is_empty());
    for d in [dir, between] {
        fs::remove_dir_all(&d).unwrap();
    }
}

/// The file locked is gone from the folder, and another holds the one there
/// now: only one is let in (F-21).
#[test]
fn a_lock_taken_on_a_file_that_is_gone_is_none() {
    let dir = folder("two-in");
    fs::create_dir_all(&dir).unwrap();
    let mut first = None;
    let second = crate::lock_after(&dir, || {
        if first.is_none() {
            fs::remove_file(dir.join("kernel.lock")).unwrap();
            first = Some(crate::lock(&dir).unwrap());
        }
    });
    assert!(matches!(second, Err(Error::InUse)));
    // Gone, and nobody there: it takes the one it makes anew.
    drop(first);
    let mut gone = false;
    let held = crate::lock_after(&dir, || {
        if !std::mem::replace(&mut gone, true) {
            fs::remove_file(dir.join("kernel.lock")).unwrap();
        }
    });
    assert!(held.is_ok() && matches!(crate::lock(&dir), Err(Error::InUse)));
    fs::remove_dir_all(&dir).unwrap();
}

/// Of a kernel whose values are gone: no new one is born over what is left.
#[test]
fn none_is_born_over_the_remains_of_another() {
    for left in [
        "journal/1",
        "rejections/1",
        "attachments/1",
        "values.sqlite-wal",
        "files.sqlite",
        "index.sqlite",
        "rejected.sqlite",
        "chain-broken",
    ] {
        let dir = folder("remains");
        let file = dir.join(left);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "x").unwrap();
        let born = Kernel::birth(&dir, Kind::Example, "+07:00").map(|_| ());
        let refused = matches!(born, Err(Error::Register(crate::Refused::Born)));
        assert!(refused, "{left}: {born:?}");
        assert_eq!(fs::read_to_string(&file).unwrap(), "x");
        fs::remove_dir_all(&dir).unwrap();
    }
    // A birth, or a discarding, cut off leaves no remains: the lock alone,
    // empty folders, a value store told nothing yet.
    let dir = folder("begun");
    fs::create_dir_all(dir.join("journal")).unwrap();
    fs::write(dir.join("kernel.lock"), "").unwrap();
    fs::write(dir.join("values.sqlite"), "").unwrap();
    Kernel::birth(&dir, Kind::Example, "+07:00").unwrap();
    fs::remove_dir_all(&dir).unwrap();
}
