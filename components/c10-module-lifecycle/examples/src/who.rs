//! **No kind of the samples is refused to anyone by who they are alone**, as
//! the write gate tells it before anything is sent (its door 4; F-96, 4): of
//! their rules, those that read the action look at what is sent too, or at
//! who a person is only where the action has a task. So nothing is named for
//! any of their calls, the one recorded and the one refused.

use std::path::Path;

use model_store::door_42::examples;
use model_store::{door_44, start};
use shared::json::{Json, read};
use write_gate::door_1::Content;

use crate::run::ready;
use crate::{Made, Names};

#[test]
fn nothing_is_named_for_a_call_of_the_samples() {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("who: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return;
    };
    let at = std::env::temp_dir().join(format!("uniti-who-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let mut asked = 0;
    let groups = std::fs::read_dir(Path::new(&corpus).join("system")).expect("the samples");
    let groups = groups.map(|g| g.expect("a folder").path());
    for (n, group) in groups.filter(|g| g.is_dir()).enumerate() {
        let files = std::fs::read_dir(group).expect("a folder");
        let files = files.map(|f| f.expect("a file").path());
        let text = |p| std::fs::read_to_string(p).expect("a document");
        let documents: Vec<String> = files.map(text).collect();
        let graph = start::open(&at.join(format!("models-{n}"))).expect("a store");
        for text in &documents {
            let json = read(text).expect("a document");
            let part = |name| json.get(name).and_then(Json::as_text).expect("written");
            let of = (part("module"), part("version"));
            // The document asked of is the last, and so the one taken.
            let others = documents.iter().filter(|d| *d != text);
            let drafts: Vec<&str> = others.chain([text]).map(String::as_str).collect();
            let compiled = door_44::compile(&graph, &[of], &drafts).expect("compiled");
            let found = examples(&graph, &compiled.set, of.0).expect("the examples");
            for (address, e) in &found {
                let Some(e) = e.as_ref().ok().filter(|e| e.call.is_some()) else {
                    continue;
                };
                let names = Names::of(e).expect("identifiers");
                let folder = at.join(format!("kernel-{asked}"));
                let made = Made::born(&graph, &compiled.set, (&folder, &e.zone));
                let mut made = made.expect("born");
                let (_, (when, by, sent)) = ready((&graph, &compiled.set), (e, &names), &mut made);
                let Content::Call(call) = &sent.content else {
                    panic!("{address}: no call")
                };
                let named = made.may_not(&graph, when, &sent.actor);
                assert!(
                    named.is_empty(),
                    "{address}, {}: {named:?} {by:?}",
                    call.kind
                );
                asked += 1;
                made.discard().expect("discarded");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&at);
    assert!(asked > 30, "{asked}");
}
