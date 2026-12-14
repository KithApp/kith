use std::sync::Arc;

use serde_json::{Value, json};

use crate::one_line::{line, one_line};

pub const DISPLAY_NAME: &str = "displayname";
pub const AVATAR_URL: &str = "avatar_url";
pub const TIME_ZONE: &str = "m.tz";
pub const PRONOUNS_STABLE: &str = "m.pronouns";
pub const PRONOUNS_UNSTABLE: &str = "io.fsdev.msc4247.pronouns";
const PRONOUNS_LANGUAGE: &str = "en";
const PRONOUNS_SEPARATOR: &str = ", ";

pub fn text(value: Option<&Value>) -> Option<Arc<str>> {
    line(value?.as_str()?)
}

pub fn pronouns(stable: Option<&Value>, unstable: Option<&Value>) -> Option<Arc<str>> {
    let value = stable.or(unstable)?;
    if let Some(list) = value.as_array() {
        let summaries: Vec<&str> = list
            .iter()
            .filter_map(|entry| entry.get("summary").and_then(Value::as_str))
            .map(str::trim)
            .filter(|summary| !summary.is_empty())
            .collect();
        return (!summaries.is_empty())
            .then(|| one_line(&summaries.join(PRONOUNS_SEPARATOR)).into());
    }
    text(Some(value))
}

pub fn pronouns_value(summary: &str) -> Value {
    json!([{ "language": PRONOUNS_LANGUAGE, "summary": summary }])
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn pronouns_read_summaries_from_either_key_and_plain_strings() {
        let unstable = json!([{"language": "en", "summary": "she/her"}, {"summary": "they/them"}]);
        assert_eq!(
            pronouns(None, Some(&unstable)).as_deref(),
            Some("she/her, they/them")
        );
        let stable = json!("he/him");
        assert_eq!(
            pronouns(Some(&stable), Some(&unstable)).as_deref(),
            Some("he/him")
        );
        assert_eq!(pronouns(None, Some(&json!([{"summary": " "}]))), None);
        assert_eq!(pronouns(None, None), None);
        assert_eq!(
            pronouns(None, Some(&pronouns_value("it/its"))).as_deref(),
            Some("it/its")
        );
    }

    #[test]
    fn blank_text_fields_count_as_missing() {
        assert_eq!(text(Some(&json!("  "))), None);
        assert_eq!(text(Some(&json!(3))), None);
        assert_eq!(
            text(Some(&json!(" Europe/Rome "))).as_deref(),
            Some("Europe/Rome")
        );
    }
}
