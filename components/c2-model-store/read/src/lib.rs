//! C2 — Model store: **the form readers** — stage 1 of the one compiler
//! ([C2 — for building](../../../../docs/guide/components/c2-model-store.md#the-compiler-inside),
//! D-64, D-370).
//!
//! A module document of form version 1 read into the intermediate
//! representation ([the module text format](../../../../specification/spec/3-components/c2-model-store/12-module-text-format.md),
//! v1.0.6). Every finding of its writing is reported at once, as data, each
//! with its check (`formula.3`) or the standard's rule ID (`ADDRESS-2`);
//! reading never stops at the first. Well formed is not complete
//! (principle 7): what is missing is the compiler's checks to find.
//!
//! **Old readers are never edited**: a new form version gets a reader of
//! its own, which reads into the same, grown, representation.

mod cards;
mod ctx;
mod formula;
mod system;
mod written;

use ctx::Ctx;
use model_store_ir::{Applies, Json, Module};
pub use model_store_text::{Finding, ReadError};
use std::collections::BTreeSet;

/// Reads the text of a document: the checks of the whole document, then
/// its forms.
pub fn read_text(text: &str) -> Result<(Module, Vec<Finding>), ReadError> {
    let doc = model_store_text::read_document(text)?;
    let (module, findings) = read(&doc.json);
    let mut all = doc.findings;
    all.extend(findings);
    Ok((module, all))
}

/// Reads a document already read as JSON.
pub fn read(doc: &Json) -> (Module, Vec<Finding>) {
    let mut c = Ctx::default();
    let mut m = Module {
        fingerprint: Some(model_store_text::fingerprint(doc)),
        ..Module::default()
    };
    let Some(p) = c.object(
        doc,
        &[
            "module",
            "version",
            "forms",
            "uses",
            "content",
            "applies_to",
        ],
        &["module", "version"],
    ) else {
        return (m, c.findings);
    };
    m.address = p.read(&mut c, "module", |c, v| {
        c.text_as(
            v,
            "NOTATION-16",
            written::module_address,
            "a module's address",
        )
    });
    m.version = p.read(&mut c, "version", |c, v| {
        c.text_as(
            v,
            "NOTATION-16",
            written::version,
            "a version without spaces",
        )
    });
    m.forms = p
        .read(&mut c, "forms", |c, v| c.map(v, |c, _, v| c.text(v)))
        .unwrap_or_default();
    let own = m.address.clone();
    m.uses = p.read(&mut c, "uses", |c, v| {
        c.map(v, |c, k, v| {
            if !written::module_address(k) {
                c.bad(
                    "NOTATION-16",
                    format!("not written as a module's address: {k:?}"),
                );
            }
            if own.as_deref() == Some(k) {
                c.bad("module.6", "a module never uses itself, in any version");
            }
            c.text_as(
                v,
                "NOTATION-16",
                written::version,
                "a version without spaces",
            )
        })
    });
    m.cards = p.read(&mut c, "content", |c, v| {
        c.map(v, |c, _, card| cards::card(c, card))
    });
    m.applies_to = p.read(&mut c, "applies_to", |c, v| {
        c.map(v, |c, concept, props| {
            if !written::name(concept) {
                c.bad("formula.1", format!("not written as a name: {concept:?}"));
            }
            c.map(props, |c, prop, a| {
                if !written::name(prop) {
                    c.bad("formula.1", format!("not written as a name: {prop:?}"));
                }
                let q = c.object(a, &["required", "title"], &[])?;
                let title = q.flag(c, "title");
                if title {
                    c.used.insert("title");
                }
                Some(Applies {
                    required: q.flag(c, "required"),
                    title,
                })
            })
        })
    });
    if let Some(content) = doc.get("content") {
        c.at("content", |c| letters(c, content));
    }
    forms_stated(&mut c, &m);
    (m, c.findings)
}

/// ADDRESS-2: the letters of a name, by the kind of its card — of a card of
/// the system's, only those an address takes; ADDRESS-3: a name is used once
/// in a module, cards and the choices of its lists alike; NOTATION-10: the
/// name of a rule is no word of the notation.
fn letters(c: &mut Ctx, content: &Json) {
    let Some(cards) = content.as_object() else {
        return;
    };
    let mut names: BTreeSet<&str> = cards.iter().map(|(k, _)| k.as_str()).collect();
    for (name, card) in cards {
        let form = card.get("form").and_then(Json::as_text).unwrap_or("");
        let ok: fn(&str) -> bool = match form {
            "concept" | "choice_list" => written::capital,
            "property" | "choice" | "computed" | "helper" | "constraint" | "contribution"
            | "example" => written::small_name,
            _ => written::card_name,
        };
        let a_rule = matches!(form, "computed" | "helper" | "constraint" | "contribution");
        if a_rule && written::keyword(name) {
            c.at(name.clone(), |c| {
                c.bad(
                    "NOTATION-10",
                    format!("{name:?} is a word of the notation, never the name of a rule"),
                )
            });
        }
        if !ok(name) {
            c.at(name.clone(), |c| {
                c.bad(
                    "ADDRESS-2",
                    format!("the name {name:?} breaks the letters of its kind"),
                )
            });
        }
        if form != "choice_list" {
            continue;
        }
        let code = card.get("kind").and_then(Json::as_text) == Some("code");
        let Some(Json::List(choices)) = card.get("choices") else {
            continue;
        };
        for (n, choice) in choices.iter().enumerate() {
            let Some(choice) = choice.as_text() else {
                continue;
            };
            let path = format!("{name}.choices.{n}");
            let fits = if code {
                written::code(choice)
            } else {
                written::small_name(choice)
            };
            if !fits {
                c.at(path.clone(), |c| {
                    c.bad(
                        "ADDRESS-2",
                        format!("the choice {choice:?} breaks the letters of its kind"),
                    )
                });
            }
            if !names.insert(choice) {
                c.at(path, |c| {
                    c.bad(
                        "ADDRESS-3",
                        format!("the name {choice:?} is used twice in the module"),
                    )
                });
            }
        }
    }
}

/// The forms of the extensions of the rule language.
const EXTENSIONS: &[&str] = &[
    "iterate",
    "text_operations",
    "functions",
    "order_and_filter",
];

/// A form used is a form stated (`module.3`); an operation of an extension
/// only where its form is stated (`extension.1`). The forms of cards are
/// checked with the whole document.
fn forms_stated(c: &mut Ctx, m: &Module) {
    let used: Vec<&'static str> = c.used.iter().copied().collect();
    for form in used {
        if m.forms.contains_key(form) {
            continue;
        }
        let check = if EXTENSIONS.contains(&form) {
            "extension.1"
        } else {
            "module.3"
        };
        c.at("forms", |c| {
            c.bad(check, format!("the form {form:?} is used and not stated"))
        });
    }
}
