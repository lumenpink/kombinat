use crate::contracts::gossnab::{DeploymentEvent, StagingArtifact};
use sha2::{Digest, Sha256};

pub fn verify_sha256(data: &[u8], expected_hex: &str) -> bool {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let hash = hasher.finalize();
    let actual_hex = format!("{:x}", hash);
    actual_hex.eq_ignore_ascii_case(expected_hex)
}

pub fn build_gambi_purge_url(owner: &str, artifact: &StagingArtifact) -> String {
    format!(
        "https://gambi.2lp.in/api/packages/{}/generic/{}/{}/{}",
        owner, artifact.app, artifact.version, artifact.file_name
    )
}

pub fn create_deployment_event(
    artifact: &StagingArtifact,
    status: &str,
    staging_purged: bool,
    nodes: Vec<String>,
) -> DeploymentEvent {
    DeploymentEvent {
        artifact_id: artifact.id,
        app: artifact.app.clone(),
        version: artifact.version.clone(),
        channel: artifact.channel.clone(),
        status: status.to_string(),
        staging_purged,
        nodes_updated: nodes,
    }
}
