//! The reading context: where the reader is, and every finding so far.
//! A part that cannot be read is reported and left out; reading goes on
//! (robust: every hole at once, as data — the graph's shape, "Compiler").

use model_store_text::{Finding, Json};
use std::collections::{BTreeMap, BTreeSet};

/// The check of the shape of a document — every part the form's, of its
/// kind, written the one way its table gives.
pub const SHAPE: &str = "module.8";
/// A mark that is "no", or a usual case, is not written.
pub const NO_WRITTEN: &str = "module.5";

#[derive(Default)]
pub struct Ctx {
    pub findings: Vec<Finding>,
    /// The forms the document uses, as found while reading (check `module.3`).
    pub used: BTreeSet<&'static str>,
    /// The system's values the formula being read may write (`formula.5`):
    /// `reader` and `question_time` in the condition of a read rule.
    pub own_values: &'static [&'static str],
    /// Whether the formula being read is a constraint's: only a constraint
    /// reads the action being checked (CALC-40).
    pub constraint: bool,
    path: Vec<String>,
}

impl Ctx {
    pub fn path(&self) -> String {
        self.path.join(".")
    }

    /// Reads inside one more step of the path.
    pub fn at<T>(&mut self, step: impl Into<String>, f: impl FnOnce(&mut Ctx) -> T) -> T {
        self.path.push(step.into());
        let out = f(self);
        self.path.pop();
        out
    }

    pub fn bad(&mut self, check: &'static str, message: impl Into<String>) {
        let path = self.path();
        self.findings.push(Finding {
            check,
            path,
            message: message.into(),
        });
    }

    pub fn shape(&mut self, message: impl Into<String>) {
        self.bad(SHAPE, message);
    }

    /// An object with a closed set of parts: an unknown part and a required
    /// part missing are reported; the parts are returned by name.
    pub fn object<'a>(
        &mut self,
        x: &'a Json,
        allowed: &[&str],
        required: &[&str],
    ) -> Option<Parts<'a>> {
        let Json::Object(parts) = x else {
            self.shape("expected an object");
            return None;
        };
        for (k, _) in parts {
            if !allowed.contains(&k.as_str()) {
                self.shape(format!("unknown part: {k:?}"));
            }
        }
        for k in required {
            if !parts.iter().any(|(p, _)| p == k) {
                self.shape(format!("part missing: {k:?}"));
            }
        }
        Some(Parts(parts))
    }

    pub fn text(&mut self, x: &Json) -> Option<String> {
        match x {
            Json::Text(t) => Some(t.clone()),
            _ => {
                self.shape("expected text");
                None
            }
        }
    }

    /// A text that must be written one way; `what` names the way.
    pub fn text_as(
        &mut self,
        x: &Json,
        check: &'static str,
        ok: fn(&str) -> bool,
        what: &str,
    ) -> Option<String> {
        let t = self.text(x)?;
        if ok(&t) {
            Some(t)
        } else {
            self.bad(check, format!("not written as {what}: {t:?}"));
            None
        }
    }

    pub fn yes_no(&mut self, x: &Json) -> Option<bool> {
        match x {
            Json::YesNo(b) => Some(*b),
            _ => {
                self.shape("expected true or false");
                None
            }
        }
    }

    /// A mark written only when it holds (principle 9).
    pub fn flag(&mut self, x: &Json) -> bool {
        match x {
            Json::YesNo(true) => true,
            Json::YesNo(false) => {
                self.bad(NO_WRITTEN, "written only as true; left out otherwise");
                false
            }
            _ => {
                self.shape("expected true");
                false
            }
        }
    }

    /// One of a closed list of words.
    pub fn one_of<T: Copy>(&mut self, x: &Json, words: &[(&str, T)]) -> Option<T> {
        let t = self.text(x)?;
        match words.iter().find(|(w, _)| *w == t) {
            Some((_, v)) => Some(*v),
            None => {
                let list: Vec<&str> = words.iter().map(|(w, _)| *w).collect();
                self.shape(format!("{t:?} is not one of {}", list.join(", ")));
                None
            }
        }
    }

    /// A list; each member read by `member`, unreadable members left out.
    pub fn list<T>(
        &mut self,
        x: &Json,
        mut member: impl FnMut(&mut Ctx, &Json) -> Option<T>,
    ) -> Option<Vec<T>> {
        let Json::List(members) = x else {
            self.shape("expected a list");
            return None;
        };
        Some(
            members
                .iter()
                .enumerate()
                .filter_map(|(n, m)| self.at(n.to_string(), |c| member(c, m)))
                .collect(),
        )
    }

    /// An object whose keys are names; each value read by `value`.
    pub fn map<T>(
        &mut self,
        x: &Json,
        mut value: impl FnMut(&mut Ctx, &str, &Json) -> Option<T>,
    ) -> Option<BTreeMap<String, T>> {
        let Json::Object(parts) = x else {
            self.shape("expected an object");
            return None;
        };
        Some(
            parts
                .iter()
                .filter_map(|(k, v)| {
                    self.at(k.clone(), |c| value(c, k, v))
                        .map(|v| (k.clone(), v))
                })
                .collect(),
        )
    }

    pub fn texts(&mut self, x: &Json) -> Option<Vec<String>> {
        self.list(x, |c, m| c.text(m))
    }

    pub fn by_language(&mut self, x: &Json) -> Option<BTreeMap<String, String>> {
        self.map(x, |c, lang, v| {
            c.language(lang);
            c.text(v)
        })
    }

    pub fn many_by_language(&mut self, x: &Json) -> Option<BTreeMap<String, Vec<String>>> {
        self.map(x, |c, lang, v| {
            c.language(lang);
            c.texts(v)
        })
    }

    /// VALUE-11: a language code follows BCP 47 — its shape; its subtags are
    /// not looked up.
    pub fn language(&mut self, code: &str) {
        if !shared::written::language(code) {
            self.bad(
                "VALUE-11",
                format!("not a language code of BCP 47: {code:?}"),
            );
        }
    }
}

/// The parts of an object, by name.
#[derive(Clone, Copy)]
pub struct Parts<'a>(pub &'a [(String, Json)]);

impl<'a> Parts<'a> {
    pub fn get(&self, key: &str) -> Option<&'a Json> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Reads a part, if written, inside its step of the path.
    pub fn read<T>(
        &self,
        c: &mut Ctx,
        key: &str,
        f: impl FnOnce(&mut Ctx, &'a Json) -> Option<T>,
    ) -> Option<T> {
        let x = self.get(key)?;
        c.at(key, |c| f(c, x))
    }

    pub fn flag(&self, c: &mut Ctx, key: &str) -> bool {
        self.read(c, key, |c, x| Some(c.flag(x))).unwrap_or(false)
    }

    pub fn text(&self, c: &mut Ctx, key: &str) -> Option<String> {
        self.read(c, key, |c, x| c.text(x))
    }
}
