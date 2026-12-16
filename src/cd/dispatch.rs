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

/// Fecha o ciclo de uma entrega remota bem-sucedida com o Gossnab
/// (ticket #53): resolve os artefatos ainda pendentes de CD para
/// `app`+`version`+`channel` e emite um evento de deployment por
/// artefato casado, com `staging_purged` e `nodes_updated` reais da
/// execução. É o handler desse evento, no Gossnab, que remove o
/// artefato de `pending-cd` e registra o deployment.
///
/// Falha nunca é silêncio: Gossnab fora, erro no POST ou nenhum
/// artefato pendente casando devolvem `Err` explícito para o chamador
/// transformar em erro visível (stdout + código de saída).
pub fn notify_delivery_completed(
    client: &crate::gossnab::GossnabClient,
    app: &str,
    version: &str,
    channel: &str,
    staging_purged: bool,
    nodes_updated: Vec<String>,
) -> Result<Vec<DeploymentEvent>, String> {
    let pending = client.fetch_pending_artifacts()?;
    let matching: Vec<&StagingArtifact> = pending
        .iter()
        .filter(|a| a.app == app && a.version == version && a.channel == channel)
        .collect();
    if matching.is_empty() {
        return Err(format!(
            "nenhum artefato pendente de CD casa com '{}' @ '{}' (canal '{}') no Gossnab; entrega feita, mas não registrada na SSOT",
            app, version, channel
        ));
    }
    let mut sent = Vec::with_capacity(matching.len());
    for artifact in matching {
        let event =
            create_deployment_event(artifact, "success", staging_purged, nodes_updated.clone());
        client.notify_deployment(&event).map_err(|e| {
            format!(
                "falha ao registrar a entrega de '{}' @ '{}' (artefato {}): {}",
                app, version, artifact.id, e
            )
        })?;
        sent.push(event);
    }
    Ok(sent)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BancaRetentionPolicy {
    pub max_stable: usize,
    pub max_nightly: usize,
}

impl Default for BancaRetentionPolicy {
    fn default() -> Self {
        Self {
            max_stable: 5,
            max_nightly: 10,
        }
    }
}

/// Aplica a política de retenção estrita da Banca (5 estáveis, 10 nightlies).
/// Retorna uma tupla (artefatos_mantidos, artefatos_a_purgar).
pub fn apply_retention_policy(
    artifacts: &[String],
    channel: &str,
    policy: &BancaRetentionPolicy,
) -> (Vec<String>, Vec<String>) {
    let max_allowed = if channel == "stable" {
        policy.max_stable
    } else {
        policy.max_nightly
    };

    if artifacts.len() <= max_allowed {
        (artifacts.to_vec(), Vec::new())
    } else {
        let split_idx = artifacts.len() - max_allowed;
        let to_purge = artifacts[..split_idx].to_vec();
        let retained = artifacts[split_idx..].to_vec();
        (retained, to_purge)
    }
}
