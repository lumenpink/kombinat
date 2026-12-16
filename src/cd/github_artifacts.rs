//! Redistribuição de artefatos compilados das releases do GitHub
//! (Ticket #59).
//!
//! Fonte nova do Kombinat, no formato canônico do perfil Kollontai
//! §5.5 (lumen/gost-profile-kollontai#35): o GitHub Actions compila e
//! anexa o artefato a uma release pública — estável só na tag `v*`,
//! dev numa única prerelease rolante de tag `dev`. Release pública é
//! download público sem auth: este módulo busca, classifica pelos
//! destinos do `delivery.toml` e redistribui pra Banca e pra
//! Pratilera, com idempotência por (app, versão, SHA-256 do
//! artefato). Camada de artefato compilado — distinta da camada de
//! fonte (crates) do `crate_publish`.

use super::banca::{BancaConfig, BancaStore, publish_binary_to_banca};
use super::delivery::DeliveryConfig;
use super::pratilera::{PratileraConfig, publish_apk};
use std::path::{Path, PathBuf};

/// Asset de uma release do GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GithubAsset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
}

/// Release do GitHub com seus assets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GithubRelease {
    pub tag_name: String,
    pub prerelease: bool,
    pub assets: Vec<GithubAsset>,
}

/// Converte a resposta de `GET /repos/{owner}/{repo}/releases` nas
/// releases com assets (peça pura).
pub fn parse_releases_json(body: &serde_json::Value) -> Vec<GithubRelease> {
    let mut out = Vec::new();
    if let Some(items) = body.as_array() {
        for item in items {
            let mut assets = Vec::new();
            if let Some(list) = item["assets"].as_array() {
                for a in list {
                    assets.push(GithubAsset {
                        name: a["name"].as_str().unwrap_or("").to_string(),
                        download_url: a["browser_download_url"].as_str().unwrap_or("").to_string(),
                        size: a["size"].as_u64().unwrap_or(0),
                    });
                }
            }
            out.push(GithubRelease {
                tag_name: item["tag_name"].as_str().unwrap_or("").to_string(),
                prerelease: item["prerelease"].as_bool().unwrap_or(false),
                assets,
            });
        }
    }
    out
}

/// Busca as releases públicas de um repo no GitHub — sem
/// autenticação, como manda o formato (release pública).
pub fn fetch_releases(owner: &str, repo: &str) -> Result<Vec<GithubRelease>, String> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases?per_page=30",
        owner, repo
    );
    let mut resp = ureq::get(&url)
        .header("User-Agent", "kombinat/1.0.0")
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Falha ao buscar releases de {}/{}: {}", owner, repo, e))?;
    let body: serde_json::Value = resp
        .body_mut()
        .read_json()
        .map_err(|e| format!("Resposta inválida do GitHub para {}/{}: {}", owner, repo, e))?;
    Ok(parse_releases_json(&body))
}

/// Baixa os bytes de um asset público (sem auth; o GitHub redireciona
/// pra URL assinada temporária, o que o cliente segue sozinho).
pub fn download_asset(url: &str) -> Result<Vec<u8>, String> {
    let mut resp = ureq::get(url)
        .header("User-Agent", "kombinat/1.0.0")
        .call()
        .map_err(|e| format!("Falha ao baixar o artefato {}: {}", url, e))?;
    resp.body_mut()
        .read_to_vec()
        .map_err(|e| format!("Falha ao ler os bytes de {}: {}", url, e))
}

/// Seleciona a release do canal pelo formato canônico: estável é a
/// release da tag da versão (nunca prerelease); dev é a prerelease
/// rolante de tag `dev`.
pub fn select_release<'a>(
    releases: &'a [GithubRelease],
    channel: &str,
    version: Option<&str>,
) -> Result<&'a GithubRelease, String> {
    match channel {
        "stable" => {
            let version = version.ok_or(
                "ERR_GITHUB_ARTIFACTS_VERSION_REQUIRED: o canal estável exige --version",
            )?;
            let with_v = format!("v{}", version);
            releases
                .iter()
                .find(|r| !r.prerelease && (r.tag_name == with_v || r.tag_name == version))
                .ok_or_else(|| {
                    format!(
                        "ERR_GITHUB_ARTIFACTS_RELEASE_NOT_FOUND: nenhuma release estável da tag {} encontrada",
                        with_v
                    )
                })
        }
        "dev" => releases
            .iter()
            .find(|r| r.tag_name == "dev")
            .ok_or_else(|| {
                "ERR_GITHUB_ARTIFACTS_RELEASE_NOT_FOUND: nenhuma prerelease rolante (tag 'dev') encontrada"
                    .to_string()
            }),
        other => Err(format!(
            "ERR_GITHUB_ARTIFACTS_CHANNEL_INVALID: canal '{}' desconhecido (use dev ou stable)",
            other
        )),
    }
}

/// Extrai a versão do nome canônico do artefato
/// (`<app>-<versão>[-<alvo>].<ext>`, §5.3/§5.5 do perfil).
pub fn asset_version(app: &str, filename: &str) -> Option<String> {
    let mut stem = filename;
    loop {
        let mut stripped = false;
        for ext in [".tar.gz", ".tar.xz", ".tgz", ".zip", ".apk", ".so", ".tar"] {
            if let Some(s) = stem.strip_suffix(ext) {
                stem = s;
                stripped = true;
                break;
            }
        }
        if !stripped {
            break;
        }
    }
    let rest = stem.strip_prefix(&format!("{}-", app))?;
    let mut cut = rest.len();
    for marker in ["-linux-", "-windows-", "-macos-", "-darwin-", "-android"] {
        if let Some(pos) = rest.find(marker) {
            cut = cut.min(pos);
        }
    }
    let version = &rest[..cut];
    if version.is_empty() {
        None
    } else {
        Some(version.to_string())
    }
}

/// Destino de casa de um artefato planejado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlannedDestination {
    Banca { platform: String },
    Pratilera,
}

/// Um artefato da release com destino e versão resolvidos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedAsset {
    pub asset_name: String,
    pub download_url: String,
    pub version: String,
    pub destination: PlannedDestination,
}

/// Classifica os assets da release pelos destinos declarados no
/// `delivery.toml`: `.apk` → Pratilera (se `[mobile]`); nome com
/// plataforma declarada → Banca (se `[binaries]`); o resto fica fora.
/// No canal estável a versão é a da tag; no dev, vem do nome do
/// artefato (quem não segue a nomeação canônica fica fora do plano).
pub fn plan_redistribution(
    config: &DeliveryConfig,
    release: &GithubRelease,
    channel: &str,
    version: Option<&str>,
) -> Vec<PlannedAsset> {
    let mut plan = Vec::new();
    for asset in &release.assets {
        if asset.name.ends_with(".apk") {
            if let Some(mobile) = &config.mobile {
                let v = match channel {
                    "stable" => version.map(|s| s.to_string()),
                    _ => asset_version(&mobile.name, &asset.name),
                };
                if let Some(v) = v {
                    plan.push(PlannedAsset {
                        asset_name: asset.name.clone(),
                        download_url: asset.download_url.clone(),
                        version: v,
                        destination: PlannedDestination::Pratilera,
                    });
                }
            }
            continue;
        }
        let banca_match = config.binaries.as_ref().and_then(|binaries| {
            binaries
                .platforms
                .iter()
                .find(|p| asset.name.contains(p.as_str()))
                .map(|platform| (binaries, platform))
        });
        if let Some((binaries, platform)) = banca_match {
            let v = match channel {
                "stable" => version.map(|s| s.to_string()),
                _ => asset_version(&binaries.name, &asset.name),
            };
            if let Some(v) = v {
                plan.push(PlannedAsset {
                    asset_name: asset.name.clone(),
                    download_url: asset.download_url.clone(),
                    version: v,
                    destination: PlannedDestination::Banca {
                        platform: platform.clone(),
                    },
                });
            }
        }
    }
    plan
}

/// Entrada do livro-razão de entregas: a idempotência é por
/// (app, versão, SHA-256 do artefato).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DeliveredEntry {
    pub app: String,
    pub version: String,
    pub channel: String,
    pub asset_name: String,
    pub sha256: String,
}

/// Livro-razão persistido das redistribuições já feitas.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DeliveredLedger {
    pub entries: Vec<DeliveredEntry>,
}

impl DeliveredLedger {
    pub fn contains(&self, app: &str, version: &str, sha256: &str) -> bool {
        self.entries
            .iter()
            .any(|e| e.app == app && e.version == version && e.sha256 == sha256)
    }

    pub fn record(
        &mut self,
        app: &str,
        version: &str,
        channel: &str,
        asset_name: &str,
        sha256: &str,
    ) {
        if !self.contains(app, version, sha256) {
            self.entries.push(DeliveredEntry {
                app: app.to_string(),
                version: version.to_string(),
                channel: channel.to_string(),
                asset_name: asset_name.to_string(),
                sha256: sha256.to_string(),
            });
        }
    }

    /// Carrega o livro de um arquivo JSON; arquivo ausente é livro
    /// vazio (primeira redistribuição).
    pub fn load(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("Falha ao ler o livro de entregas {}: {}", path.display(), e))?;
        serde_json::from_str(&text)
            .map_err(|e| format!("Livro de entregas {} inválido: {}", path.display(), e))
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Falha ao criar {}: {}", parent.display(), e))?;
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Falha ao serializar o livro de entregas: {}", e))?;
        std::fs::write(path, text).map_err(|e| {
            format!(
                "Falha ao gravar o livro de entregas {}: {}",
                path.display(),
                e
            )
        })
    }
}

/// Sink da Banca para a redistribuição (porta + config).
pub struct BancaSink<'a> {
    pub store: &'a mut dyn BancaStore,
    pub cfg: &'a BancaConfig,
}

/// Relatório de uma redistribuição.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedistributeReport {
    pub release_tag: String,
    pub delivered: Vec<String>,
    pub skipped_already_delivered: Vec<String>,
}

/// Executa a redistribuição de uma release: baixa cada artefato
/// planejado, calcula o SHA-256, pula o que o livro já registra e
/// entrega o resto nos destinos declarados. `fetcher` baixa os bytes
/// de uma URL (produção: [`download_asset`]); os destinos são as
/// portas reais (Banca via `BancaStore`, Pratilera via config).
#[allow(clippy::too_many_arguments)]
pub fn redistribute(
    config: &DeliveryConfig,
    release: &GithubRelease,
    channel: &str,
    version: Option<&str>,
    ledger: &mut DeliveredLedger,
    fetcher: &dyn Fn(&str) -> Result<Vec<u8>, String>,
    mut banca: Option<&mut BancaSink>,
    pratilera: Option<&PratileraConfig>,
    scratch: &Path,
) -> Result<RedistributeReport, String> {
    let plan = plan_redistribution(config, release, channel, version);
    std::fs::create_dir_all(scratch).map_err(|e| {
        format!(
            "Falha ao criar o diretório de trabalho {}: {}",
            scratch.display(),
            e
        )
    })?;
    let banca_channel = if channel == "stable" {
        "stable"
    } else {
        "nightly"
    };
    let pratilera_channel = if channel == "stable" { "stable" } else { "dev" };

    let mut report = RedistributeReport {
        release_tag: release.tag_name.clone(),
        delivered: Vec::new(),
        skipped_already_delivered: Vec::new(),
    };

    for asset in &plan {
        let bytes = fetcher(&asset.download_url)?;
        let sha256 = super::r2::sha256_hex(&bytes);
        if ledger.contains(&config.project_name, &asset.version, &sha256) {
            report
                .skipped_already_delivered
                .push(asset.asset_name.clone());
            continue;
        }
        let file_path: PathBuf = scratch.join(&asset.asset_name);
        std::fs::write(&file_path, &bytes)
            .map_err(|e| format!("Falha ao gravar {}: {}", file_path.display(), e))?;
        match &asset.destination {
            PlannedDestination::Banca { platform } => {
                let sink = banca.as_deref_mut().ok_or_else(|| {
                    format!(
                        "ERR_GITHUB_ARTIFACTS_SINK_MISSING: o plano entrega '{}' na Banca, mas nenhum sink da Banca foi fornecido",
                        asset.asset_name
                    )
                })?;
                publish_binary_to_banca(
                    sink.store,
                    &file_path,
                    &config.project_name,
                    &asset.version,
                    banca_channel,
                    platform,
                    sink.cfg,
                    None,
                    &mut |_| {},
                )
                .map_err(|e| format!("Falha ao entregar '{}' na Banca: {}", asset.asset_name, e))?;
            }
            PlannedDestination::Pratilera => {
                let cfg = pratilera.ok_or_else(|| {
                    format!(
                        "ERR_GITHUB_ARTIFACTS_SINK_MISSING: o plano entrega '{}' na Pratilera, mas nenhuma config da Pratilera foi fornecida",
                        asset.asset_name
                    )
                })?;
                let app = config
                    .mobile
                    .as_ref()
                    .map(|m| m.name.clone())
                    .unwrap_or_else(|| config.project_name.clone());
                publish_apk(&file_path, &app, &asset.version, pratilera_channel, cfg).map_err(
                    |e| {
                        format!(
                            "Falha ao entregar '{}' na Pratilera: {}",
                            asset.asset_name, e
                        )
                    },
                )?;
            }
        }
        let _ = std::fs::remove_file(&file_path);
        ledger.record(
            &config.project_name,
            &asset.version,
            channel,
            &asset.asset_name,
            &sha256,
        );
        report.delivered.push(asset.asset_name.clone());
    }

    Ok(report)
}
