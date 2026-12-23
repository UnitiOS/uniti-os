//! The module document: its head, and the checks of the format that hold for
//! the whole document (the module text format, "The document", "The checks
//! of the format": `module.1`, `module.3`, `module.4`).
//!
//! Well formed is not complete (principle 7): a half-done draft passes these
//! checks. Every finding is reported at once, as data, never stopping at the
//! first (the graph's shape, "Compiler").

use crate::json::{Json, ReadError, read};
use unicode_normalization::is_nfc;

/// The forms of version 1, the standard's and the system's ("The document";
/// "The sources of the form versions").
pub const FORMS_V1: &[&str] = &[
    // The standard's.
    "module",
    "concept",
    "property",
    "choice_list",
    "choice",
    "applies_to",
    "computed",
    "helper",
    "constraint",
    "contribution",
    "example",
    "formula",
    // The system's.
    "setting",
    "action_kind",
    "reaction",
    "outgoing_mapping",
    "incoming_mapping",
    "read_rule",
    "change_rule",
    "agent_workflow",
    "hold",
    "reading",
    "iterate",
    "text_operations",
    "functions",
    "order_and_filter",
    "action_parts",
    "ordered_choices",
    "view",
    "view_extension",
    "clause",
    "formatted",
    "clauses",
    "title",
    "navigation",
];

/// One finding of a check, as data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The check broken, named by form and number (`module.3`).
    pub check: &'static str,
    /// Where: a path of keys and positions, `content.Rental.form`.
    pub path: String,
    pub message: String,
}

/// A document that was read: its JSON and the findings of the checks of
/// the whole document.
#[derive(Clone, Debug)]
pub struct Document {
    pub json: Json,
    pub findings: Vec<Finding>,
}

impl Document {
    /// The module's address, if written as text.
    pub fn module(&self) -> Option<&str> {
        self.json.get("module").and_then(Json::as_text)
    }

    pub fn version(&self) -> Option<&str> {
        self.json.get("version").and_then(Json::as_text)
    }

    pub fn fingerprint(&self) -> String {
        shared::canonical::fingerprint(&self.json)
    }

    pub fn is_well_formed(&self) -> bool {
        self.findings.is_empty()
    }
}

/// Reads a document and runs the checks of the whole document. A text that
/// is not a document at all — not JSON, a JSON number, `null`, a key twice —
/// is an error; everything else is a finding.
pub fn read_document(text: &str) -> Result<Document, ReadError> {
    let json = read(text)?;
    let mut findings = Vec::new();
    keys_and_text(&json, &mut String::new(), &mut findings);
    head(&json, &mut findings);
    Ok(Document { json, findings })
}

/// `module.1`: keys are plain ASCII; text is in the normal form NFC.
fn keys_and_text(value: &Json, path: &mut String, findings: &mut Vec<Finding>) {
    match value {
        Json::Text(t) => {
            if !is_nfc(t) {
                findings.push(Finding {
                    check: "module.1",
                    path: path.clone(),
                    message: "text not in the normal form NFC".into(),
                });
            }
        }
        Json::YesNo(_) => {}
        Json::List(members) => {
            for (n, m) in members.iter().enumerate() {
                let len = path.len();
                push(path, &n.to_string());
                keys_and_text(m, path, findings);
                path.truncate(len);
            }
        }
        Json::Object(parts) => {
            for (k, v) in parts {
                let len = path.len();
                push(path, k);
                if !k.is_ascii() {
                    findings.push(Finding {
                        check: "module.1",
                        path: path.clone(),
                        message: "a key that is not plain ASCII".into(),
                    });
                }
                keys_and_text(v, path, findings);
                path.truncate(len);
            }
        }
    }
}

fn push(path: &mut String, part: &str) {
    if !path.is_empty() {
        path.push('.');
    }
    path.push_str(part);
}

/// `module.3` and `module.4`: `forms` is there; every form used is stated;
/// no form or version the reader does not know.
fn head(doc: &Json, findings: &mut Vec<Finding>) {
    let mut finding = |check, path: &str, message: String| {
        findings.push(Finding {
            check,
            path: path.to_string(),
            message,
        });
    };
    let Some(Json::Object(forms)) = doc.get("forms") else {
        finding(
            "module.3",
            "forms",
            "`forms` is required: the versions of every form the document uses".into(),
        );
        return;
    };
    let stated = |name: &str| forms.iter().any(|(k, _)| k == name);
    for (name, version) in forms {
        match version.as_text() {
            Some("1") if FORMS_V1.contains(&name.as_str()) => {}
            Some(v) => finding(
                "module.4",
                &format!("forms.{name}"),
                format!(
                    "form `{name}` in version {v:?} is not known to this reader; it is never guessed"
                ),
            ),
            None => finding(
                "module.4",
                &format!("forms.{name}"),
                "a form's version is written as text".into(),
            ),
        }
    }
    if !stated("module") {
        finding(
            "module.3",
            "forms",
            "the form `module` is not stated".into(),
        );
    }
    if doc.get("applies_to").is_some() && !stated("applies_to") {
        finding(
            "module.3",
            "applies_to",
            "\"applies to\" is used and the form `applies_to` is not stated".into(),
        );
    }
    if let Some(Json::Object(cards)) = doc.get("content") {
        for (name, card) in cards {
            if let Some(form) = card.get("form").and_then(Json::as_text)
                && !stated(form)
            {
                finding(
                    "module.3",
                    &format!("content.{name}.form"),
                    format!("a card of the form `{form}` and the form is not stated"),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checks(text: &str) -> Vec<&'static str> {
        read_document(text)
            .unwrap()
            .findings
            .iter()
            .map(|f| f.check)
            .collect()
    }

    #[test]
    fn a_half_done_draft_is_well_formed() {
        let draft = r#"{"module":"a/b","version":"draft","forms":{"module":"1","computed":"1"},
                        "content":{"total":{"form":"computed","concept":"Order"}}}"#;
        assert!(read_document(draft).unwrap().is_well_formed());
    }

    #[test]
    fn the_head_checks() {
        assert_eq!(checks(r#"{"module":"a/b","version":"v1"}"#), ["module.3"]);
        assert_eq!(
            checks(
                r#"{"module":"a/b","version":"v1","forms":{"module":"1"},"content":{"C":{"form":"concept"}}}"#
            ),
            ["module.3"]
        );
        assert_eq!(
            checks(r#"{"module":"a/b","version":"v1","forms":{"module":"1","concept":"2"}}"#),
            ["module.4"]
        );
        assert_eq!(
            checks(
                r#"{"module":"a/b","version":"v1","forms":{"module":"1","concept":"1"},"content":{"C":{"form":"concept","label":{"en":"Café"}}}}"#
            ),
            ["module.1"]
        );
    }
}
