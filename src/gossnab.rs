//! Gossnab Client and Continuous Deployment (CD) Orchestration
//! Connects Kombinat to the Gossnab live SSOT API and coordinates staging package purges.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentEvent {
    pub app: String,
    pub version: String,
    pub channel: String,
    pub target_hosts: Vec<String>,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct GossnabClient {
    base_url: String,
}

impl GossnabClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Fetches pending staging artifacts from Gossnab API
    pub fn fetch_pending_artifacts(
        &self,
    ) -> Result<Vec<crate::contracts::gossnab::StagingArtifact>, String> {
        let url = format!("{}/api/v1/artifacts/pending-cd", self.base_url);
        let resp = ureq::get(&url)
            .call()
            .map_err(|e| format!("Falha ao consultar artefatos pendentes em '{}': {}", url, e))?;

        let artifacts: Vec<crate::contracts::gossnab::StagingArtifact> = resp
            .into_body()
            .read_json()
            .map_err(|e| format!("Resposta inválida do Gossnab: {}", e))?;

        Ok(artifacts)
    }

    /// Dispara a reconciliação eventual no Gossnab e devolve o relatório real
    /// (`POST /api/v1/convergence/reconcile`).
    pub fn trigger_reconcile(&self) -> Result<crate::contracts::gossnab::ReconcileReport, String> {
        let url = format!("{}/api/v1/convergence/reconcile", self.base_url);
        let resp = ureq::post(&url)
            .send_json(serde_json::json!({}))
            .map_err(|e| format!("Falha ao disparar reconciliação em '{}': {}", url, e))?;

        let report: crate::contracts::gossnab::ReconcileReport = resp
            .into_body()
            .read_json()
            .map_err(|e| format!("Resposta inválida do Gossnab: {}", e))?;

        Ok(report)
    }

    pub fn gambi_package_url(
        forge_url: &str,
        owner: &str,
        pkg: &str,
        version: &str,
        filename: &str,
    ) -> String {
        format!(
            "{}/api/packages/{}/generic/{}/{}/{}",
            forge_url.trim_end_matches('/'),
            owner,
            pkg,
            version,
            filename
        )
    }

    /// Deletes an ephemeral staging package from Gambi Package Registry
    pub fn purge_gambi_staging_package(
        forge_url: &str,
        token: &str,
        owner: &str,
        pkg: &str,
        version: &str,
        filename: &str,
    ) -> Result<(), String> {
        let url = Self::gambi_package_url(forge_url, owner, pkg, version, filename);
        let resp = ureq::delete(&url)
            .header("Authorization", &format!("token {}", token))
            .call()
            .map_err(|e| format!("Falha ao purgar pacote efêmero na Gambi ({}): {}", url, e))?;

        if resp.status().as_u16() >= 200 && resp.status().as_u16() < 300 {
            Ok(())
        } else {
            Err(format!(
                "Gambi retornou status inesperado na purga: {}",
                resp.status()
            ))
        }
    }

    /// Notifies Gossnab about completion of a deployment
    pub fn notify_deployment(&self, event: &DeploymentEvent) -> Result<(), String> {
        let url = format!("{}/events/deployment", self.base_url);
        let resp = ureq::post(&url)
            .send_json(event)
            .map_err(|e| format!("Falha ao notificar Gossnab em '{}': {}", url, e))?;

        if resp.status().as_u16() >= 200 && resp.status().as_u16() < 300 {
            Ok(())
        } else {
            Err(format!(
                "Gossnab retornou status inesperado no evento de deploy: {}",
                resp.status()
            ))
        }
    }
}

/// Resolve a URL base do Gossnab, nesta ordem: explícita, `GOSSNAB_URL`,
/// `GOSSNAB_SERVER` e, por fim, o padrão do ecossistema. Valores vazios
/// são ignorados e barras finais são removidas.
pub fn resolve_gossnab_url_with(
    explicit: Option<&str>,
    env_url: Option<&str>,
    env_server: Option<&str>,
) -> String {
    for value in [explicit, env_url, env_server].into_iter().flatten() {
        let trimmed = value.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    "https://gossnab.2lp.in".to_string()
}

pub fn resolve_gossnab_url(explicit: Option<&str>) -> String {
    resolve_gossnab_url_with(
        explicit,
        std::env::var("GOSSNAB_URL").ok().as_deref(),
        std::env::var("GOSSNAB_SERVER").ok().as_deref(),
    )
}
