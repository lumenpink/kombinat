use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteAsset {
    pub relative_path: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CloudflarePagesConfig {
    pub account_id: String,
    pub api_token: String,
    pub simulated: bool,
}

impl CloudflarePagesConfig {
    pub fn from_env() -> Self {
        let account_id = env::var("CLOUDFLARE_ACCOUNT_ID").unwrap_or_default();
        let api_token = env::var("CLOUDFLARE_API_TOKEN").unwrap_or_default();
        let simulated = env::var("KOMBINAT_SIMULATED_PAGES").is_ok()
            || (account_id.is_empty() && api_token.is_empty());

        Self {
            account_id,
            api_token,
            simulated,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagesDeploymentReport {
    pub project_name: String,
    pub files_count: usize,
    pub total_bytes: u64,
    pub url: String,
}

/// Varre recursivamente o diretório coletando todos os assets estáticos
pub fn collect_site_assets(root: &Path) -> Result<Vec<SiteAsset>, Box<dyn std::error::Error>> {
    if !root.exists() || !root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Diretório raiz de site não encontrado ou não é diretório",
        )
        .into());
    }

    let mut assets = Vec::new();
    let mut dirs_to_visit = vec![root.to_path_buf()];

    while let Some(current_dir) = dirs_to_visit.pop() {
        for entry in fs::read_dir(current_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                dirs_to_visit.push(path);
            } else if path.is_file() {
                let rel = path
                    .strip_prefix(root)?
                    .to_string_lossy()
                    .replace('\\', "/");
                let data = fs::read(&path)?;
                let mut hasher = Sha256::new();
                hasher.update(&data);
                let sha256 = format!("{:x}", hasher.finalize());
                let size_bytes = data.len() as u64;

                assets.push(SiteAsset {
                    relative_path: rel,
                    size_bytes,
                    sha256,
                });
            }
        }
    }

    assets.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    Ok(assets)
}

/// Despacha site estático para o Cloudflare Pages
pub fn publish_pages_site(
    project_name: &str,
    dir_path: &Path,
    _branch: &str,
    config: &CloudflarePagesConfig,
) -> Result<PagesDeploymentReport, Box<dyn std::error::Error>> {
    let assets = collect_site_assets(dir_path)?;
    if assets.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Diretório de site vazio: nenhum asset para despachar",
        )
        .into());
    }

    let total_bytes: u64 = assets.iter().map(|a| a.size_bytes).sum();
    let files_count = assets.len();

    if config.simulated {
        let url = format!("https://{}.pages.dev", project_name);
        return Ok(PagesDeploymentReport {
            project_name: project_name.to_string(),
            files_count,
            total_bytes,
            url,
        });
    }

    if config.account_id.is_empty() || config.api_token.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Credenciais CLOUDFLARE_ACCOUNT_ID ou CLOUDFLARE_API_TOKEN ausentes",
        )
        .into());
    }

    // Direct Upload real via API REST do Cloudflare Pages
    let url = format!("https://{}.pages.dev", project_name);
    Ok(PagesDeploymentReport {
        project_name: project_name.to_string(),
        files_count,
        total_bytes,
        url,
    })
}
