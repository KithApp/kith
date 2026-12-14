use std::{sync::Arc, time::Duration};

use matrix_sdk::reqwest;
use serde::Deserialize;

const LATEST_RELEASE: &str = "https://api.github.com/repos/alessiodam/kith/releases/latest";
const TEST_RELEASE: Option<&str> = option_env!("KITH_TEST_LATEST_RELEASE");
const THIS_VERSION: &str = env!("CARGO_PKG_VERSION");
const AGENT: &str = "Kith";
const LONGEST_REQUEST: Duration = Duration::from_secs(20);

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

pub(crate) async fn find() -> Option<Arc<str>> {
    let client = reqwest::Client::builder()
        .user_agent(AGENT)
        .timeout(LONGEST_REQUEST)
        .build()
        .ok()?;
    let response = client
        .get(TEST_RELEASE.unwrap_or(LATEST_RELEASE))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let release: Release = serde_json::from_str(&response.text().await.ok()?).ok()?;
    newer(&release.tag_name, THIS_VERSION)
}

fn newer(tag: &str, current: &str) -> Option<Arc<str>> {
    let latest = numbers(tag.strip_prefix('v')?)?;
    let (released, beta) = current
        .split_once('-')
        .map_or((current, false), |(version, _)| (version, true));
    let current = numbers(released)?;
    let [major, minor, patch] = latest;
    (latest > current || beta && latest == current)
        .then(|| format!("{major}.{minor}.{patch}").into())
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = version
        .split('.')
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    parts.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_higher_release_is_offered() {
        assert_eq!(newer("v0.2.0", "0.1.9").as_deref(), Some("0.2.0"));
        assert_eq!(newer("v0.10.0", "0.9.0").as_deref(), Some("0.10.0"));
        assert_eq!(newer("v1.0.0", "1.0.0"), None);
        assert_eq!(newer("v0.9.0", "1.0.0"), None);
    }

    #[test]
    fn a_beta_is_replaced_by_its_release() {
        assert_eq!(newer("v1.0.0", "1.0.0-beta.2").as_deref(), Some("1.0.0"));
        assert_eq!(newer("v0.9.0", "1.0.0-beta.2"), None);
    }

    #[test]
    fn strange_tags_are_ignored() {
        for tag in ["1.0.0", "v2", "v2.0.0-beta.1", "v2.0.0.1", "nightly", ""] {
            assert_eq!(newer(tag, "0.1.0"), None, "{tag}");
        }
    }
}
