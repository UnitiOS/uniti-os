//! What the page of the modules asks and is told (F-98).

use identity::door_12::Module;
use shared::json::Json;

use crate::Refusal;
use crate::login::{object, text, texts};

/// A module and its version, as the page showed them.
pub fn wanted(body: &[u8]) -> Result<(String, String), Refusal> {
    texts(body, ["module", "version"]).map(|[module, version]| (module, version))
}

pub fn modules(all: &[Module]) -> (u16, Json) {
    let one = |m: &Module| {
        let acts = m.acts.iter().map(|a| text(a)).collect();
        let mut of = vec![
            ("module", text(&m.module)),
            ("version", text(&m.version)),
            ("acts", Json::List(acts)),
        ];
        if let Some(drafted) = &m.draft {
            let thing = |(label, values): &(String, Vec<String>)| {
                let values = values.iter().map(|v| text(v)).collect();
                object(vec![("label", text(label)), ("values", Json::List(values))])
            };
            of.push(("name", text(&drafted.label)));
            of.push((
                "holds",
                Json::List(drafted.things.iter().map(thing).collect()),
            ));
        }
        of.extend(m.installed.as_ref().map(|v| ("installed", text(v))));
        object(of)
    };
    let all = Json::List(all.iter().map(one).collect());
    (200, object(vec![("outcome", text("modules")), ("of", all)]))
}

pub fn installed() -> (u16, Json) {
    (200, object(vec![("outcome", text("installed"))]))
}

/// Why it is not installed, in a sentence.
pub fn not_installed(why: &str) -> (u16, Json) {
    let of = vec![("outcome", text("not_installed")), ("why", text(why))];
    (200, object(of))
}
