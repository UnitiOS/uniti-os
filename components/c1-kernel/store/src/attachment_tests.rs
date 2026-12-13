//! Door 7 on a kernel on disk: a prescription's photo uploaded before its
//! action, then named by it; an orphan removed after its waiting time.

use std::io::Read;

use kernel_form::{Fingerprint, KernelError};

use crate::AddError;
use crate::tests::{action, born, folder, id};

const HOUR: i64 = 3600;

#[test]
fn a_file_uploaded_then_named_by_an_action_is_kept_with_its_holder() {
    let dir = folder("attached");
    let mut k = born(&dir);
    let photo = k.store_file(&b"prescription photo"[..], &id(1), 0).unwrap();
    assert!(k.held_for(&photo, &id(1), 23 * HOUR).unwrap());
    assert!(
        !k.held_for(&photo, &id(2), HOUR).unwrap(),
        "not its uploader"
    );
    let mut a = action(1);
    a.attachments = vec![photo.clone()];
    k.add(0, &[a.clone()]).unwrap();
    let holders = k.file_holders(&photo).unwrap();
    assert_eq!(holders, vec![(1, a)]);
    // Long after the waiting time, a file an action names stays.
    assert!(k.remove_orphans(30 * 24 * HOUR).unwrap().is_empty());
    let mut text = String::new();
    k.fetch_file(&photo)
        .unwrap()
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert_eq!(text, "prescription photo");
    // Opened again, the holders are known still.
    drop(k);
    let k = crate::Kernel::open(&dir).unwrap();
    assert_eq!(k.file_holders(&photo).unwrap().len(), 1);
}

#[test]
fn an_orphan_is_removed_after_its_waiting_time() {
    let mut k = born(&folder("orphan"));
    let photo = k.store_file(&b"never attached"[..], &id(1), 0).unwrap();
    assert!(k.remove_orphans(24 * HOUR).unwrap().is_empty());
    assert_eq!(
        k.remove_orphans(24 * HOUR + 1).unwrap(),
        std::slice::from_ref(&photo)
    );
    assert!(k.fetch_file(&photo).unwrap().is_none());
}

#[test]
fn an_action_naming_a_file_not_in_the_store_is_refused() {
    let mut k = born(&folder("missing"));
    let mut a = action(1);
    a.attachments = vec![Fingerprint::parse(&shared::canonical::sha256(b"nothing")).unwrap()];
    assert!(matches!(
        k.add(0, &[a]),
        Err(AddError::Refused(KernelError::Form { rule: "form", .. }))
    ));
    assert_eq!(k.last(), 0);
}
