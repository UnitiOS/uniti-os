//! What a record of the journal of rejections holds (F-58): the action
//! tried, and every reason.
//!
//! ```text
//! {"format":"1","group":{…},"position":"7","previous":"sha256:…","rejection":{
//!   "checked_at":"412","stopped":"3","tried":{…},"told":true,
//!   "reasons":[{"by":{"code":"no_right_repair"},"stage":"3"}, …]}}
//! ```
//!
//! | Key | Holds |
//! |---|---|
//! | `tried` | The action, written as the journal writes one; `recorded` is when it was tried. Each fact says whether it has a value, `"value": true`, for it may break the rule that its kind tells |
//! | `checked_at` | The position of the state it was checked against |
//! | `stopped` | The stage at which checking stopped; left out where it went to the end |
//! | `reasons` | Each: `by` — `constraint` and `module`, or `rule`, or `code` —, `stage`, and, where there is one, `entity`, `at`, `not_computable` |
//! | `told` | That the value store holds its words, under `<action>/told` |

use kernel_form::{Ground, Rejected, Time, Why};
use shared::json::Json;

use crate::record::{Content, Facts, Obj, Refusal, count, put, read_action, text, write_action};

fn write_why(w: &Why) -> Json {
    let by = match &w.by {
        Ground::Constraint { address, module } => {
            vec![("constraint", address), ("module", module)]
        }
        Ground::Rule(of) => vec![("rule", of)],
        Ground::Code(of) => vec![("code", of)],
    };
    let by = by.into_iter().map(|(k, v)| (k.to_owned(), text(v)));
    let mut o = vec![
        ("by".to_owned(), Json::Object(by.collect())),
        ("stage".to_owned(), text(&w.stage.to_string())),
    ];
    put(&mut o, "entity", w.entity.as_ref().map(|e| e.as_str()));
    put(&mut o, "at", w.at.as_ref().map(Time::as_str));
    put(&mut o, "not_computable", w.not_computable.as_deref());
    Json::Object(o)
}

fn stage(written: &str) -> Result<u8, Refusal> {
    let of = count(written)?;
    u8::try_from(of).map_err(|_| "a stage is a small number")
}

fn read_why(json: &Json) -> Result<Why, Refusal> {
    let mut o = Obj::new(json)?;
    let mut by = Obj::new(o.get("by").ok_or("what refused is missing")?)?;
    let of = (by.text("constraint")?, by.text("rule")?, by.text("code")?);
    let ground = match of {
        (Some(address), None, None) => Ground::Constraint {
            address,
            module: by.need("module")?,
        },
        (None, Some(rule), None) => Ground::Rule(rule),
        (None, None, Some(code)) => Ground::Code(code),
        _ => return Err("a constraint, a rule, or a code refuses"),
    };
    by.done()?;
    let at = o.text("at")?.map(|t| Time::parse(&t));
    let why = Why {
        by: ground,
        stage: stage(&o.need("stage")?)?,
        entity: o.id("entity")?,
        at: match at {
            Some(None) => return Err("a valid time is a date or an instant"),
            at => at.flatten(),
        },
        not_computable: o.text("not_computable")?,
    };
    o.done()?;
    Ok(why)
}

impl Content for Rejected {
    const KEY: &'static str = "rejection";

    fn write(&self) -> Json {
        let reasons = self.reasons.iter().map(write_why).collect();
        let mut o = vec![
            ("tried".to_owned(), write_action(&self.tried, Facts::Tried)),
            ("checked_at".to_owned(), text(&self.checked_at.to_string())),
            ("reasons".to_owned(), Json::List(reasons)),
        ];
        let stopped = self.stopped.map(|s| s.to_string());
        put(&mut o, "stopped", stopped.as_deref());
        if self.told.is_some() {
            o.push(("told".to_owned(), Json::YesNo(true)));
        }
        Json::Object(o)
    }

    fn read(json: &Json) -> Result<Rejected, Refusal> {
        let mut o = Obj::new(json)?;
        let tried = o.get("tried").ok_or("what was tried is missing")?;
        let (tried, has) = read_action(tried, Facts::Tried)?;
        let Some(Json::List(reasons)) = o.get("reasons") else {
            return Err("the reasons are a list");
        };
        let stopped = o.text("stopped")?;
        let read = Rejected {
            tried: crate::record::marked(tried, has),
            checked_at: count(&o.need("checked_at")?)?,
            stopped: stopped.map(|s| stage(&s)).transpose()?,
            reasons: reasons.iter().map(read_why).collect::<Result<_, _>>()?,
            told: o.flag("told")?.then_some(Json::YesNo(true)),
        };
        o.done()?;
        Ok(read)
    }
}
