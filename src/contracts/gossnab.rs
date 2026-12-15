use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct StagingArtifact {
    pub id: Uuid,
    pub app: String,
    pub version: String,
    pub channel: String,
    pub commit_sha: String,
    pub file_name: String,
    pub sha256: String,
    pub staging_download_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DeploymentEvent {
    pub artifact_id: Uuid,
    pub app: String,
    pub version: String,
    pub channel: String,
    pub status: String,
    pub staging_purged: bool,
    pub nodes_updated: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AppUpdateResponse {
    pub app: String,
    pub channel: String,
    pub latest_version: String,
    pub download_url: String,
    pub sha256: String,
    pub published_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReconcileReport {
    pub packages_scanned: usize,
    pub dispatches_enqueued: usize,
    #[serde(default)]
    pub errors: Vec<String>,
}
