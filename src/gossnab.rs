//! Gossnab Client and Continuous Deployment (CD) Orchestration
//! Connects Kombinat to the Gossnab live SSOT API and coordinates staging package purges.

/// O evento de deployment é o do contrato canônico do Gossnab
/// (`src/contracts/gossnab.rs`, snapshot em `docs/external/gossnab.yaml`).
/// Nenhuma struct local divergente: uma definição só, com
/// `deny_unknown_fields` — ticket #53, par do lumen/gossnab#82.
pub use crate::contracts::gossnab::DeploymentEvent;

#[derive(Debug, Clone)]
pub struct GossnabClient {
    base_url: String,
    token: Option<String>,
}

impl GossnabClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token: None,
        }
    }

    /// Configura o token de escrita do Kombinat (prefixo `goss_svc_`,
    /// contrato do lumen/tulipa-infra#142), enviado no header
    /// `Authorization` (esquema Bearer) das chamadas autenticadas.
    /// Token vazio conta como ausente.
    pub fn with_token(mut self, token: Option<String>) -> Self {
        self.token = token.filter(|t| !t.trim().is_empty());
        self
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

    /// Busca os despachos `publish-dev` de um repo (`GET
    /// /api/v1/dispatches`) — a conferência de despacho do `kn publish
    /// crate` (ticket #73). Autenticada: com o token de serviço
    /// configurado, o pedido carrega `Authorization: Bearer`, o mesmo
    /// padrão das demais chamadas autenticadas deste cliente. Sem
    /// autenticação, a resposta atrás do Authelia é a página HTML de
    /// login e a leitura de JSON falha com erro nomeado — foi assim
    /// que os 14 primeiros despachos de produção morreram, quando a
    /// conferência era um GET cru fora deste cliente.
    pub fn fetch_publish_dispatches(
        &self,
        repo: &str,
    ) -> Result<Vec<crate::cd::crate_publish::DispatchView>, String> {
        self.fetch_dispatches(repo, "publish-dev")
    }

    /// Busca os despachos `cd` de um app (`GET
    /// /api/v1/dispatches?kind=cd`) — a conferência de despacho da
    /// delivery de site do manifesto `ci_ready` (ticket #77), pelo
    /// mesmo cliente autenticado da conferência do publish.
    pub fn fetch_cd_dispatches(
        &self,
        app: &str,
    ) -> Result<Vec<crate::cd::crate_publish::DispatchView>, String> {
        self.fetch_dispatches(app, "cd")
    }

    fn fetch_dispatches(
        &self,
        repo: &str,
        kind: &str,
    ) -> Result<Vec<crate::cd::crate_publish::DispatchView>, String> {
        let url = format!(
            "{}/api/v1/dispatches?app={}&kind={}&limit=50",
            self.base_url, repo, kind
        );
        let mut req = ureq::get(&url).header("User-Agent", "kombinat/1.0.0");
        if let Some(ref token) = self.token {
            req = req.header("Authorization", &format!("Bearer {}", token));
        }
        let resp = req.call().map_err(|e| {
            format!(
                "ERR_CRATE_PUBLISH_GOSSNAB_UNREACHABLE: não foi possível conferir o despacho em {}: {}",
                url, e
            )
        })?;
        let body: serde_json::Value = resp
            .into_body()
            .read_json()
            .map_err(|e| format!("Resposta inválida do Gossnab ao conferir despacho: {}", e))?;
        Ok(crate::cd::crate_publish::parse_dispatches_json(&body))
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

    /// Notifica o Gossnab da conclusão de um deployment
    /// (`POST /api/v1/events/deployment`, corpo do contrato canônico).
    /// É esse evento que faz o Gossnab remover o artefato de `pending-cd`
    /// e registrar o deployment na SSOT dele.
    pub fn notify_deployment(&self, event: &DeploymentEvent) -> Result<(), String> {
        let url = format!("{}/api/v1/events/deployment", self.base_url);
        let mut req = ureq::post(&url);
        if let Some(ref token) = self.token {
            req = req.header("Authorization", &format!("Bearer {}", token));
        }
        let resp = req.send_json(event).map_err(|e| match e {
            ureq::Error::StatusCode(code) => format!(
                "Gossnab retornou status {} no evento de deployment em '{}'",
                code, url
            ),
            other => format!("Falha ao notificar Gossnab em '{}': {}", url, other),
        })?;

        if resp.status().as_u16() >= 200 && resp.status().as_u16() < 300 {
            Ok(())
        } else {
            Err(format!(
                "Gossnab retornou status {} no evento de deployment em '{}'",
                resp.status().as_u16(),
                url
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
