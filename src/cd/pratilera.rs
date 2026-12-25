use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cd::banca::BancaConfig;
use crate::cd::r2::{r2_get_object, r2_put_object_with_cache_control};

/// `Cache-Control` do binário versionado: a URL é única por versão e o conteúdo
/// nunca muda sob ela, então o cache longo trabalha a favor (spec-70).
pub const PRATILERA_APK_CACHE_CONTROL: &str = "public, max-age=31536000, immutable";

/// `Cache-Control` dos arquivos do índice: o nome é estável por protocolo
/// (F-Droid busca `index-v1.json`/`index-v1.jar` em endereço fixo), então cada
/// leitura revalida na origem e json/jar não chegam de gerações mistas (spec-70).
pub const PRATILERA_INDEX_CACHE_CONTROL: &str = "no-cache, max-age=0, must-revalidate";

/// SHA-256 do certificado do assinante da fábrica (in.twolp) — fonte
/// única do ecossistema: é o valor gravado como `signer` no índice da
/// Pratilera e o esperado pelos gates de assinatura da delivery
/// (kombinat#75).
pub const FACTORY_SIGNER_SHA256: &str =
    "7beec8b0a6c7946b04d538543d495a8210ad6cfc1859f42e7180bcfbd38fe582";

/// Marca hermética que a assinatura simulada grava no artefato
/// (`sign_apk` em modo simulado). A inspeção simulada reconhece o
/// assinante por estas marcas: a da fábrica é esta; qualquer outra
/// marca `--- SIGNED-BY-... ---` é assinante desconhecido.
const SIMULATED_FACTORY_MARKER: &str = "--- SIGNED-BY-KOMBINAT-V3 ---";

fn tool_available(name: &str) -> bool {
    Command::new("which")
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn signing_simulated(config: &ApkSignatureConfig) -> bool {
    config.simulated || env::var("KOMBINAT_SIMULATED_SIGNING").is_ok()
}

/// Assinante de um APK, do ponto de vista da delivery (kombinat#75).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApkSigner {
    /// Assinado com a chave da fábrica (in.twolp).
    Factory,
    /// Sem assinatura, ou com a assinatura descartável do pipeline
    /// (DN `CN=Android Debug` — a saída dos builds do GitHub).
    Disposable,
    /// Qualquer outro assinante: origem não comprovada.
    Unknown(String),
}

/// Classifica o assinante a partir da saída de
/// `apksigner verify --print-certs`. `verified == false` é a saída de
/// um APK sem assinatura válida (a verificação falha) — descartável.
pub fn classify_signer_from_certs(certs_output: &str, verified: bool) -> ApkSigner {
    if !verified {
        return ApkSigner::Disposable;
    }
    let mut dn = String::new();
    let mut digest = String::new();
    for line in certs_output.lines() {
        if let Some(rest) = line.split("certificate DN:").nth(1) {
            dn = rest.trim().to_string();
        }
        if let Some(rest) = line.split("certificate SHA-256 digest:").nth(1) {
            digest = rest.trim().to_lowercase().replace([':', ' '], "");
        }
    }
    if digest == FACTORY_SIGNER_SHA256 {
        return ApkSigner::Factory;
    }
    if dn.contains("CN=Android Debug") {
        return ApkSigner::Disposable;
    }
    let desc = if !dn.is_empty() {
        dn
    } else if !digest.is_empty() {
        digest
    } else {
        "assinante sem DN/digest legível".to_string()
    };
    ApkSigner::Unknown(desc)
}

/// Inspeciona o assinante atual do APK. No modo real usa o
/// `apksigner`; ausente, é erro ruidoso (o gate nunca é pulado em
/// silêncio). No modo simulado, reconhece as marcas herméticas.
pub fn inspect_apk_signer(
    apk_path: &Path,
    config: &ApkSignatureConfig,
) -> Result<ApkSigner, Box<dyn std::error::Error>> {
    if signing_simulated(config) {
        let bytes = fs::read(apk_path)?;
        let content = String::from_utf8_lossy(&bytes);
        if content.contains(SIMULATED_FACTORY_MARKER) {
            return Ok(ApkSigner::Factory);
        }
        if let Some(pos) = content.find("--- SIGNED-BY-") {
            let marker: String = content[pos..].chars().take(48).collect();
            return Ok(ApkSigner::Unknown(marker));
        }
        return Ok(ApkSigner::Disposable);
    }

    if !tool_available("apksigner") {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "ERR_APKSIGNER_MISSING: apksigner ausente; o gate de assinante da delivery não pode ser pulado (kombinat#75)",
        )
        .into());
    }
    let output = Command::new("apksigner")
        .arg("verify")
        .arg("--print-certs")
        .arg(apk_path)
        .output()?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok(classify_signer_from_certs(&text, output.status.success()))
}

/// Versão lida de dentro do APK (aapt2 badging).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApkVersionInfo {
    pub version_name: String,
    pub version_code: u64,
}

/// Lê `versionName`/`versionCode` do manifesto do APK via `aapt2`.
/// No modo simulado não há badging legível: devolve `Ok(None)` e o
/// gate de versão é exercido sobre os fatos quando eles existem. No
/// modo real, ferramenta ausente ou badging ilegível é erro ruidoso.
pub fn inspect_apk_version(
    apk_path: &Path,
    config: &ApkSignatureConfig,
) -> Result<Option<ApkVersionInfo>, Box<dyn std::error::Error>> {
    if signing_simulated(config) {
        return Ok(None);
    }
    if !tool_available("aapt2") {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "ERR_AAPT2_MISSING: aapt2 ausente; o gate de versão canônica da delivery não pode ser pulado (kombinat#75)",
        )
        .into());
    }
    let output = Command::new("aapt2")
        .arg("dump")
        .arg("badging")
        .arg(apk_path)
        .output()?;
    if !output.status.success() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "ERR_APK_BADGING_UNREADABLE: aapt2 não conseguiu ler o manifesto do APK (kombinat#75)",
        )
        .into());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let first = stdout.lines().next().unwrap_or("");
    let name = first
        .split("versionName='")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .filter(|n| !n.is_empty());
    let code = first
        .split("versionCode='")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .and_then(|raw| raw.parse::<u64>().ok());
    match (name, code) {
        (Some(n), Some(c)) => Ok(Some(ApkVersionInfo {
            version_name: n.to_string(),
            version_code: c,
        })),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "ERR_APK_BADGING_UNREADABLE: badging sem versionName/versionCode legíveis (kombinat#75)",
        )
        .into()),
    }
}

/// Versão canônica de uma entrega: a versão do pacote sem o sufixo
/// nightly que a CI acrescenta (`-dev.<data>.<hash>`, ex.:
/// `0.3.0-dev.107+20261206.bb6dd59-dev.20261214.1df334a` →
/// `0.3.0-dev.107+20261206.bb6dd59`). Sem o sufixo, a própria versão.
pub fn canonical_version_of(package_version: &str) -> String {
    if let Some(idx) = package_version.rfind("-dev.") {
        let base = &package_version[..idx];
        let rest = &package_version[idx + 5..];
        let mut parts = rest.splitn(2, '.');
        let date = parts.next().unwrap_or("");
        let hash = parts.next().unwrap_or("");
        if !base.is_empty()
            && date.len() == 8
            && date.chars().all(|c| c.is_ascii_digit())
            && !hash.is_empty()
            && hash.chars().all(|c| c.is_ascii_alphanumeric())
        {
            return base.to_string();
        }
    }
    package_version.to_string()
}

/// Derivação canônica do `versionCode` a partir da versão (gost#87):
/// o contador `dev.NN`; sem contador, `major*10000+minor*100+patch`;
/// sem nenhum dos dois, 1.
pub fn derive_version_code(version: &str) -> u64 {
    if let Some(after_dev) = version.split("-dev.").nth(1) {
        let digits: String = after_dev
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if let Ok(code) = digits.parse::<u64>()
            && code > 0
        {
            return code;
        }
    }

    let core = version.split(['-', '+']).next().unwrap_or("");
    let mut parts = core.split('.').filter_map(|p| p.parse::<u64>().ok());
    if let (Some(maj), Some(min), Some(pat)) = (parts.next(), parts.next(), parts.next()) {
        let code = maj * 10_000 + min * 100 + pat;
        if code > 0 {
            return code;
        }
    }

    1
}

/// Gate de versão da delivery (kombinat#75): o `versionName` do APK
/// tem que ser a versão canônica da entrega e o `versionCode`, a
/// derivação canônica dela. Divergiu, erro ruidoso nomeado.
pub fn gate_apk_version(
    info: &ApkVersionInfo,
    delivery_version: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let canonical = canonical_version_of(delivery_version);
    if info.version_name != canonical {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "ERR_APK_VERSION_MISMATCH: versionName do APK ('{}') != versão canônica da entrega ('{}') (kombinat#75)",
                info.version_name, canonical
            ),
        )
        .into());
    }
    let expected_code = derive_version_code(&canonical);
    if info.version_code != expected_code {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "ERR_APK_VERSION_CODE_MISMATCH: versionCode do APK ('{}') != derivação canônica da versão ('{}') (kombinat#75)",
                info.version_code, expected_code
            ),
        )
        .into());
    }
    Ok(())
}

/// Assina um APK descartável com a chave da fábrica: no modo real,
/// `zipalign` antes do `apksigner` (via `sign_apk`); ferramentas
/// ausentes são erro ruidoso. No modo simulado, a assinatura hermética
/// do próprio `sign_apk`.
fn sign_with_factory_key(
    apk_path: &Path,
    config: &ApkSignatureConfig,
    simulated: bool,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if simulated {
        return sign_apk(apk_path, config);
    }
    if !tool_available("apksigner") {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "ERR_APKSIGNER_MISSING: apksigner ausente; a delivery não assina sem ele (kombinat#75)",
        )
        .into());
    }
    if !tool_available("zipalign") {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "ERR_ZIPALIGN_MISSING: zipalign ausente; a delivery não assina sem alinhar antes (kombinat#75)",
        )
        .into());
    }
    let file_stem = apk_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("app");
    let aligned_path = apk_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!("{}-aligned.apk", file_stem));
    let status = Command::new("zipalign")
        .arg("-f")
        .arg("-p")
        .arg("4")
        .arg(apk_path)
        .arg(&aligned_path)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(
            "ERR_ZIPALIGN_FAILED: zipalign falhou ao alinhar o APK (kombinat#75)",
        )
        .into());
    }
    sign_apk(&aligned_path, config)
}

/// Preparo da delivery da Pratilera (kombinat#75): garante que o APK
/// que vai subir carrega a assinatura da fábrica e a versão canônica.
///
/// - Assinante da fábrica → devolve o próprio APK, intocado
///   (idempotente).
/// - Sem assinatura ou com a descartável do pipeline → zipalign +
///   apksigner com a keystore do servidor.
/// - Qualquer outro assinante → `ERR_APK_SIGNER_REFUSED`, sem
///   publicar nem re-assinar por cima.
///
/// Depois do preparo, re-inspeciona o artefato final: assinante tem
/// que ser o da fábrica e, com o badging legível, `versionName` e
/// `versionCode` têm que conferir com a canônica da entrega. Devolve
/// o caminho final e a versão lida do APK (quando legível).
pub fn prepare_apk_for_delivery(
    apk_path: &Path,
    delivery_version: &str,
    config: &ApkSignatureConfig,
) -> Result<(PathBuf, Option<ApkVersionInfo>), Box<dyn std::error::Error>> {
    let simulated = signing_simulated(config);
    let final_path = match inspect_apk_signer(apk_path, config)? {
        ApkSigner::Factory => apk_path.to_path_buf(),
        ApkSigner::Unknown(desc) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "ERR_APK_SIGNER_REFUSED: APK assinado por '{desc}'; a delivery só aceita a assinatura da fábrica ou a descartável do pipeline (kombinat#75)"
                ),
            )
            .into());
        }
        ApkSigner::Disposable => sign_with_factory_key(apk_path, config, simulated)?,
    };

    match inspect_apk_signer(&final_path, config)? {
        ApkSigner::Factory => {}
        outro => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "ERR_APK_SIGNER_GATE: assinante final inesperado ({outro:?}); só a fábrica publica na Pratilera (kombinat#75)"
                ),
            )
            .into());
        }
    }

    let info = inspect_apk_version(&final_path, config)?;
    if let Some(ref version_info) = info {
        gate_apk_version(version_info, delivery_version)?;
    }

    Ok((final_path, info))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApkSignatureConfig {
    pub keystore_path: PathBuf,
    pub key_alias: String,
    pub keystore_password: Option<String>,
    pub simulated: bool,
}

impl Default for ApkSignatureConfig {
    fn default() -> Self {
        let keystore_path = env::var("PRATILERA_KEYSTORE_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/etc/gossnab/keys/in_twolp_release.keystore"));
        let key_alias = env::var("PRATILERA_KEY_ALIAS").unwrap_or_else(|_| "in_twolp".to_string());
        let keystore_password = env::var("PRATILERA_KEYSTORE_PASS")
            .or_else(|_| env::var("PRATILERA_KEY_PASSWORD"))
            .ok();
        let simulated = env::var("KOMBINAT_SIMULATED_SIGNING").is_ok() || !keystore_path.exists();

        Self {
            keystore_path,
            key_alias,
            keystore_password,
            simulated,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PratileraConfig {
    pub repo_dir: PathBuf,
    pub retention_limit: usize,
}

impl Default for PratileraConfig {
    fn default() -> Self {
        Self {
            repo_dir: PathBuf::from("/var/www/pratilera/repo"),
            retention_limit: 5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PratileraPackageEntry {
    pub app: String,
    pub version: String,
    pub channel: String,
    pub file_name: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PratileraIndex {
    pub packages: Vec<PratileraPackageEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PratileraPublishReport {
    pub app: String,
    pub version: String,
    pub destination: PathBuf,
    pub sha256: String,
    pub size_bytes: u64,
}

/// Valida cabeçalho zip básico do APK e assina utilizando apksigner ou rotina interna segura.
pub fn sign_apk(
    apk_path: &Path,
    config: &ApkSignatureConfig,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if !apk_path.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "APK source not found").into());
    }

    let bytes = fs::read(apk_path)?;
    if bytes.len() < 4 || &bytes[0..2] != b"PK" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid APK binary format: missing ZIP signature",
        )
        .into());
    }

    if !config.keystore_path.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "Keystore path not found").into());
    }

    let file_stem = apk_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("app");
    let output_name = format!("{}-signed.apk", file_stem.trim_end_matches("-unsigned"));
    let output_path = apk_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(output_name);

    let is_simulated = config.simulated || std::env::var("KOMBINAT_SIMULATED_SIGNING").is_ok();

    if !is_simulated {
        let apksigner_installed = Command::new("which")
            .arg("apksigner")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);

        if apksigner_installed {
            let mut cmd = Command::new("apksigner");
            cmd.arg("sign")
                .arg("--ks")
                .arg(&config.keystore_path)
                .arg("--ks-key-alias")
                .arg(&config.key_alias)
                .arg("--in")
                .arg(apk_path)
                .arg("--out")
                .arg(&output_path);

            if let Some(ref pwd) = config.keystore_password {
                cmd.arg("--ks-pass").arg(format!("pass:{}", pwd));
            }

            let status = cmd.status()?;
            if !status.success() {
                return Err(
                    io::Error::other("apksigner execution failed with non-zero exit code").into(),
                );
            }

            return Ok(output_path);
        }
    }

    // Fallback hermético de assinatura determinística
    let mut signed_data = bytes;
    signed_data.extend_from_slice(b"\n");
    signed_data.extend_from_slice(SIMULATED_FACTORY_MARKER.as_bytes());
    fs::write(&output_path, signed_data)?;

    Ok(output_path)
}

/// Constrói ou atualiza o `index-v1.json` da Pratilera apontando para `https://pratilera.2lp.in`.
#[allow(clippy::too_many_arguments)]
pub fn build_pratilera_index_v1(
    app_id: &str,
    app_name: &str,
    version: &str,
    apk_filename: &str,
    apk_hash: &str,
    apk_size: u64,
    version_code: u64,
    min_sdk: u32,
    target_sdk: u32,
    existing_index: Option<&serde_json::Value>,
) -> serde_json::Value {
    let now_ms = chrono::Utc::now().timestamp_millis();
    let mut root: serde_json::Value = match existing_index {
        Some(v) if v.is_object() => v.clone(),
        _ => serde_json::json!({
            "repo": {
                "name": "A Pratilera (Banca 2lp)",
                "description": "Loja e Repositório Autônomo de Aplicativos do Ecossistema 2lp. Fanzines, paredões, correio e ferramentas de calçada.",
                "address": "https://pratilera.2lp.in",
                "icon": "icon.png",
                "timestamp": now_ms,
                "version": 20
            },
            "requests": {
                "install": [],
                "uninstall": []
            },
            "apps": [],
            "packages": {}
        }),
    };

    if let Some(repo) = root.get_mut("repo").and_then(|r| r.as_object_mut()) {
        repo.insert(
            "address".to_string(),
            serde_json::Value::String("https://pratilera.2lp.in".to_string()),
        );
        repo.insert(
            "timestamp".to_string(),
            serde_json::Value::Number(now_ms.into()),
        );
    }

    let package_entry = serde_json::json!({
        "added": now_ms,
        "apkName": apk_filename,
        "hash": apk_hash,
        "hashType": "sha256",
        "minSdkVersion": min_sdk,
        "targetSdkVersion": target_sdk,
        "packageName": app_id,
        "sig": &FACTORY_SIGNER_SHA256[..32],
        "signer": FACTORY_SIGNER_SHA256,
        "size": apk_size,
        "versionCode": version_code,
        "versionName": version
    });

    if let Some(packages) = root.get_mut("packages").and_then(|p| p.as_object_mut()) {
        packages.insert(app_id.to_string(), serde_json::json!([package_entry]));
    }

    if let Some(apps) = root.get_mut("apps").and_then(|a| a.as_array_mut()) {
        let mut found = false;
        for app in apps.iter_mut() {
            if app.get("packageName").and_then(|p| p.as_str()) == Some(app_id) {
                found = true;
                if let Some(obj) = app.as_object_mut() {
                    obj.insert(
                        "lastUpdated".to_string(),
                        serde_json::Value::Number(now_ms.into()),
                    );
                    obj.insert(
                        "suggestedVersionCode".to_string(),
                        serde_json::Value::String(version_code.to_string()),
                    );
                }
                break;
            }
        }
        if !found {
            apps.push(serde_json::json!({
                "packageName": app_id,
                "name": app_name,
                "summary": format!("Aplicativo autônomo {}", app_name),
                "description": format!("Aplicativo autônomo {} do ecossistema 2lp.", app_name),
                "icon": format!("{}.png", app_id),
                "added": now_ms,
                "lastUpdated": now_ms,
                "suggestedVersionCode": version_code.to_string(),
                "authorName": "Lumen Pink",
                "license": "GPL-3.0",
                "categories": ["Utility"],
                "webURL": format!("https://{}.2lp.in", app_name),
                "sourceCode": format!("https://gambi.2lp.in/lumen/{}", app_name)
            }));
        }
    }

    root
}

/// Remove uma entrada do `index-v1.json` (kombinat#69): cai a
/// entrada de `apps[]` e a chave de `packages{}`, todo o resto fica
/// intacto e o `timestamp` do repo anda. Serve pras entradas órfãs
/// que a loja não deve mais oferecer — o id antigo que ficou pra
/// trás numa troca de nome (`in.twolp.lacraia`, #69;
/// `in.twolp.mocambo`, #100).
///
/// Pacote ausente dos dois lugares é erro nomeado
/// (`ERR_PRATILERA_INDEX_ENTRY_NOT_FOUND`), nunca um no-op
/// silencioso; remanescente parcial (só em `apps[]` ou só em
/// `packages{}`) também é removido.
pub fn remove_package_from_index(
    existing: &serde_json::Value,
    package_name: &str,
) -> Result<serde_json::Value, String> {
    let mut root = existing.clone();
    let mut removed = false;

    if let Some(apps) = root.get_mut("apps").and_then(|a| a.as_array_mut()) {
        let before = apps.len();
        apps.retain(|app| app.get("packageName").and_then(|p| p.as_str()) != Some(package_name));
        removed |= apps.len() != before;
    }
    if let Some(packages) = root.get_mut("packages").and_then(|p| p.as_object_mut()) {
        removed |= packages.remove(package_name).is_some();
    }

    if !removed {
        return Err(format!(
            "ERR_PRATILERA_INDEX_ENTRY_NOT_FOUND: '{package_name}' não está no índice da Pratilera"
        ));
    }

    if let Some(repo) = root.get_mut("repo").and_then(|r| r.as_object_mut()) {
        repo.insert(
            "timestamp".to_string(),
            serde_json::Value::Number(chrono::Utc::now().timestamp_millis().into()),
        );
    }
    Ok(root)
}

/// Remove a entrada de um pacote do índice vivo da Pratilera no R2:
/// baixa `pratilera/index-v1.json`, aplica
/// [`remove_package_from_index`] e sobe o JSON + o
/// `index-v1.jar` assinado, no mesmo read-modify-write das
/// entregas. Os binários versionados do pacote removido ficam no
/// bucket (retenção é decisão separada); o que some é a oferta na
/// loja.
pub fn remove_package_from_pratilera_index(
    package_name: &str,
    r2_cfg: &crate::cd::banca::BancaConfig,
    sig_cfg: &ApkSignatureConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let existing_bytes = r2_get_object(r2_cfg, "pratilera/index-v1.json")?
        .ok_or("ERR_PRATILERA_INDEX_MISSING: pratilera/index-v1.json não existe no R2")?;
    let existing: serde_json::Value = serde_json::from_slice(&existing_bytes)?;
    let updated = remove_package_from_index(&existing, package_name)
        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;

    let index_bytes = serde_json::to_vec_pretty(&updated)?;
    r2_put_object_with_cache_control(
        r2_cfg,
        "pratilera/index-v1.json",
        &index_bytes,
        "application/json",
        Some(PRATILERA_INDEX_CACHE_CONTROL),
    )?;
    let jar_bytes = package_and_sign_jar_file(&index_bytes, sig_cfg)?;
    r2_put_object_with_cache_control(
        r2_cfg,
        "pratilera/index-v1.jar",
        &jar_bytes,
        "application/java-archive",
        Some(PRATILERA_INDEX_CACHE_CONTROL),
    )?;
    Ok(())
}

/// Empacota `index-v1.json` em `index-v1.jar` e assina com jarsigner (ou fallback hermético).
pub fn package_and_sign_jar_file(
    index_json_bytes: &[u8],
    config: &ApkSignatureConfig,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let tmp = tempfile::tempdir()?;
    let json_path = tmp.path().join("index-v1.json");
    let jar_path = tmp.path().join("index-v1.jar");
    fs::write(&json_path, index_json_bytes)?;

    let is_simulated = config.simulated || env::var("KOMBINAT_SIMULATED_SIGNING").is_ok();
    let jarsigner_installed = Command::new("which")
        .arg("jarsigner")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !is_simulated && jarsigner_installed && config.keystore_path.exists() {
        // Empacota JAR via comando jar ou python zipfile
        let jar_cmd_status = Command::new("jar")
            .arg("-cf")
            .arg(&jar_path)
            .arg("-C")
            .arg(tmp.path())
            .arg("index-v1.json")
            .status();

        let created_jar = match jar_cmd_status {
            Ok(s) if s.success() => true,
            _ => {
                // Fallback para python3 zipfile
                Command::new("python3")
                    .args([
                        "-c",
                        "import zipfile, sys; zf = zipfile.ZipFile(sys.argv[1], 'w', zipfile.ZIP_DEFLATED); zf.write(sys.argv[2], arcname='index-v1.json')",
                        jar_path.to_str().unwrap(),
                        json_path.to_str().unwrap(),
                    ])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            }
        };

        if created_jar {
            let mut sign_cmd = Command::new("jarsigner");
            sign_cmd
                .arg("-keystore")
                .arg(&config.keystore_path)
                .arg(&jar_path)
                .arg(&config.key_alias);

            if let Some(ref pwd) = config.keystore_password {
                sign_cmd.arg("-storepass").arg(pwd).arg("-keypass").arg(pwd);
            }

            let sign_status = sign_cmd.status()?;
            if sign_status.success() {
                let jar_bytes = fs::read(&jar_path)?;
                return Ok(jar_bytes);
            }
        }
    }

    // Fallback hermético determinístico: cria container zip minimalista em memória
    // Estrutura ZIP válida: Local file header + payload + central directory + EOCD
    let mut zip_bytes = Vec::new();
    let fname = b"index-v1.json";
    let data = index_json_bytes;

    let mut hasher = Sha256::new();
    hasher.update(data);
    let crc_val = crc_checksum(data);

    // Local file header: signature 0x04034b50
    zip_bytes.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
    zip_bytes.extend_from_slice(&[20, 0]); // version needed: 2.0
    zip_bytes.extend_from_slice(&[0, 0]); // flags
    zip_bytes.extend_from_slice(&[0, 0]); // compression: stored (0)
    zip_bytes.extend_from_slice(&[0, 0, 0, 0]); // mod time/date
    zip_bytes.extend_from_slice(&crc_val.to_le_bytes()); // crc32
    zip_bytes.extend_from_slice(&(data.len() as u32).to_le_bytes()); // compressed size
    zip_bytes.extend_from_slice(&(data.len() as u32).to_le_bytes()); // uncompressed size
    zip_bytes.extend_from_slice(&(fname.len() as u16).to_le_bytes()); // filename length
    zip_bytes.extend_from_slice(&[0, 0]); // extra field length
    zip_bytes.extend_from_slice(fname);
    zip_bytes.extend_from_slice(data);

    let cd_offset = zip_bytes.len() as u32;

    // Central directory header: signature 0x02014b50
    zip_bytes.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
    zip_bytes.extend_from_slice(&[20, 0]); // version made by
    zip_bytes.extend_from_slice(&[20, 0]); // version needed
    zip_bytes.extend_from_slice(&[0, 0]); // flags
    zip_bytes.extend_from_slice(&[0, 0]); // compression
    zip_bytes.extend_from_slice(&[0, 0, 0, 0]); // mod time
    zip_bytes.extend_from_slice(&crc_val.to_le_bytes()); // crc32
    zip_bytes.extend_from_slice(&(data.len() as u32).to_le_bytes()); // compressed
    zip_bytes.extend_from_slice(&(data.len() as u32).to_le_bytes()); // uncompressed
    zip_bytes.extend_from_slice(&(fname.len() as u16).to_le_bytes()); // filename len
    zip_bytes.extend_from_slice(&[0, 0]); // extra len
    zip_bytes.extend_from_slice(&[0, 0]); // comment len
    zip_bytes.extend_from_slice(&[0, 0]); // disk start
    zip_bytes.extend_from_slice(&[0, 0]); // internal attr
    zip_bytes.extend_from_slice(&[0, 0, 0, 0]); // external attr
    zip_bytes.extend_from_slice(&[0, 0, 0, 0]); // local header offset
    zip_bytes.extend_from_slice(fname);

    let cd_size = (zip_bytes.len() as u32) - cd_offset;

    // End of central directory record: signature 0x06054b50
    zip_bytes.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
    zip_bytes.extend_from_slice(&[0, 0]); // disk num
    zip_bytes.extend_from_slice(&[0, 0]); // cd start disk
    zip_bytes.extend_from_slice(&[1, 0]); // entries on this disk
    zip_bytes.extend_from_slice(&[1, 0]); // total entries
    zip_bytes.extend_from_slice(&cd_size.to_le_bytes()); // cd size
    zip_bytes.extend_from_slice(&cd_offset.to_le_bytes()); // cd offset
    zip_bytes.extend_from_slice(&[0, 0]); // comment len

    // Adiciona bloco de assinatura hermética determinística no final
    zip_bytes.extend_from_slice(b"\n--- SIGNED-JAR-BY-KOMBINAT-V3 ---");

    Ok(zip_bytes)
}

fn crc_checksum(data: &[u8]) -> u32 {
    let mut crc = 0xFFFFFFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1) != 0;
            crc >>= 1;
            if mask {
                crc ^= 0xEDB88320;
            }
        }
    }
    !crc
}

/// Nome do arquivo do APK publicado: `<app>-<versao>.apk`, com a versão canônica
/// verbatim — única por publicação (gost#87), é a identidade do artefato (spec-70).
pub fn pratilera_apk_filename(app: &str, version: &str) -> String {
    format!("{app}-{version}.apk")
}

/// Retorna as chaves R2 onde o APK assinado deve ser gravado
/// (`pratilera/<app>-<versao>.apk`). A chave estável `pratilera/<app>.apk` não é
/// mais escrita pela entrega: o resolvedor de "latest" é o índice (spec-70).
pub fn pratilera_r2_apk_keys(app: &str, version: &str) -> [String; 1] {
    [format!(
        "pratilera/{}",
        pratilera_apk_filename(app, version)
    )]
}

/// Resolve o `versionCode` do APK via `aapt2` (se disponível) ou fallback determinístico pela versão.
pub fn resolve_apk_version_code(apk_path: &Path, version: &str) -> u64 {
    if let Ok(output) = Command::new("aapt2")
        .arg("dump")
        .arg("badging")
        .arg(apk_path)
        .output()
        && output.status.success()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Some(code) = stdout
            .split("versionCode='")
            .nth(1)
            .and_then(|rest| rest.split('\'').next())
            .and_then(|raw| raw.parse::<u64>().ok())
            .filter(|&c| c > 0)
        {
            return code;
        }
    }

    derive_version_code(version)
}

/// Resolve o ficheiro APK de uma entrega **só a partir da listagem
/// real do pacote** (kombinat#98) — nunca fabrica o nome:
///
/// - o canônico `{app}.apk`, quando listado, vence mesmo entre
///   outros `.apk` (os pacotes carregam também `…-latest.apk` e
///   `…-nightly.apk`, e a ordem da API não é contrato);
/// - sem o canônico, o único `.apk` da listagem é o resolvido;
/// - vários `.apk` sem o canônico é ambiguidade nomeada
///   (`ERR_PACKAGE_APK_AMBIGUOUS`);
/// - nenhum `.apk` é `ERR_PACKAGE_NO_APK` — janela de upload do
///   pacote ou pacote incompleto. Era este o caso do dispatch
///   disp-ebed87b0 (lauda, 2026-12-25): a entrega nasceu 22s depois
///   da criação do pacote, a listagem ainda não tinha APK nenhum, e
///   o nome fabricado transformou a janela num 404 de download que
///   lia como "pacote sem APK".
pub fn resolve_apk_filename(app: &str, files: &[String]) -> Result<String, String> {
    let canonical = format!("{app}.apk");
    let apks: Vec<&String> = files.iter().filter(|f| f.ends_with(".apk")).collect();
    if apks.iter().any(|f| **f == canonical) {
        return Ok(canonical);
    }
    match apks.len() {
        0 => Err(format!(
            "ERR_PACKAGE_NO_APK: pacote de '{app}' sem nenhum .apk na listagem (upload em andamento ou pacote incompleto)"
        )),
        1 => Ok(apks[0].clone()),
        _ => Err(format!(
            "ERR_PACKAGE_APK_AMBIGUOUS: pacote de '{app}' tem vários .apk e nenhum é o canônico '{canonical}': {}",
            apks.iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Orquestra a entrega completa de `[mobile]` no R2:
/// 1. Baixa APK dos pacotes genéricos da Gambi;
/// 2. Prepara o APK (kombinat#75): garante a assinatura da fábrica —
///    quem já a tem passa intocado; quem veio sem ela ou com a
///    descartável do pipeline é zipalinhado e assinado com a keystore
///    do servidor; assinante desconhecido é recusado — e confere os
///    gates de assinante e de versão canônica. Nada sobe reprovado;
/// 3. Faz upload de `pratilera/<app>-<versao>.apk` no R2 (`twolp-bucket`) com
///    `Cache-Control` imutável — nome versionado, spec-70; a versão do
///    nome e do índice é a lida de dentro do APK (canônica), quando o
///    badging é legível;
/// 4. Carrega `pratilera/index-v1.json` do R2, atualiza a entrada do app
///    (apontando pro nome versionado) e sobe de volta com revalidação forçada;
/// 5. Empacota e assina `pratilera/index-v1.jar` e sobe no R2, também com
///    revalidação forçada.
#[allow(clippy::too_many_arguments)]
pub fn deliver_mobile_from_gambi(
    gambi_base_url: &str,
    owner: &str,
    app: &str,
    version: &str,
    app_id: &str,
    gambi_token: &str,
    r2_cfg: &BancaConfig,
    sig_cfg: &ApkSignatureConfig,
) -> Result<String, Box<dyn std::error::Error>> {
    let all_files = crate::cd::banca::list_gambi_package_files(
        gambi_base_url,
        owner,
        app,
        version,
        gambi_token,
    )?;
    let apk_name = resolve_apk_filename(app, &all_files)?;

    let downloader = crate::cd::staging::StagingPackageDownloader::new(
        gambi_base_url,
        gambi_token,
        owner,
        app,
        version,
    );
    let tmp = tempfile::tempdir()?;
    let downloaded_apk = downloader
        .download_to_dir(&apk_name, tmp.path())
        .map_err(io::Error::other)?;

    // 1. Prepara o APK: assinatura da fábrica garantida e gates
    //    conferidos antes de qualquer upload (kombinat#75).
    let (signed_apk, apk_info) = prepare_apk_for_delivery(&downloaded_apk, version, sig_cfg)?;
    let signed_bytes = fs::read(&signed_apk)?;
    let mut hasher = Sha256::new();
    hasher.update(&signed_bytes);
    let apk_hash = format!("{:x}", hasher.finalize());
    let apk_size = signed_bytes.len() as u64;

    // A versão pública do artefato é a canônica lida de dentro do APK
    // (badging), quando legível — é ela que nomeia o arquivo e entra
    // no índice. Sem badging, vale a versão da entrega, como antes.
    let public_version = apk_info
        .as_ref()
        .map(|info| info.version_name.clone())
        .unwrap_or_else(|| version.to_string());

    // 2. Upload para twolp-bucket/pratilera/<app>-<versao>.apk (nome versionado)
    let versioned_apk_name = pratilera_apk_filename(app, &public_version);
    for r2_key in pratilera_r2_apk_keys(app, &public_version) {
        r2_put_object_with_cache_control(
            r2_cfg,
            &r2_key,
            &signed_bytes,
            "application/vnd.android.package-archive",
            Some(PRATILERA_APK_CACHE_CONTROL),
        )?;
    }

    // 3. Atualiza index-v1.json no R2
    let existing_json: Option<serde_json::Value> =
        match r2_get_object(r2_cfg, "pratilera/index-v1.json")? {
            Some(bytes) => serde_json::from_slice(&bytes).ok(),
            None => None,
        };

    let version_code = apk_info
        .as_ref()
        .map(|info| info.version_code)
        .unwrap_or_else(|| resolve_apk_version_code(&signed_apk, version));
    let updated_index = build_pratilera_index_v1(
        app_id,
        app,
        &public_version,
        &versioned_apk_name,
        &apk_hash,
        apk_size,
        version_code,
        26,
        34,
        existing_json.as_ref(),
    );

    let index_bytes = serde_json::to_vec_pretty(&updated_index)?;
    r2_put_object_with_cache_control(
        r2_cfg,
        "pratilera/index-v1.json",
        &index_bytes,
        "application/json",
        Some(PRATILERA_INDEX_CACHE_CONTROL),
    )?;

    // 4. Empacota e assina index-v1.jar e sobe no R2
    let jar_bytes = package_and_sign_jar_file(&index_bytes, sig_cfg)?;
    r2_put_object_with_cache_control(
        r2_cfg,
        "pratilera/index-v1.jar",
        &jar_bytes,
        "application/java-archive",
        Some(PRATILERA_INDEX_CACHE_CONTROL),
    )?;

    Ok(versioned_apk_name)
}

/// Publica o APK assinado no diretório da Pratilera e atualiza packages.json (legado/local)
pub fn publish_apk(
    signed_apk: &Path,
    app: &str,
    version: &str,
    channel: &str,
    config: &PratileraConfig,
) -> Result<PratileraPublishReport, Box<dyn std::error::Error>> {
    fs::create_dir_all(&config.repo_dir)?;

    let target_filename = format!("{}-{}.apk", app, version);
    let target_path = config.repo_dir.join(&target_filename);

    fs::copy(signed_apk, &target_path)?;

    let data = fs::read(&target_path)?;
    let mut hasher = Sha256::new();
    hasher.update(&data);
    let sha256_hex = format!("{:x}", hasher.finalize());
    let size_bytes = data.len() as u64;

    // Atualiza packages.json
    let index_path = config.repo_dir.join("packages.json");
    let mut index: PratileraIndex = if index_path.exists() {
        let content = fs::read_to_string(&index_path)?;
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        PratileraIndex::default()
    };

    // Remove entrada existente com mesma versão se houver
    index
        .packages
        .retain(|p| !(p.app == app && p.version == version));

    index.packages.push(PratileraPackageEntry {
        app: app.to_string(),
        version: version.to_string(),
        channel: channel.to_string(),
        file_name: target_filename,
        sha256: sha256_hex.clone(),
        size_bytes,
    });

    let index_json = serde_json::to_string_pretty(&index)?;
    fs::write(&index_path, index_json)?;

    Ok(PratileraPublishReport {
        app: app.to_string(),
        version: version.to_string(),
        destination: target_path,
        sha256: sha256_hex,
        size_bytes,
    })
}

/// Aplica retenção para o app informado, descartando APKs e entradas mais antigas
pub fn apply_pratilera_retention(
    repo_dir: &Path,
    app: &str,
    retention_limit: usize,
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let index_path = repo_dir.join("packages.json");
    if !index_path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(&index_path)?;
    let mut index: PratileraIndex = serde_json::from_str(&content).unwrap_or_default();

    let mut app_entries: Vec<PratileraPackageEntry> = index
        .packages
        .iter()
        .filter(|p| p.app == app)
        .cloned()
        .collect();

    if app_entries.len() <= retention_limit {
        return Ok(Vec::new());
    }

    let excess = app_entries.len() - retention_limit;
    let to_purge = app_entries.drain(0..excess).collect::<Vec<_>>();

    let mut purged_paths = Vec::new();
    for entry in &to_purge {
        let file_path = repo_dir.join(&entry.file_name);
        if file_path.exists() {
            fs::remove_file(&file_path)?;
            purged_paths.push(file_path);
        }
    }

    // Atualiza índice removendo os purgados
    let purged_versions: Vec<String> = to_purge.into_iter().map(|e| e.version).collect();
    index
        .packages
        .retain(|p| !(p.app == app && purged_versions.contains(&p.version)));

    let updated_json = serde_json::to_string_pretty(&index)?;
    fs::write(&index_path, updated_json)?;

    Ok(purged_paths)
}
