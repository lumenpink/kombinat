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

/// Lista arquivos de um pacote genérico na Gambi API.
pub fn list_gambi_package_files(
    gambi_base_url: &str,
    owner: &str,
    app: &str,
    version: &str,
    token: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let url = format!(
        "{}/api/v1/packages/{}/generic/{}/{}/files",
        gambi_base_url.trim_end_matches('/'),
        owner,
        app,
        version
    );
    let mut req = ureq::get(&url);
    if !token.is_empty() {
        req = req.header("Authorization", &format!("token {}", token));
    }
    let mut resp = req.call()?;
    let items: Vec<serde_json::Value> = resp.body_mut().read_json()?;
    Ok(items
        .into_iter()
        .filter_map(|v| {
            v.get("name")
                .and_then(|n| n.as_str())
                .map(|s| s.to_string())
        })
        .collect())
}

/// Orquestra entrega de `[binaries]` 100% orientada a R2 (sem commits no repo `banca`):
/// 1. Lista e baixa binários/tarballs dos Generic Packages da Gambi;
/// 2. Envia para `downloads/{app}/{channel}/{file}` e `downloads/{app}/{channel}-latest/{file}` no R2;
/// 3. Atualiza `downloads/catalog.json` direto no R2 aplicando retenção (`DELETE` dos expirados);
/// 4. Purga os arquivos da Gambi se `purge_gambi = true`.
#[allow(clippy::too_many_arguments)]
pub fn deliver_binaries_from_gambi(
    gambi_base_url: &str,
    owner: &str,
    app: &str,
    version: &str,
    channel: &str,
    purge_gambi: bool,
    max_allowed: usize,
    gambi_token: &str,
    r2_cfg: &BancaConfig,
) -> Result<usize, Box<dyn std::error::Error>> {
    let all_files = list_gambi_package_files(gambi_base_url, owner, app, version, gambi_token)?;
    let binary_files: Vec<String> = all_files
        .into_iter()
        .filter(|f| {
            !f.ends_with(".apk") && f != "site.tar.gz" && f != "book.tar.gz" && f != "dist.tar.gz"
        })
        .collect();

    if binary_files.is_empty() {
        return Ok(0);
    }

    let downloader = crate::cd::staging::StagingPackageDownloader::new(
        gambi_base_url,
        gambi_token,
        owner,
        app,
        version,
    );
    let tmp = tempfile::tempdir()?;

    // Carrega manifesto atual do R2 (ou cria vazio)
    let mut manifest: BancaManifest =
        match crate::cd::r2::r2_get_object(r2_cfg, "downloads/catalog.json")? {
            Some(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
            None => BancaManifest::default(),
        };

    let mut uploaded = 0usize;
    for filename in &binary_files {
        let local_path = downloader
            .download_to_dir(filename, tmp.path())
            .map_err(io::Error::other)?;
        let bytes = std::fs::read(&local_path)?;
        let sha256 = crate::cd::r2::sha256_hex(&bytes);
        let size_bytes = bytes.len() as u64;

        let versioned_key = format!("downloads/{}/{}/{}", app, channel, filename);
        let latest_key = format!("downloads/{}/{}-latest/{}", app, channel, filename);

        crate::cd::r2::r2_put_object(r2_cfg, &versioned_key, &bytes, "application/octet-stream")?;
        crate::cd::r2::r2_put_object(r2_cfg, &latest_key, &bytes, "application/octet-stream")?;

        let platform = if filename.contains("arm64") || filename.contains("aarch64") {
            "linux-arm64"
        } else if filename.contains("windows")
            || filename.ends_with(".exe")
            || filename.ends_with(".zip")
        {
            "windows-amd64"
        } else {
            "linux-amd64"
        };

        manifest.upsert_entry(BancaEntry {
            app: app.to_string(),
            version: version.to_string(),
            channel: channel.to_string(),
            platform: platform.to_string(),
            url: format!(
                "{}/{}",
                r2_cfg.public_base_url.trim_end_matches('/'),
                versioned_key
            ),
            sha256,
            size_bytes,
            published_at: chrono::Utc::now().to_rfc3339(),
        });

        if purge_gambi && !gambi_token.is_empty() {
            let _ = purge_gambi_staging(gambi_base_url, owner, app, version, filename, gambi_token);
        }
        uploaded += 1;
    }

    // Aplica retenção e remove objetos expirados direto no R2
    let (_kept, purged_keys) =
        apply_banca_retention_and_sync(&mut manifest, app, channel, max_allowed);
    for old_key in purged_keys {
        let _ = crate::cd::r2::r2_delete_object(r2_cfg, &old_key);
    }

    // Persiste downloads/catalog.json atualizado direto no R2
    let catalog_bytes = serde_json::to_vec_pretty(&manifest)?;
    crate::cd::r2::r2_put_object(
        r2_cfg,
        "downloads/catalog.json",
        &catalog_bytes,
        "application/json",
    )?;

    Ok(uploaded)
}

/// Chave canônica do manifesto central da Banca dentro do bucket.
pub const BANCA_MANIFEST_KEY: &str = "banca-artifacts/banca.json";

/// Porta de armazenamento de objetos da Banca (GOST-27: domínio puro,
/// comunicação por portas). Produção usa [`R2BancaStore`]; testes usam
/// fakes em memória que registram as operações.
pub trait BancaStore {
    fn put_object(
        &mut self,
        key: &str,
        data: &[u8],
        content_type: &str,
    ) -> Result<(), Box<dyn std::error::Error>>;
    fn get_object(&mut self, key: &str) -> Result<Option<Vec<u8>>, Box<dyn std::error::Error>>;
    fn delete_object(&mut self, key: &str) -> Result<bool, Box<dyn std::error::Error>>;
}

/// Adaptador de produção da [`BancaStore`] sobre o cliente R2/SigV4.
pub struct R2BancaStore<'a> {
    cfg: &'a BancaConfig,
}

impl<'a> R2BancaStore<'a> {
    pub fn new(cfg: &'a BancaConfig) -> Self {
        Self { cfg }
    }
}

impl BancaStore for R2BancaStore<'_> {
    fn put_object(
        &mut self,
        key: &str,
        data: &[u8],
        content_type: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        crate::cd::r2::r2_put_object(self.cfg, key, data, content_type)
    }
    fn get_object(&mut self, key: &str) -> Result<Option<Vec<u8>>, Box<dyn std::error::Error>> {
        crate::cd::r2::r2_get_object(self.cfg, key)
    }
    fn delete_object(&mut self, key: &str) -> Result<bool, Box<dyn std::error::Error>> {
        crate::cd::r2::r2_delete_object(self.cfg, key)
    }
}

/// Etapa da publicação na Banca, sinalizada **somente depois** de a
/// operação correspondente terminar. É o que autoriza o CLI a imprimir a
/// linha de OK da etapa (ticket #54: nenhuma linha de OK sem operação).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BancaStep {
    Uploaded { object_key: String, sha256: String },
    ManifestSynced { purged_objects: usize },
    GambiPurged,
    GambiPurgeSkipped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BancaPublishReport {
    pub object_key: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub manifest_key: String,
    pub purged_keys: Vec<String>,
    /// `None` = purga não pedida; `Some(true)` = purgada; `Some(false)` = pulada.
    pub gambi_purged: Option<bool>,
}

/// Publica um binário local na Banca de verdade:
/// 1. lê o arquivo e calcula o SHA-256;
/// 2. faz upload do objeto para a chave canônica;
/// 3. atualiza o manifesto `banca.json`, aplica a retenção do canal
///    deletando os objetos excedentes e regrava o manifesto;
/// 4. executa a purga na Gambi somente se um closure de purga for passado
///    (`Some(true)` = purgou, `Some(false)` = pulada, ex.: sem token).
///
/// Qualquer falha interrompe o fluxo propagando o erro, sem emitir os
/// eventos [`BancaStep`] das etapas não concluídas.
#[allow(clippy::too_many_arguments)]
pub fn publish_binary_to_banca(
    store: &mut dyn BancaStore,
    file_path: &std::path::Path,
    app: &str,
    version: &str,
    channel: &str,
    platform: &str,
    cfg: &BancaConfig,
    purge_gambi: Option<&dyn Fn() -> Result<bool, Box<dyn std::error::Error>>>,
    on_step: &mut dyn FnMut(BancaStep),
) -> Result<BancaPublishReport, Box<dyn std::error::Error>> {
    if !file_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Arquivo '{}' não encontrado", file_path.display()),
        )
        .into());
    }
    let filename = file_path
        .file_name()
        .map(|f| f.to_string_lossy().to_string())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Nome de arquivo inválido"))?;

    let bytes = std::fs::read(file_path)?;
    let sha256 = crate::cd::r2::sha256_hex(&bytes);
    let size_bytes = bytes.len() as u64;
    let object_key = build_banca_object_key(app, channel, &filename);

    store.put_object(&object_key, &bytes, "application/octet-stream")?;
    on_step(BancaStep::Uploaded {
        object_key: object_key.clone(),
        sha256: sha256.clone(),
    });

    let mut manifest: BancaManifest = match store.get_object(BANCA_MANIFEST_KEY)? {
        Some(raw) => serde_json::from_slice(&raw).unwrap_or_default(),
        None => BancaManifest::default(),
    };
    manifest.upsert_entry(BancaEntry {
        app: app.to_string(),
        version: version.to_string(),
        channel: channel.to_string(),
        platform: platform.to_string(),
        url: format!(
            "{}/{}",
            cfg.public_base_url.trim_end_matches('/'),
            object_key
        ),
        sha256: sha256.clone(),
        size_bytes,
        published_at: chrono::Utc::now().to_rfc3339(),
    });

    let max_allowed = if channel == "stable" {
        cfg.max_stable
    } else {
        cfg.max_nightly
    };
    let (_kept, purged_keys) =
        apply_banca_retention_and_sync(&mut manifest, app, channel, max_allowed);
    for old_key in &purged_keys {
        store.delete_object(old_key)?;
    }
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    store.put_object(BANCA_MANIFEST_KEY, &manifest_bytes, "application/json")?;
    on_step(BancaStep::ManifestSynced {
        purged_objects: purged_keys.len(),
    });

    let mut gambi_purged = None;
    if let Some(purge) = purge_gambi {
        let done = purge()?;
        gambi_purged = Some(done);
        on_step(if done {
            BancaStep::GambiPurged
        } else {
            BancaStep::GambiPurgeSkipped
        });
    }

    Ok(BancaPublishReport {
        object_key,
        sha256,
        size_bytes,
        manifest_key: BANCA_MANIFEST_KEY.to_string(),
        purged_keys,
        gambi_purged,
    })
}
