use std::sync::Arc;

use serde_json::{Value, json};

use crate::one_line::line;

pub const DISPLAY_NAME: &str = "displayname";
pub const AVATAR_URL: &str = "avatar_url";
pub const TIME_ZONE: &str = "m.tz";
pub const PRONOUNS_STABLE: &str = "m.pronouns";
pub const PRONOUNS_UNSTABLE: &str = "com.girlkisserwx.pronouns";
const PRONOUNS_SUMMARY: &str = "summary";
const LONGEST_PRONOUNS: usize = 40;

pub fn text(value: Option<&Value>) -> Option<Arc<str>> {
    line(value?.as_str()?)
}

pub fn pronouns(stable: Option<&Value>, unstable: Option<&Value>) -> Option<Arc<str>> {
    [stable, unstable].into_iter().flatten().find_map(|value| {
        let summary = line(value.get(PRONOUNS_SUMMARY)?.as_str()?)?;
        line(&shortened(&summary))
    })
}

pub fn pronouns_value(summary: &str) -> Value {
    json!({ PRONOUNS_SUMMARY: shortened(summary) })
}

fn shortened(summary: &str) -> String {
    summary.chars().take(LONGEST_PRONOUNS).collect()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn pronouns_prefer_a_usable_stable_summary() {
        let stable = json!({"summary": " they/them "});
        let unstable = pronouns_value("it/its");
        assert_eq!(
            pronouns(Some(&stable), Some(&unstable)).as_deref(),
            Some("they/them")
        );
        for unusable in [json!({"summary": " "}), json!([{"summary": "she/her"}])] {
            assert_eq!(
                pronouns(Some(&unusable), Some(&unstable)).as_deref(),
                Some("it/its")
            );
            assert_eq!(pronouns(Some(&unusable), None), None);
        }
        assert_eq!(pronouns(None, None), None);
    }

    #[test]
    fn long_pronouns_are_cut_when_set_and_when_shown() {
        let long = "\u{e9}".repeat(LONGEST_PRONOUNS + 1);
        let cut = "\u{e9}".repeat(LONGEST_PRONOUNS);
        assert_eq!(pronouns_value(&long), json!({"summary": cut}));
        let received = json!({"summary": long});
        assert_eq!(
            pronouns(None, Some(&received)).as_deref(),
            Some(cut.as_str())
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
