use serde::{Deserialize, Serialize};
use std::env;
use std::io;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BancaEntry {
    pub app: String,
    pub version: String,
    pub channel: String,
    pub platform: String,
    pub url: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub published_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BancaManifest {
    pub version: u32,
    pub updated_at: String,
    pub entries: Vec<BancaEntry>,
}

impl Default for BancaManifest {
    fn default() -> Self {
        Self {
            version: 1,
            updated_at: chrono::Utc::now().to_rfc3339(),
            entries: Vec::new(),
        }
    }
}

impl BancaManifest {
    pub fn upsert_entry(&mut self, entry: BancaEntry) {
        self.entries.retain(|e| {
            !(e.app == entry.app && e.version == entry.version && e.platform == entry.platform)
        });
        self.entries.push(entry);
        self.updated_at = chrono::Utc::now().to_rfc3339();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BancaConfig {
    pub endpoint: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub bucket: String,
    pub public_base_url: String,
    pub max_stable: usize,
    pub max_nightly: usize,
}

impl Default for BancaConfig {
    fn default() -> Self {
        Self {
            endpoint: "https://r2.cloudflarestorage.com".to_string(),
            access_key_id: String::new(),
            secret_access_key: String::new(),
            bucket: "banca-artifacts".to_string(),
            public_base_url: "https://banca.2lp.in".to_string(),
            max_stable: 5,
            max_nightly: 10,
        }
    }
}

impl BancaConfig {
    pub fn from_env() -> Self {
        let mut cfg = Self::default();
        if let Ok(account_id) = env::var("R2_ACCOUNT_ID") {
            cfg.endpoint = format!("https://{}.r2.cloudflarestorage.com", account_id);
        }
        if let Ok(endpoint) = env::var("R2_ENDPOINT") {
            cfg.endpoint = endpoint;
        }
        if let Ok(key) = env::var("R2_ACCESS_KEY_ID") {
            cfg.access_key_id = key;
        }
        if let Ok(secret) = env::var("R2_SECRET_ACCESS_KEY") {
            cfg.secret_access_key = secret;
        }
        if let Ok(bucket) = env::var("R2_BUCKET_NAME") {
            cfg.bucket = bucket;
        }
        if let Ok(base_url) = env::var("R2_PUBLIC_BASE_URL") {
            cfg.public_base_url = base_url;
        }
        cfg
    }
}

pub fn build_banca_object_key(app: &str, channel: &str, filename: &str) -> String {
    format!("banca-artifacts/{}/{}/{}", app, channel, filename)
}

/// Aplica política de retenção no manifesto da Banca e retorna (mantidos, chaves_de_objeto_a_purgar)
pub fn apply_banca_retention_and_sync(
    manifest: &mut BancaManifest,
    app: &str,
    channel: &str,
    max_allowed: usize,
) -> (Vec<BancaEntry>, Vec<String>) {
    let mut matching_entries: Vec<BancaEntry> = manifest
        .entries
        .iter()
        .filter(|e| e.app == app && e.channel == channel)
        .cloned()
        .collect();

    if matching_entries.len() <= max_allowed {
        let keys_to_purge = Vec::new();
        return (matching_entries, keys_to_purge);
    }

    let excess = matching_entries.len() - max_allowed;
    let to_purge = matching_entries.drain(0..excess).collect::<Vec<_>>();

    let purged_keys: Vec<String> = to_purge
        .iter()
        .map(|e| {
            let filename = e.url.split('/').next_back().unwrap_or("artifact");
            build_banca_object_key(&e.app, &e.channel, filename)
        })
        .collect();

    let purged_versions: Vec<String> = to_purge.into_iter().map(|e| e.version).collect();

    manifest.entries.retain(|e| {
        !(e.app == app && e.channel == channel && purged_versions.contains(&e.version))
    });

    manifest.updated_at = chrono::Utc::now().to_rfc3339();

    (matching_entries, purged_keys)
}

/// Emite DELETE na API de pacotes da Gambi para purgar o artefato efêmero de staging
pub fn purge_gambi_staging(
    gambi_base_url: &str,
    owner: &str,
    app: &str,
    version: &str,
    filename: &str,
    token: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    let url = format!(
        "{}/api/packages/{}/generic/{}/{}/{}",
        gambi_base_url.trim_end_matches('/'),
        owner,
        app,
        version,
        filename
    );

    let res = ureq::delete(&url)
        .header("Authorization", &format!("token {}", token))
        .call();

    match res {
        Ok(resp) => {
            let code = resp.status().as_u16();
            Ok(code == 204 || code == 200 || code == 404)
        }
        Err(e) => Err(io::Error::other(format!("Falha ao purgar pacote na Gambi: {}", e)).into()),
    }
}
