//! The module document's JSON: the system's strict reader (`shared::json`),
//! its refusals named by the checks of the module text format — a JSON
//! number or `null` is `module.2` (principle 2), a key written twice
//! `module.1` (principle 8).

pub use shared::json::{Json, ReadError};

/// Reads a whole document, strictly.
pub fn read(text: &str) -> Result<Json, ReadError> {
    shared::json::read(text).map_err(|mut e| {
        e.check = match e.check {
            "json.no_number" => "module.2",
            "json.key_twice" => "module.1",
            other => other,
        };
        e
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusals_carry_the_checks_of_the_format() {
        assert_eq!(read(r#"{"a": 1}"#).unwrap_err().check, "module.2");
        assert_eq!(read(r#"{"a": null}"#).unwrap_err().check, "module.2");
        assert_eq!(
            read(r#"{"a": "1", "a": "2"}"#).unwrap_err().check,
            "module.1"
        );
        assert_eq!(read("{").unwrap_err().check, "json");
    }
}
