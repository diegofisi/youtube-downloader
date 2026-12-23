use serde::{Deserialize, Serialize};

/// Installed vs published version of one updatable component.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentUpdate {
    pub current: String,
    pub latest: String,
    pub available: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatus {
    pub app: ComponentUpdate,
    pub ytdlp: ComponentUpdate,
}

/// The fields we read from GitHub's "latest release" response.
#[derive(Debug, Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
    /// `sha256:<hex>`, computed by GitHub on upload.
    pub digest: Option<String>,
}
