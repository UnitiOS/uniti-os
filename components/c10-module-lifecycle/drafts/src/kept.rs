//! **Where drafts are kept** (D-171): a folder of the organisation's, beside
//! the store of versions, a file for each. Backed up with it, though it is no
//! truth: what is installed stands in the store.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use shared::canonical::{canonical, sha256};
use shared::json::{Json, read};

use crate::draft::{Draft, Is, Thing, Value};

#[derive(Debug)]
pub enum Error {
    Disk(io::Error),
    /// A file there is no draft, or not of this form.
    Damaged(PathBuf),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Disk(e) => write!(f, "the drafts: {e}"),
            Error::Damaged(at) => write!(f, "{}: no draft", at.display()),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Error {
        Error::Disk(e)
    }
}

/// The drafts of one organisation. Read at every question: they are few, and
/// one is small.
pub struct Drafts {
    folder: PathBuf,
}

impl Drafts {
    /// In this folder, made once there is one to keep.
    pub fn in_folder(folder: &Path) -> Drafts {
        Drafts {
            folder: folder.to_owned(),
        }
    }

    pub fn all(&self) -> Result<Vec<Draft>, Error> {
        let files = match fs::read_dir(&self.folder) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            files => files?,
        };
        let mut all = Vec::new();
        for file in files {
            let path = file?.path();
            // One that was being written when the program ended is not there.
            if path.extension().is_some_and(|x| x == "json") {
                match one(&path) {
                    // One damaged file closes none of the others; the
                    // operator is told of it.
                    Err(e @ Error::Damaged(_)) => eprintln!("uniti: drafts: {e}"),
                    found => all.push(found?),
                }
            }
        }
        all.sort_by(|a, b| a.module.cmp(&b.module));
        Ok(all)
    }

    /// The draft of a module, by its name after the owner's.
    pub fn of(&self, module: &str) -> Result<Option<Draft>, Error> {
        let Some(at) = self.at(module) else {
            return Ok(None);
        };
        match one(&at) {
            Err(Error::Disk(e)) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            found => found.map(Some),
        }
    }

    /// No name leads out of the folder.
    fn at(&self, module: &str) -> Option<PathBuf> {
        let fits = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        let named = !module.is_empty() && module.chars().all(fits);
        named.then(|| self.folder.join(format!("{module}.json")))
    }

    /// Kept whole, or as it was before.
    pub fn keep(&self, draft: &Draft) -> Result<(), Error> {
        let at = self.at(&draft.module);
        let at = at.ok_or_else(|| Error::Damaged(self.folder.clone()))?;
        fs::create_dir_all(&self.folder)?;
        let waiting = at.with_extension("tmp");
        let mut file = File::create(&waiting)?;
        file.write_all(&canonical(&write(draft)))?;
        file.sync_all()?;
        fs::rename(&waiting, &at)?;
        Ok(File::open(&self.folder)?.sync_all()?)
    }

    pub fn discard(&self, module: &str) -> Result<(), Error> {
        if let Some(at) = self.at(module) {
            fs::remove_file(at)?;
        }
        Ok(())
    }
}

/// All of a draft in one word: another, where anything in it is another.
pub fn fingerprint(draft: &Draft) -> String {
    sha256(&canonical(&write(draft)))
}

fn one(at: &Path) -> Result<Draft, Error> {
    let text = fs::read(at)?;
    // Bytes that are no text are damage too, and no fault of the disk.
    let text = String::from_utf8(text).ok();
    let json = text.and_then(|t| read(&t).ok());
    let draft = json.as_ref().and_then(draft);
    draft.ok_or_else(|| Error::Damaged(at.to_owned()))
}

fn text(of: &str) -> Json {
    Json::Text(of.to_owned())
}

fn object(parts: Vec<(&str, Json)>) -> Json {
    let parts = parts.into_iter().map(|(k, v)| (k.to_owned(), v));
    Json::Object(parts.collect())
}

fn write(draft: &Draft) -> Json {
    let mut all = vec![
        ("form", text("1")),
        ("module", text(&draft.module)),
        ("label", text(&draft.label)),
        ("changed", Json::YesNo(draft.changed)),
        ("by", Json::List(draft.by.iter().map(|b| text(b)).collect())),
        (
            "things",
            Json::List(draft.things.iter().map(thing).collect()),
        ),
    ];
    all.extend(draft.installed.as_ref().map(|v| ("installed", text(v))));
    object(all)
}

fn thing(t: &Thing) -> Json {
    let mut all = vec![
        ("name", text(&t.name)),
        ("label", text(&t.label)),
        ("installed", Json::YesNo(t.installed)),
        ("values", Json::List(t.values.iter().map(value).collect())),
    ];
    all.extend(t.means.as_ref().map(|m| ("means", text(m))));
    object(all)
}

fn value(v: &Value) -> Json {
    let (is, of) = match &v.is {
        Is::Text => ("text", None),
        Is::Number => ("number", None),
        Is::Money => ("money", None),
        Is::Date => ("date", None),
        Is::YesNo => ("yes_no", None),
        Is::Choice(all) => {
            let all = Json::List(all.iter().map(|c| text(c)).collect());
            ("choice", Some(("choices", all)))
        }
        Is::Reference(to) => ("reference", Some(("to", text(to)))),
    };
    let mut all = vec![
        ("name", text(&v.name)),
        ("label", text(&v.label)),
        ("is", text(is)),
        ("required", Json::YesNo(v.required)),
        ("personal", Json::YesNo(v.personal)),
        ("installed", Json::YesNo(v.installed)),
    ];
    all.extend(of);
    all.extend(v.means.as_ref().map(|m| ("means", text(m))));
    object(all)
}

fn said(of: &Json, key: &str) -> Option<String> {
    of.get(key)?.as_text().map(str::to_owned)
}

fn whether(of: &Json, key: &str) -> Option<bool> {
    match of.get(key)? {
        Json::YesNo(is) => Some(*is),
        _ => None,
    }
}

fn each<T>(of: &Json, key: &str, one: impl Fn(&Json) -> Option<T>) -> Option<Vec<T>> {
    match of.get(key)? {
        Json::List(all) => all.iter().map(one).collect(),
        _ => None,
    }
}

fn texts(of: &Json, key: &str) -> Option<Vec<String>> {
    each(of, key, |t| t.as_text().map(str::to_owned))
}

fn draft(of: &Json) -> Option<Draft> {
    (of.get("form")?.as_text()? == "1").then_some(())?;
    Some(Draft {
        module: said(of, "module")?,
        label: said(of, "label")?,
        installed: said(of, "installed"),
        changed: whether(of, "changed")?,
        by: texts(of, "by")?,
        things: each(of, "things", |t| {
            Some(Thing {
                name: said(t, "name")?,
                label: said(t, "label")?,
                means: said(t, "means"),
                installed: whether(t, "installed")?,
                values: each(t, "values", kept_value)?,
            })
        })?,
    })
}

fn kept_value(v: &Json) -> Option<Value> {
    Some(Value {
        name: said(v, "name")?,
        label: said(v, "label")?,
        means: said(v, "means"),
        is: match v.get("is")?.as_text()? {
            "text" => Is::Text,
            "number" => Is::Number,
            "money" => Is::Money,
            "date" => Is::Date,
            "yes_no" => Is::YesNo,
            "choice" => Is::Choice(texts(v, "choices")?),
            "reference" => Is::Reference(said(v, "to")?),
            _ => return None,
        },
        required: whether(v, "required")?,
        personal: whether(v, "personal")?,
        installed: whether(v, "installed")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steps::{Step, began, step};

    #[test]
    fn a_draft_is_kept_as_it_is_and_no_name_leads_elsewhere() {
        let at = std::env::temp_dir().join(format!("uniti-drafts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        let drafts = Drafts::in_folder(&at);
        assert!(drafts.all().expect("read").is_empty());
        assert!(drafts.of("ideas").expect("read").is_none());

        let mut draft = began("Ideas", "sari").expect("a draft");
        let thing = Step::AddThing {
            label: "Idea".into(),
            means: Some("Something to do.".into()),
        };
        draft = step(&draft, thing, "budi", &[]).expect("a thing");
        for is in [
            Is::Text,
            Is::Number,
            Is::Money,
            Is::Date,
            Is::YesNo,
            Is::Choice(vec!["new".into(), "done".into()]),
            Is::Reference("Idea".into()),
        ] {
            let value = Step::AddValue {
                thing: "Idea".into(),
                label: format!("{is:?}"),
                means: None,
                is,
                required: true,
                personal: true,
            };
            draft = step(&draft, value, "sari", &[]).expect("a value");
        }
        assert_eq!(draft.by, ["sari", "budi"]);
        drafts.keep(&draft).expect("kept");
        draft.is_installed("v1");
        drafts.keep(&draft).expect("kept");
        assert_eq!(drafts.of("ideas").expect("read"), Some(draft.clone()));
        assert_eq!(drafts.all().expect("read"), [draft]);
        for name in ["../ideas", "", "ideas/x", "Ideas"] {
            assert!(drafts.of(name).expect("read").is_none(), "{name}");
        }
        fs::write(at.join("other.json"), "{}").expect("written");
        fs::write(at.join("torn.json"), [0xff, 0x00]).expect("written");
        assert_eq!(drafts.all().expect("read").len(), 1, "the others are there");
        assert!(matches!(drafts.of("other"), Err(Error::Damaged(_))));
        drafts.discard("ideas").expect("gone");
        assert!(drafts.of("ideas").expect("read").is_none());
        let _ = fs::remove_dir_all(&at);
    }
}
