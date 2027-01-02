//! What a draft holds.

/// What a value is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Is {
    Text,
    Number,
    Money,
    Date,
    YesNo,
    /// One of these, as their author wrote them, in this order. They are only
    /// added to, at the end: the name of each in the module is its place.
    Choice(Vec<String>),
    /// Another thing that is recorded: the whole address of its concept, or
    /// the name of a thing of this draft.
    Reference(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    /// Its name in the module, which never changes.
    pub name: String,
    pub label: String,
    /// What it means, where its author says.
    pub means: Option<String>,
    pub is: Is,
    pub required: bool,
    /// Of somebody's own life: out of every list, and never told to an agent.
    pub personal: bool,
    /// Installed once: it stays (CHANGE-6).
    pub installed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thing {
    pub name: String,
    pub label: String,
    pub means: Option<String>,
    /// In the order they are asked for.
    pub values: Vec<Value>,
    pub installed: bool,
}

impl Thing {
    /// The value an entity of it is named by: its first text, which is then
    /// always asked for.
    pub fn title(&self) -> Option<&Value> {
        self.values.iter().find(|v| v.is == Is::Text && !v.personal)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// The module's name after its owner's: `community-ideas`.
    pub module: String,
    pub label: String,
    /// The last version of it installed.
    pub installed: Option<String>,
    /// Something was changed since.
    pub changed: bool,
    /// Those who made its steps (CHANGE-3), by their identifiers.
    pub by: Vec<String>,
    pub things: Vec<Thing>,
}

impl Draft {
    /// What it lacks before it can be installed, each in a sentence.
    pub fn lacks(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.things.is_empty() {
            out.push("Add what is recorded with it, such as “Idea”.".to_owned());
        }
        for thing in &self.things {
            if thing.title().is_none() {
                out.push(format!(
                    "Give “{}” a value of the type text that is not private, such as its name: it is how one is told from another.",
                    thing.label
                ));
            }
        }
        out
    }

    /// All of it is installed now, as this version.
    pub fn is_installed(&mut self, version: &str) {
        self.installed = Some(version.to_owned());
        self.changed = false;
        for thing in &mut self.things {
            thing.installed = true;
            for value in &mut thing.values {
                value.installed = true;
            }
        }
    }
}
