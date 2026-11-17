use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactConfig {
    pub target_prefix: String,
    pub public_base_url: String,
    pub force: bool,
}

impl Default for ArtifactConfig {
    fn default() -> Self {
        Self {
            target_prefix: "artifacts".to_string(),
            public_base_url: "https://artifacts.2lp.in".to_string(),
            force: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactPublishReport {
    pub app: String,
    pub version: String,
    pub object_key: String,
    pub public_url: String,
    pub content_type: String,
    pub sha256: String,
    pub size_bytes: u64,
}

pub fn build_artifact_object_key(prefix: &str, app: &str, version: &str, filename: &str) -> String {
    format!(
        "{}/{}/{}/{}",
        prefix.trim_matches('/'),
        app.trim_matches('/'),
        version.trim_matches('/'),
        filename.trim_matches('/')
    )
}

pub fn infer_content_type(filename: &str) -> &'static str {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        "application/gzip"
    } else if lower.ends_with(".zip") {
        "application/zip"
    } else if lower.ends_with(".json") {
        "application/json"
    } else if lower.ends_with(".txt") || lower.ends_with(".sha256") || lower.ends_with(".minisig") {
        "text/plain"
    } else if lower.ends_with(".xml") {
        "application/xml"
    } else if lower.ends_with(".pdf") {
        "application/pdf"
    } else {
        "application/octet-stream"
    }
}

pub fn publish_artifact(
    file_path: &Path,
    app: &str,
    version: &str,
    _channel: &str,
    config: &ArtifactConfig,
) -> Result<ArtifactPublishReport, Box<dyn std::error::Error>> {
    if !file_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Arquivo de artefato não encontrado",
        )
        .into());
    }

    let filename = file_path
        .file_name()
        .and_then(|f| f.to_str())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Nome de arquivo inválido"))?;

    let data = fs::read(file_path)?;
    let mut hasher = Sha256::new();
    hasher.update(&data);
    let sha256_hex = format!("{:x}", hasher.finalize());
    let size_bytes = data.len() as u64;

    let content_type = infer_content_type(filename).to_string();
    let object_key = build_artifact_object_key(&config.target_prefix, app, version, filename);
    let public_url = format!(
        "{}/{}",
        config.public_base_url.trim_end_matches('/'),
        object_key
    );

    Ok(ArtifactPublishReport {
        app: app.to_string(),
        version: version.to_string(),
        object_key,
        public_url,
        content_type,
        sha256: sha256_hex,
        size_bytes,
    })
}
