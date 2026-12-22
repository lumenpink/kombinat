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

    // Direct Upload via Cloudflare Workers Static Assets (padrão atual da Cloudflare).
    // Fallback automático para Cloudflare Pages caso o projeto ainda não tenha sido migrado.
    match publish_workers_static_assets(project_name, dir_path, &assets, config) {
        Ok(url) => Ok(PagesDeploymentReport {
            project_name: project_name.to_string(),
            files_count,
            total_bytes,
            url,
        }),
        Err(workers_err) => {
            if let Ok(url) =
                publish_legacy_pages_direct_upload(project_name, dir_path, _branch, &assets, config)
            {
                Ok(PagesDeploymentReport {
                    project_name: project_name.to_string(),
                    files_count,
                    total_bytes,
                    url,
                })
            } else {
                Err(workers_err)
            }
        }
    }
}

/// O script de um Worker com assets: módulo principal e as
/// definições derivadas do `wrangler.jsonc` (Ticket #77).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerScript {
    pub module_name: String,
    pub source: String,
    pub compatibility_date: Option<String>,
    pub compatibility_flags: Vec<String>,
    pub run_worker_first: Option<bool>,
    pub bindings: Vec<serde_json::Value>,
    /// Nome do binding de assets declarado no `wrangler.jsonc`
    /// (`assets.binding`), quando há. Entra no `metadata.bindings`
    /// do PUT como `{ "type": "assets", "name": <nome> }` — sem
    /// ele, a Cloudflare não cria `env.ASSETS` (contrato §20.1.6,
    /// ticket #86).
    pub assets_binding: Option<String>,
}

/// Constrói o corpo multipart do PUT de um Worker completo
/// (módulo + assets): parte `metadata` (jwt da sessão de assets,
/// compatibilidade, bindings e `assets.config`) e a parte do
/// módulo principal como `application/javascript+module`.
/// Função pura — é o que os testes herméticos conferem.
pub fn build_worker_put_body(script: &WorkerScript, assets_jwt: &str, boundary: &str) -> Vec<u8> {
    let mut metadata = serde_json::json!({
        "main_module": script.module_name,
        "compatibility_date": script.compatibility_date.clone().unwrap_or_else(|| "2024-09-23".to_string()),
        "assets": { "jwt": assets_jwt }
    });
    if !script.compatibility_flags.is_empty() {
        metadata["compatibility_flags"] = serde_json::json!(script.compatibility_flags);
    }
    if let Some(rwf) = script.run_worker_first {
        metadata["assets"]["config"] = serde_json::json!({ "run_worker_first": rwf });
    }
    // Bindings do metadata: os declarados no wrangler.jsonc mais,
    // quando o site declara `assets.binding`, a entrada de assets
    // com o nome declarado — é ela que faz a Cloudflare ligar
    // `env.ASSETS` ao runtime de assets (§20.1.6, ticket #86).
    let mut bindings = script.bindings.clone();
    if let Some(name) = &script.assets_binding {
        bindings.push(serde_json::json!({ "name": name, "type": "assets" }));
    }
    if !bindings.is_empty() {
        metadata["bindings"] = serde_json::json!(bindings);
    }
    let metadata_str = serde_json::to_string(&metadata).unwrap_or_default();
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{b}\r\nContent-Disposition: form-data; name=\"metadata\"\r\nContent-Type: application/json\r\n\r\n{m}\r\n",
            b = boundary,
            m = metadata_str
        )
        .as_bytes(),
    );
    body.extend_from_slice(
        format!(
            "--{b}\r\nContent-Disposition: form-data; name=\"{n}\"; filename=\"{n}\"\r\nContent-Type: application/javascript+module\r\n\r\n",
            b = boundary,
            n = script.module_name
        )
        .as_bytes(),
    );
    body.extend_from_slice(script.source.as_bytes());
    body.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());
    body
}

/// Publica um Worker completo (script + assets) via Workers
/// Static Assets API (Ticket #77): sessão de assets, upload dos
/// buckets e o PUT com o módulo. Em modo simulado constrói o
/// mesmo corpo e devolve o relatório sem rede.
pub fn publish_worker_site(
    script_name: &str,
    dir_path: &Path,
    script: &WorkerScript,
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
        let boundary = format!("----KombinatWorkerDeploy{}", uuid::Uuid::new_v4().simple());
        let _body = build_worker_put_body(script, "simulated-jwt", &boundary);
        return Ok(PagesDeploymentReport {
            project_name: script_name.to_string(),
            files_count,
            total_bytes,
            url: format!("https://{}.workers.dev", script_name),
        });
    }

    if config.account_id.is_empty() || config.api_token.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Credenciais CLOUDFLARE_ACCOUNT_ID ou CLOUDFLARE_API_TOKEN ausentes",
        )
        .into());
    }

    let completion_jwt = upload_workers_assets_jwt(script_name, dir_path, &assets, config)?;
    let deploy_url = format!(
        "https://api.cloudflare.com/client/v4/accounts/{}/workers/scripts/{}",
        config.account_id, script_name
    );
    let boundary = format!("----KombinatWorkerDeploy{}", uuid::Uuid::new_v4().simple());
    let body = build_worker_put_body(script, &completion_jwt, &boundary);
    let resp = ureq::put(&deploy_url)
        .header("Authorization", &format!("Bearer {}", config.api_token))
        .header(
            "Content-Type",
            &format!("multipart/form-data; boundary={}", boundary),
        )
        .send(&body)
        .map_err(|e| {
            io::Error::other(format!("Falha ao publicar Worker '{}': {}", script_name, e))
        })?;
    if resp.status().as_u16() >= 300 {
        return Err(io::Error::other(format!(
            "Cloudflare Workers PUT '{}' retornou HTTP {}",
            script_name,
            resp.status()
        ))
        .into());
    }

    Ok(PagesDeploymentReport {
        project_name: script_name.to_string(),
        files_count,
        total_bytes,
        url: format!("https://{}.workers.dev", script_name),
    })
}

/// Publica site estático via Cloudflare Workers Static Assets API (upload-session -> upload buckets -> PUT script).
fn upload_workers_assets_jwt(
    script_name: &str,
    dir_path: &Path,
    assets: &[SiteAsset],
    config: &CloudflarePagesConfig,
) -> Result<String, Box<dyn std::error::Error>> {
    use std::collections::HashMap;

    let mut manifest = serde_json::Map::new();
    let mut hash_to_asset: HashMap<String, (&SiteAsset, String)> = HashMap::new();

    for asset in assets {
        let full_path = dir_path.join(&asset.relative_path);
        let ext = full_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let hash32 = asset.sha256[..32].to_string();
        let rel_key = format!("/{}", asset.relative_path.trim_start_matches('/'));
        manifest.insert(
            rel_key,
            serde_json::json!({
                "hash": hash32,
                "size": asset.size_bytes
            }),
        );
        hash_to_asset.insert(hash32, (asset, ext));
    }

    let session_url = format!(
        "https://api.cloudflare.com/client/v4/accounts/{}/workers/scripts/{}/assets-upload-session",
        config.account_id, script_name
    );
    let mut sess_resp = ureq::post(&session_url)
        .header("Authorization", &format!("Bearer {}", config.api_token))
        .header("Content-Type", "application/json")
        .send_json(serde_json::json!({ "manifest": manifest }))
        .map_err(|e| {
            io::Error::other(format!(
                "Falha ao abrir assets-upload-session Workers para '{}': {}",
                script_name, e
            ))
        })?;
    let sess_json: serde_json::Value = sess_resp.body_mut().read_json()?;
    let mut completion_jwt = sess_json["result"]["jwt"]
        .as_str()
        .ok_or_else(|| io::Error::other(format!("assets-upload-session sem jwt: {}", sess_json)))?
        .to_string();

    if let Some(buckets) = sess_json["result"]["buckets"].as_array() {
        let upload_jwt = completion_jwt.clone();
        let upload_url = format!(
            "https://api.cloudflare.com/client/v4/accounts/{}/workers/assets/upload?base64=true",
            config.account_id
        );
        for bucket in buckets {
            let Some(hashes) = bucket.as_array() else {
                continue;
            };
            if hashes.is_empty() {
                continue;
            }
            let boundary = format!("----KombinatAssets{}", uuid::Uuid::new_v4().simple());
            let mut body = Vec::new();
            for h_val in hashes {
                let Some(h_str) = h_val.as_str() else {
                    continue;
                };
                if let Some((asset, ext)) = hash_to_asset.get(h_str) {
                    let raw = fs::read(dir_path.join(&asset.relative_path))?;
                    let b64 = base64_encode(&raw);
                    let ct = infer_pages_content_type(ext);
                    body.extend_from_slice(
                        format!(
                            "--{b}\r\nContent-Disposition: form-data; name=\"{h}\"; filename=\"{h}\"\r\nContent-Type: {ct}\r\n\r\n{val}\r\n",
                            b = boundary,
                            h = h_str,
                            ct = ct,
                            val = b64
                        )
                        .as_bytes(),
                    );
                }
            }
            body.extend_from_slice(format!("--{}--\r\n", boundary).as_bytes());

            let mut up_resp = ureq::post(&upload_url)
                .header("Authorization", &format!("Bearer {}", upload_jwt))
                .header(
                    "Content-Type",
                    &format!("multipart/form-data; boundary={}", boundary),
                )
                .send(&body)
                .map_err(|e| {
                    io::Error::other(format!(
                        "Falha ao enviar bucket Workers Assets para '{}': {}",
                        script_name, e
                    ))
                })?;
            let up_json: serde_json::Value = up_resp.body_mut().read_json()?;
            if let Some(new_jwt) = up_json["result"]["jwt"].as_str()
                && !new_jwt.is_empty()
            {
                completion_jwt = new_jwt.to_string();
            }
        }
    }

    Ok(completion_jwt)
}

fn publish_workers_static_assets(
    script_name: &str,
    dir_path: &Path,
    assets: &[SiteAsset],
    config: &CloudflarePagesConfig,
) -> Result<String, Box<dyn std::error::Error>> {
    let completion_jwt = upload_workers_assets_jwt(script_name, dir_path, assets, config)?;

    let deploy_url = format!(
        "https://api.cloudflare.com/client/v4/accounts/{}/workers/scripts/{}",
        config.account_id, script_name
    );
    let metadata = serde_json::json!({
        "compatibility_date": "2024-09-23",
        "assets": {
            "jwt": completion_jwt
        }
    });
    let boundary = format!("----KombinatWorkerDeploy{}", uuid::Uuid::new_v4().simple());
    let body = format!(
        "--{b}\r\nContent-Disposition: form-data; name=\"metadata\"\r\nContent-Type: application/json\r\n\r\n{m}\r\n--{b}--\r\n",
        b = boundary,
        m = serde_json::to_string(&metadata)?
    );

    let resp = ureq::put(&deploy_url)
        .header("Authorization", &format!("Bearer {}", config.api_token))
        .header(
            "Content-Type",
            &format!("multipart/form-data; boundary={}", boundary),
        )
        .send(body.as_bytes())
        .map_err(|e| {
            io::Error::other(format!(
                "Falha ao publicar Worker Static Assets '{}': {}",
                script_name, e
            ))
        })?;
    if resp.status().as_u16() >= 300 {
        return Err(io::Error::other(format!(
            "Cloudflare Workers PUT '{}' retornou HTTP {}",
            script_name,
            resp.status()
        ))
        .into());
    }

    Ok(format!("https://{}.workers.dev", script_name))
}

fn publish_legacy_pages_direct_upload(
    project_name: &str,
    dir_path: &Path,
    _branch: &str,
    assets: &[SiteAsset],
    config: &CloudflarePagesConfig,
) -> Result<String, Box<dyn std::error::Error>> {
    // 1. Obter JWT de Direct Upload para o projeto Cloudflare Pages
    let token_url = format!(
        "https://api.cloudflare.com/client/v4/accounts/{}/pages/projects/{}/upload-token",
        config.account_id, project_name
    );
    let mut tok_resp = ureq::get(&token_url)
        .header("Authorization", &format!("Bearer {}", config.api_token))
        .call()
        .map_err(|e| {
            io::Error::other(format!(
                "Falha ao obter upload-token do Cloudflare Pages para '{}': {}",
                project_name, e
            ))
        })?;
    let tok_json: serde_json::Value = tok_resp.body_mut().read_json()?;
    let jwt = tok_json["result"]["jwt"]
        .as_str()
        .ok_or_else(|| io::Error::other(format!("upload-token sem campo jwt: {}", tok_json)))?
        .to_string();

    // 2. Preparar hashes de 32 hex chars e enviar lotes de assets para /pages/assets/upload
    let mut manifest = serde_json::Map::new();
    let mut batch: Vec<serde_json::Value> = Vec::new();
    let mut batch_bytes = 0usize;

    let flush_batch =
        |items: &mut Vec<serde_json::Value>| -> Result<(), Box<dyn std::error::Error>> {
            if items.is_empty() {
                return Ok(());
            }
            let resp = ureq::post("https://api.cloudflare.com/client/v4/pages/assets/upload")
                .header("Authorization", &format!("Bearer {}", jwt))
                .header("Content-Type", "application/json")
                .send_json(&*items)
                .map_err(|e| io::Error::other(format!("Falha no upload de assets Pages: {}", e)))?;
            if resp.status().as_u16() >= 300 {
                return Err(io::Error::other(format!(
                    "Cloudflare Pages /pages/assets/upload retornou HTTP {}",
                    resp.status()
                ))
                .into());
            }
            items.clear();
            Ok(())
        };

    for asset in assets {
        let full_path = dir_path.join(&asset.relative_path);
        let raw = fs::read(&full_path)?;
        let ext = full_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let b64 = base64_encode(&raw);
        let mut h = Sha256::new();
        h.update(b64.as_bytes());
        h.update(ext.as_bytes());
        let key = format!("{:x}", h.finalize())[..32].to_string();

        let rel_key = format!("/{}", asset.relative_path.trim_start_matches('/'));
        manifest.insert(rel_key, serde_json::Value::String(key.clone()));

        let content_type = infer_pages_content_type(&ext);
        let item_size = b64.len();
        if !batch.is_empty() && (batch.len() >= 25 || batch_bytes + item_size > 15 * 1024 * 1024) {
            flush_batch(&mut batch)?;
            batch_bytes = 0;
        }
        batch.push(serde_json::json!({
            "key": key,
            "value": b64,
            "metadata": { "contentType": content_type },
            "base64": true
        }));
        batch_bytes += item_size;
    }
    flush_batch(&mut batch)?;

    // 3. Criar o deployment via multipart/form-data com o manifest JSON
    let manifest_str = serde_json::to_string(&manifest)?;
    let boundary = format!("----KombinatPagesBoundary{}", uuid::Uuid::new_v4().simple());
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{b}\r\nContent-Disposition: form-data; name=\"manifest\"\r\n\r\n{m}\r\n--{b}\r\nContent-Disposition: form-data; name=\"branch\"\r\n\r\n{br}\r\n--{b}--\r\n",
            b = boundary,
            m = manifest_str,
            br = if _branch.trim().is_empty() { "main" } else { _branch }
        )
        .as_bytes(),
    );

    let deploy_url = format!(
        "https://api.cloudflare.com/client/v4/accounts/{}/pages/projects/{}/deployments",
        config.account_id, project_name
    );
    let mut deploy_resp = ureq::post(&deploy_url)
        .header("Authorization", &format!("Bearer {}", config.api_token))
        .header(
            "Content-Type",
            &format!("multipart/form-data; boundary={}", boundary),
        )
        .send(&body)
        .map_err(|e| {
            io::Error::other(format!(
                "Falha ao criar deployment Cloudflare Pages para '{}': {}",
                project_name, e
            ))
        })?;
    let deploy_json: serde_json::Value = deploy_resp.body_mut().read_json()?;
    let url = deploy_json["result"]["url"]
        .as_str()
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("https://{}.pages.dev", project_name));

    Ok(url)
}

fn infer_pages_content_type(ext: &str) -> &'static str {
    match ext {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "wasm" => "application/wasm",
        "txt" | "md" => "text/plain; charset=utf-8",
        "xml" => "application/xml",
        "woff2" => "font/woff2",
        "jar" => "application/java-archive",
        "apk" => "application/vnd.android.package-archive",
        _ => "application/octet-stream",
    }
}

pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}
