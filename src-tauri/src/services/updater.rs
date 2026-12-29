use serde::Deserialize;
use std::time::Duration;

use crate::error::{AppError, AppResult};
use crate::models::UpdateInfo;

pub const GITHUB_REPO: &str = "candy-blue/comic-utils";
pub const GITHUB_URL: &str = "https://github.com/candy-blue/comic-utils";

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    body: Option<String>,
    html_url: Option<String>,
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

fn parse_version(ver: &str) -> (u32, u32, u32) {
    let trimmed = ver.trim().trim_start_matches(|c: char| !c.is_ascii_digit());
    let mut nums = [0u32; 3];
    for (idx, part) in trimmed.split('.').take(3).enumerate() {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        nums[idx] = digits.parse().unwrap_or(0);
    }
    (nums[0], nums[1], nums[2])
}

pub async fn check_for_updates(current_version: &str) -> AppResult<UpdateInfo> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent("ComicUtils/2.0 (Tauri)")
        .build()
        .map_err(|e| AppError::Network(e.to_string()))?;

    let api_url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let mut latest_tag = None;
    let mut release_notes = String::new();
    let mut release_url = format!("{GITHUB_URL}/releases/latest");
    let mut download_url = None;

    if let Ok(resp) = client.get(&api_url).send().await {
        if resp.status().is_success() {
            if let Ok(release) = resp.json::<GitHubRelease>().await {
                latest_tag = Some(release.tag_name);
                release_notes = release.body.unwrap_or_default();
                if let Some(html) = release.html_url {
                    release_url = html;
                }
                download_url = release
                    .assets
                    .into_iter()
                    .find(|a| a.name.ends_with(".exe") || a.name.ends_with(".msi"))
                    .map(|a| a.browser_download_url);
            }
        }
    }

    // Fallback: follow latest release redirect if GitHub API is rate-limited.
    if latest_tag.is_none() {
        let redir_url = format!("{GITHUB_URL}/releases/latest");
        let resp = client
            .get(&redir_url)
            .send()
            .await
            .map_err(|e| AppError::Network(format!("Update server unreachable: {e}")))?;
        let final_url = resp.url().to_string();
        if let Some(tag) = final_url.rsplit('/').next() {
            if !tag.is_empty() && tag != "latest" {
                latest_tag = Some(tag.to_string());
                release_url = final_url;
            }
        }
    }

    let latest = latest_tag.ok_or_else(|| {
        AppError::Network("Failed to determine latest version from GitHub".to_string())
    })?;

    let has_update = parse_version(&latest) > parse_version(current_version);
    if release_notes.trim().is_empty() {
        release_notes = "Routine updates and improvements.".to_string();
    }

    Ok(UpdateInfo {
        has_update,
        current_version: current_version.to_string(),
        latest_version: latest,
        release_url,
        download_url,
        release_notes,
    })
}

#[cfg(test)]
mod tests {
    use super::parse_version;

    #[test]
    fn test_parse_version() {
        assert_eq!(parse_version("v1.5.0"), (1, 5, 0));
        assert_eq!(parse_version("2.0.1-beta"), (2, 0, 1));
        assert!(parse_version("v2.0.0") > parse_version("v1.5.0"));
    }
}
