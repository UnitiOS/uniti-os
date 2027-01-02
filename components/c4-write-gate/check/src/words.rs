//! **What a person is told by the write gate itself** (F-89): each of its own
//! words that one can meet through a kind of action, as a whole sentence,
//! naming what it is about by its label. A program reads the code, or the
//! rule, and the part at fault, which stay.
//!
//! **Never a value, nor more than that it does not fit**: the same words
//! whatever was guessed (F-44, F-62). A label is the model's own, open to
//! every reader (D-82, point 7).
//!
//! *Not here:* what only a program can meet, as a call with a part its kind
//! does not have; and what an agent alone is told.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// Nothing given where something must be: a value, or whom it is about.
    Needed,
    /// What is chosen is of another concept.
    OfAnother,
    /// To be added, and in force.
    Already,
    /// To be ended, retracted, or corrected, and not what is in force.
    NotNow,
    /// The same, where nothing is in force at all.
    Nothing,
    /// One of many is not corrected.
    OneOfMany,
    /// Computed, or of no property known.
    NotRecorded,
    Setting,
    NoSetting,
    Installed,
    /// It would not begin after what it replaces or ends.
    TooEarly,
    /// It is not as it was when it was proposed.
    Changed,
    /// The property is none of what the entity is.
    NotOfIt,
    /// The entity referred to is not there then, or of another concept.
    NotThere,
    /// Required, and it would have no value.
    LeftEmpty,
    /// A fact, or a reference, that rests on what it was.
    StillOfIt,
    StillPointed,
    /// A value that does not fit, by the rule it breaks.
    Value(&'static str),
}

impl Says {
    /// `label`: of the property, or the concept, it is about.
    pub fn of(self, label: &str) -> String {
        let (said, then) = match self {
            Says::Needed => ("This is needed", ""),
            Says::OfAnother => ("What was chosen is something else. This is needed", ""),
            Says::Already => ("This is recorded already", "Nothing was changed."),
            Says::NotNow => ("This is not recorded now", "Nothing was changed."),
            Says::Nothing => ("There is nothing recorded here", "Nothing was changed."),
            Says::OneOfMany => (
                "This may hold several values, so none of them is corrected",
                "Take the wrong one back, and add the right one.",
            ),
            Says::NotRecorded => (
                "This is not filled in by hand",
                "The system works it out, or does not know it.",
            ),
            Says::Setting => (
                "This is a setting. It is changed only with \"Change a setting\"",
                "",
            ),
            Says::NoSetting => ("This is not a setting", ""),
            Says::Installed => ("This changes only when something is installed", ""),
            Says::TooEarly => (
                "This must begin later than what is recorded now",
                "Choose a later time.",
            ),
            Says::Changed => ("This has changed since it was proposed", ""),
            Says::NotOfIt => ("This cannot be recorded of what was chosen", ""),
            Says::NotThere => (
                "What was chosen was not there at that time, or is something else",
                "",
            ),
            Says::LeftEmpty => ("This is needed, and would be left empty", ""),
            Says::StillOfIt => (
                "Something recorded of this fits only what it was",
                "Nothing was changed.",
            ),
            Says::StillPointed => (
                "Something else still refers to this as what it was",
                "Nothing was changed.",
            ),
            Says::Value("VALUE-5") => ("The unit is missing, or does not fit here", ""),
            Says::Value("VALUE-14") => ("This is not one of the choices", ""),
            Says::Value("VALUE-18") => ("This is never below zero", ""),
            Says::Value(_) => ("This is not the kind of value that is asked for", ""),
        };
        match then {
            "" => format!("{said}: {label}."),
            then => format!("{said}: {label}. {then}"),
        }
    }
}

pub const REASON: &str = "Say why: a reason is needed for this.";
pub const TWICE: &str = "The same one is chosen twice.";
pub const NOTHING_GIVEN: &str = "Nothing was filled in, so there is nothing to record.";
/// As the text approved for the base modules has it (F-12).
pub const INSTALLING: &str = "Only one who may install does this, and nothing else with it.";
pub const REPAIR: &str = "Only an administrator may repair this value.";
pub const CONFIRM: &str =
    "This is done only on the system's own page, where you confirm it with your passkey.";
pub const FOUNDED: &str = "An organisation is founded once, when the system is set up.";
pub const PROPOSING: &str = "Only an agent proposes. You can do this yourself.";
pub const WHAT_IT_IS: &str = "What this is cannot be changed: the system rests on it.";
/// Of a kind of action that takes a value back, or gives another: what an
/// entity is, is no value of it.
pub const SAID_ONCE: &str =
    "What this is was said when it was recorded, and cannot be changed this way.";
pub const NOT_YET: &str = "This was not here yet at that time. Choose a later one.";
pub const NO_KIND: &str = "There is no such action here. What is installed may have changed.";
/// The same whether it does not exist, or is closed (D-207).
pub const NOT_THERE: &str = "Something named here is not there, or is closed.";
/// The same whatever is recorded, and whatever was named: a value that is
/// the one there, another, none, or of a property that is not there (F-71).
pub const CLOSED: &str = "This is closed to the agent, so it cannot propose a change of it.";
pub const TIME_ZONE: &str = "The time zone cannot be corrected yet. Nothing was changed.";
pub const NOT_APPROVED: &str = "The approval by the person named is not recorded.";

#[cfg(test)]
mod tests {
    use super::Says;

    #[test]
    fn the_label_is_named_and_the_sentence_is_whole() {
        let said = Says::Already.of("Administrators");
        let whole = "This is recorded already: Administrators. Nothing was changed.";
        assert_eq!(said, whole);
        assert_eq!(Says::Needed.of("Name"), "This is needed: Name.");
    }
}
