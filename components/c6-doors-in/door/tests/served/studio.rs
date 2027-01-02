//! The drafts of the organisation's own modules, over HTTP (F-101).

use super::*;

const MODULES: [&str; 3] = ["/api/drafts", "/api/drafts/open", "/api/drafts/step"];

#[test]
fn only_an_administrator_drafts_and_only_by_the_steps_there_are() {
    let Some((sari, _)) = agents::with_sari("studio") else {
        return;
    };
    let begin = r#"{"do": "begin", "label": "Ideas"}"#;
    for path in MODULES {
        let (status, _, _) = browser(sari.to, (path, begin), None, "");
        assert_eq!(status, 401, "{path}");
    }
    let (_, told) = sari.say("/api/drafts/step", begin);
    assert_eq!(at(&told, &["draft", "module"]), "ideas", "{told:?}");
    let wrong = r#"{"do": "sell", "module": "ideas"}"#;
    let unread = (400, "not_readable".to_owned());
    assert_eq!(sari.code("/api/drafts/step", wrong), unread);
    let (_, told) = sari.say("/api/drafts/step", begin);
    assert_eq!(at(&told, &["outcome"]), "not_made", "there is one");
    let none = (404, "closed".to_owned());
    for other in [r#"{"module": "other"}"#, r#"{"module": "../kernel"}"#] {
        assert_eq!(sari.code("/api/drafts/open", other), none);
    }

    // A member is told nothing of them, and a draft is not theirs to install.
    let thing = r#"{"do": "add_thing", "module": "ideas", "label": "Idea"}"#;
    sari.say("/api/drafts/step", thing);
    let budi = budi_too(&sari);
    for (path, body) in MODULES
        .into_iter()
        .zip(["{}", r#"{"module": "ideas"}"#, thing])
    {
        let (_, told) = budi.say(path, body);
        assert_eq!(at(&told, &["outcome"]), "not_made", "{path}");
        assert!(!format!("{told:?}").contains("Idea\""), "{told:?}");
    }
    let shown = || {
        let (_, listed) = sari.say("/modules/list", "{}");
        let Some(Json::List(all)) = listed.get("of") else {
            panic!("no list: {listed:?}");
        };
        let of = all.iter().find(|m| at(m, &["module"]) == "local/ideas");
        let version = at(of.expect("the draft"), &["version"]).to_owned();
        format!(r#"{{"module": "local/ideas", "version": "{version}"}}"#)
    };
    let of = shown();
    assert_eq!(budi.code("/modules/ask", &of), none);
    assert_eq!(sari.say("/modules/ask", &of).0, 200);
    // Changed after the page showed it: another is not asked for in its name.
    sari.say(
        "/api/drafts/step",
        r#"{"do": "add_thing", "module": "ideas", "label": "Vote"}"#,
    );
    let changed = (409, "confirmation_changed".to_owned());
    assert_eq!(sari.code("/modules/ask", &of), changed);
    assert_eq!(sari.say("/modules/ask", &shown()).0, 200);
    let (_, listed) = budi.say("/modules/list", "{}");
    assert!(!format!("{listed:?}").contains("ideas"), "{listed:?}");
}
