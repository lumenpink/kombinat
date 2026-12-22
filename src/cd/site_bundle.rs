//! Delivery de site com Worker a partir do manifesto `ci_ready`
//! (Ticket #77, contrato em `docs/cd-orchestrator.md` §20).
//!
//! No modelo `ci_ready` (gossnab#111), quem produz o bundle é a CI
//! do GitHub e o manifesto publicado é o conjunto fechado da
//! entrega: artefato `site` com `location` (https) e `digest`
//! (sha256). Este módulo é a ponta do Kombinat nesse contrato:
//! parse do manifesto na borda, guarda de despacho `cd` no Gossnab
//! (sem despacho correspondente ao SHA do manifesto, sem delivery),
//! conferência de digest antes de extrair, layout do bundle
//! (assets em `site/`, módulo do Worker e `wrangler.jsonc`) e a
//! orquestração com o publicador injetável — testes herméticos não
//! batem na rede nem na Cloudflare.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::cd::crate_publish::DispatchView;
use crate::cd::pages::{PagesDeploymentReport, WorkerScript};

/// Artefato `site` do manifesto `ci_ready`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CiReadySiteArtifact {
    pub name: String,
    pub version: String,
    pub location: String,
    pub digest: String,
}

/// Manifesto `ci_ready` validado na borda (parse, don't validate).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CiReadyManifest {
    pub repo: String,
    pub sha: String,
    pub site: CiReadySiteArtifact,
}

fn is_sha256_digest(digest: &str) -> bool {
    match digest.strip_prefix("sha256:") {
        Some(hex) => hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()),
        None => false,
    }
}

fn is_full_sha(sha: &str) -> bool {
    sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit())
}

/// Parse e validação do manifesto `ci_ready` publicado. Qualquer
/// falha é um erro nomeado `ERR_SITE_MANIFEST_*` e recusa o
/// manifesto inteiro — sem delivery parcial.
pub fn parse_ci_ready_manifest(body: &Value) -> Result<CiReadyManifest, String> {
    let repo = body["repo"].as_str().unwrap_or("");
    let Some((owner, name)) = repo.split_once('/') else {
        return Err(
            "ERR_SITE_MANIFEST_REPO_INVALID: manifesto sem repo na forma <dono>/<nome>".to_string(),
        );
    };
    if owner.is_empty() || name.is_empty() || name.contains('/') {
        return Err(
            "ERR_SITE_MANIFEST_REPO_INVALID: manifesto sem repo na forma <dono>/<nome>".to_string(),
        );
    }
    let sha = body["sha"].as_str().unwrap_or("");
    if !is_full_sha(sha) {
        return Err(format!(
            "ERR_SITE_MANIFEST_SHA_INVALID: sha '{}' não é um hex de 40 caracteres",
            sha
        ));
    }
    let Some(items) = body["artifacts"].as_array() else {
        return Err("ERR_SITE_MANIFEST_EMPTY: manifesto sem a lista de artefatos".to_string());
    };
    for item in items {
        if item["type"].as_str() != Some("site") {
            continue;
        }
        let name = item["name"].as_str().unwrap_or("");
        let version = item["version"].as_str().unwrap_or("");
        let location = item["location"].as_str().unwrap_or("");
        let digest = item["digest"].as_str().unwrap_or("");
        if name.is_empty() || version.is_empty() {
            return Err(
                "ERR_SITE_MANIFEST_ARTIFACT_INVALID: artefato site sem name/version".to_string(),
            );
        }
        if !location.starts_with("https://") {
            return Err(format!(
                "ERR_SITE_MANIFEST_LOCATION_INVALID: location '{}' do artefato site não é https",
                location
            ));
        }
        if !is_sha256_digest(digest) {
            return Err(format!(
                "ERR_SITE_MANIFEST_DIGEST_INVALID: digest '{}' fora da forma sha256:<64 hex>",
                digest
            ));
        }
        return Ok(CiReadyManifest {
            repo: repo.to_string(),
            sha: sha.to_string(),
            site: CiReadySiteArtifact {
                name: name.to_string(),
                version: version.to_string(),
                location: location.to_string(),
                digest: digest.to_string(),
            },
        });
    }
    Err("ERR_SITE_MANIFEST_NO_SITE_ARTIFACT: manifesto sem artefato de type \"site\"".to_string())
}

/// Existe um despacho `cd` vivo autorizando esta delivery? Casa
/// exata de app, `kind = "cd"` e `version = SHA do manifesto`, com
/// status `pending` ou `running` — a mesma guarda do publish da dev
/// (§15), aplicada ao despacho que disparou esta execução. Status
/// encerrado não autoriza invocação nova.
pub fn cd_dispatch_authorizes(dispatches: &[DispatchView], app: &str, sha: &str) -> bool {
    dispatches.iter().any(|d| {
        d.app == app
            && d.kind == "cd"
            && d.version == sha
            && (d.status == "pending" || d.status == "running")
    })
}

/// Compara o digest calculado com o `digest` do manifesto.
/// Divergiu, `ERR_SITE_BUNDLE_DIGEST_MISMATCH` — e nada publica.
fn check_bundle_digest(actual: &str, digest: &str) -> Result<(), String> {
    if actual == digest {
        Ok(())
    } else {
        Err(format!(
            "ERR_SITE_BUNDLE_DIGEST_MISMATCH: digest do manifesto é {} mas os bytes baixados somam {} — nada publica",
            digest, actual
        ))
    }
}

/// Confere o SHA-256 dos bytes do bundle contra o `digest` do
/// manifesto. Divergiu, `ERR_SITE_BUNDLE_DIGEST_MISMATCH` — e nada
/// publica.
pub fn verify_bundle_digest(bytes: &[u8], digest: &str) -> Result<(), String> {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let actual = format!("sha256:{:x}", hasher.finalize());
    check_bundle_digest(&actual, digest)
}

/// Confere o SHA-256 de um ficheiro contra o `digest` do manifesto,
/// lendo em blocos — o ficheiro nunca é carregado inteiro em RAM.
fn verify_bundle_file_digest(path: &Path, digest: &str) -> Result<(), String> {
    let mut file = fs::File::open(path)
        .map_err(|e| format!("Falha ao abrir o bundle em {:?}: {}", path, e))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Falha ao ler o bundle em {:?}: {}", path, e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let actual = format!("sha256:{:x}", hasher.finalize());
    check_bundle_digest(&actual, digest)
}

/// Baixa o manifesto `ci_ready` publicado na URL padronizada.
pub fn fetch_ci_ready_manifest(manifest_url: &str) -> Result<Value, String> {
    let mut resp = ureq::get(manifest_url)
        .header("User-Agent", "kombinat/1.0.0")
        .call()
        .map_err(|e| {
            format!(
                "ERR_SITE_MANIFEST_UNREACHABLE: não foi possível ler o manifesto em {}: {}",
                manifest_url, e
            )
        })?;
    resp.body_mut()
        .read_json()
        .map_err(|e| format!("ERR_SITE_MANIFEST_INVALID_JSON: manifesto ilegível: {}", e))
}

/// Baixa o bundle da `location` do manifesto em streaming pra
/// `dest` (contrato §22): grava o corpo em blocos, sem carregar o
/// bundle em RAM e sem o limite implícito de 10 MiB do
/// `read_to_vec()` do ureq — bundles reais passam disso (o da Banca
/// tem ~47 MiB). Devolve o SHA-256 calculado sobre o stream, na
/// forma `sha256:<hex>` do manifesto.
pub fn download_bundle(location: &str, dest: &Path) -> Result<String, String> {
    let mut resp = ureq::get(location)
        .header("User-Agent", "kombinat/1.0.0")
        .call()
        .map_err(|e| {
            format!(
                "ERR_SITE_BUNDLE_UNREACHABLE: não foi possível baixar o bundle de {}: {}",
                location, e
            )
        })?;
    if resp.status().as_u16() != 200 {
        return Err(format!(
            "ERR_SITE_BUNDLE_UNREACHABLE: {} respondeu HTTP {}",
            location,
            resp.status()
        ));
    }
    let mut out = fs::File::create(dest).map_err(|e| {
        format!(
            "ERR_SITE_BUNDLE_WRITE_FAILED: falha ao criar o ficheiro do bundle em {:?}: {}",
            dest, e
        )
    })?;
    let mut reader = resp.body_mut().as_reader();
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Falha ao ler os bytes do bundle de {}: {}", location, e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(|e| {
            format!(
                "ERR_SITE_BUNDLE_WRITE_FAILED: falha ao gravar o bundle em {:?}: {}",
                dest, e
            )
        })?;
    }
    Ok(format!("sha256:{:x}", hasher.finalize()))
}

/// Configuração do Worker derivada do `wrangler.jsonc` do bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WranglerWorkerConfig {
    pub name: String,
    pub main: String,
    pub compatibility_date: Option<String>,
    pub compatibility_flags: Vec<String>,
    pub run_worker_first: Option<bool>,
    pub assets_binding: Option<String>,
    pub bindings: Vec<Value>,
}

/// Remove comentários `//` e `/* */` e vírgulas pendentes de um
/// texto JSONC, respeitando strings. Suficiente pro subconjunto
/// declarativo do `wrangler.jsonc`.
fn strip_jsonc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_string = false;
    let mut escaped = false;
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_string = true;
                out.push(c);
            }
            '/' if chars.peek() == Some(&'/') => {
                for n in chars.by_ref() {
                    if n == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut prev = '\0';
                for n in chars.by_ref() {
                    if prev == '*' && n == '/' {
                        break;
                    }
                    prev = n;
                }
            }
            _ => out.push(c),
        }
    }
    // Vírgula pendente antes de } ou ] (fora de string — a varredura
    // acima já normalizou comentários; vírgula dentro de string com
    // este padrão exato é fora do subconjunto declarativo).
    let mut cleaned = String::with_capacity(out.len());
    let mut iter = out.chars().peekable();
    while let Some(c) = iter.next() {
        if c == ',' {
            let mut look = iter.clone();
            let next = loop {
                match look.next() {
                    Some(n) if n.is_whitespace() => continue,
                    other => break other,
                }
            };
            if next == Some('}') || next == Some(']') {
                continue;
            }
        }
        cleaned.push(c);
    }
    cleaned
}

/// Lê o `wrangler.jsonc` e deriva o que o PUT do Worker precisa:
/// nome, módulo principal, compatibilidade, `run_worker_first`, o
/// nome do binding de assets (`assets.binding`, campo próprio) e os
/// demais bindings declarados. O binding de assets **não** é
/// implícito no `metadata.assets` da publicação: sem a entrada
/// explícita em `metadata.bindings`, a Cloudflare publica o Worker
/// sem `env.ASSETS` e ele rebenta em toda rota de asset (contrato
/// §20.1.6, ticket #86). `vars` viram bindings `plain_text`; os
/// demais tipos passam na forma da API.
pub fn parse_wrangler_config(text: &str) -> Result<WranglerWorkerConfig, String> {
    let value: Value = serde_json::from_str(&strip_jsonc(text))
        .map_err(|e| format!("ERR_SITE_WRANGLER_INVALID: wrangler.jsonc ilegível: {}", e))?;
    let name = value["name"]
        .as_str()
        .ok_or("ERR_SITE_WRANGLER_INVALID: wrangler.jsonc sem \"name\"")?
        .to_string();
    let main = value["main"]
        .as_str()
        .ok_or("ERR_SITE_WRANGLER_INVALID: wrangler.jsonc sem \"main\" (Worker sem módulo)")?
        .to_string();
    let compatibility_date = value["compatibility_date"].as_str().map(str::to_string);
    let compatibility_flags = value["compatibility_flags"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|i| i.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let run_worker_first = value["assets"]["run_worker_first"].as_bool();
    let assets_binding = value["assets"]["binding"].as_str().map(str::to_string);

    let mut bindings: Vec<Value> = Vec::new();
    if let Some(vars) = value["vars"].as_object() {
        for (key, val) in vars {
            if let Some(text) = val.as_str() {
                bindings.push(serde_json::json!({
                    "name": key,
                    "type": "plain_text",
                    "text": text
                }));
            }
        }
    }
    for (field, binding_type) in [
        ("kv_namespaces", "kv_namespace"),
        ("r2_buckets", "r2_bucket"),
        ("d1_databases", "d1"),
        ("queues", "queue"),
        ("services", "service"),
    ] {
        if let Some(items) = value[field].as_array() {
            for item in items {
                let mut binding = item.clone();
                if let Some(obj) = binding.as_object_mut() {
                    obj.insert("type".to_string(), Value::String(binding_type.to_string()));
                    bindings.push(binding);
                }
            }
        }
    }
    if let Some(items) = value["durable_objects"]["bindings"].as_array() {
        for item in items {
            let mut binding = item.clone();
            if let Some(obj) = binding.as_object_mut() {
                obj.insert(
                    "type".to_string(),
                    Value::String("durable_object_namespace".to_string()),
                );
                bindings.push(binding);
            }
        }
    }

    Ok(WranglerWorkerConfig {
        name,
        main,
        compatibility_date,
        compatibility_flags,
        run_worker_first,
        assets_binding,
        bindings,
    })
}

/// O Worker dentro do bundle desempacotado: configuração derivada
/// do `wrangler.jsonc` + fonte do módulo principal.
#[derive(Debug, Clone)]
pub struct WorkerBundle {
    pub config: WranglerWorkerConfig,
    pub module_name: String,
    pub module_source: String,
}

impl WorkerBundle {
    pub fn to_script(&self) -> WorkerScript {
        WorkerScript {
            module_name: self.module_name.clone(),
            source: self.module_source.clone(),
            compatibility_date: self.config.compatibility_date.clone(),
            compatibility_flags: self.config.compatibility_flags.clone(),
            run_worker_first: self.config.run_worker_first,
            bindings: self.config.bindings.clone(),
            assets_binding: self.config.assets_binding.clone(),
        }
    }
}

/// O layout de um bundle desempacotado: a árvore de assets e, quando
/// o bundle carrega Worker, o módulo + configuração.
#[derive(Debug, Clone)]
pub struct SiteBundleLayout {
    pub assets_dir: PathBuf,
    pub worker: Option<WorkerBundle>,
}

/// Inspeciona o bundle desempacotado: exige a árvore `site/`; com
/// `wrangler.jsonc` presente, lê a configuração e o módulo
/// principal que ele declara.
pub fn inspect_site_bundle(unpacked: &Path) -> Result<SiteBundleLayout, String> {
    let assets_dir = unpacked.join("site");
    if !assets_dir.is_dir() {
        return Err(format!(
            "ERR_SITE_BUNDLE_LAYOUT: bundle sem a árvore site/ em {}",
            unpacked.display()
        ));
    }
    let wrangler_path = unpacked.join("wrangler.jsonc");
    let worker = if wrangler_path.is_file() {
        let text = fs::read_to_string(&wrangler_path)
            .map_err(|e| format!("Falha ao ler {}: {}", wrangler_path.display(), e))?;
        let config = parse_wrangler_config(&text)?;
        let module_path = unpacked.join(&config.main);
        if !module_path.is_file() {
            return Err(format!(
                "ERR_SITE_BUNDLE_LAYOUT: wrangler.jsonc declara main '{}' mas o bundle não o carrega",
                config.main
            ));
        }
        let module_source = fs::read_to_string(&module_path)
            .map_err(|e| format!("Falha ao ler {}: {}", module_path.display(), e))?;
        let module_name = module_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "worker.js".to_string());
        Some(WorkerBundle {
            config,
            module_name,
            module_source,
        })
    } else {
        None
    };
    Ok(SiteBundleLayout { assets_dir, worker })
}

/// Cauda comum do despacho: desempacota o tarball já posto no
/// staging, inspeciona o layout e entrega ao publicador.
fn unpack_inspect_publish(
    tarball_path: &Path,
    staging_dir: &Path,
    publish: &dyn Fn(&SiteBundleLayout) -> Result<PagesDeploymentReport, String>,
) -> Result<PagesDeploymentReport, String> {
    let unpacked_dir = staging_dir.join("unpacked_bundle");
    crate::cd::staging::unpack_site_tarball(tarball_path, &unpacked_dir)?;

    let layout = inspect_site_bundle(&unpacked_dir)?;
    publish(&layout)
}

/// Orquestra a delivery de site do manifesto: confere o digest,
/// desempacota, inspeciona o layout e entrega ao publicador. O
/// publicador é injetável — produção publica via API da Cloudflare;
/// o teste usa o caminho simulado das frentes existentes.
pub fn dispatch_site_bundle(
    bundle_bytes: &[u8],
    manifest: &CiReadyManifest,
    staging_dir: &Path,
    publish: &dyn Fn(&SiteBundleLayout) -> Result<PagesDeploymentReport, String>,
) -> Result<PagesDeploymentReport, String> {
    verify_bundle_digest(bundle_bytes, &manifest.site.digest)?;

    fs::create_dir_all(staging_dir)
        .map_err(|e| format!("Falha ao criar staging {:?}: {}", staging_dir, e))?;
    let tarball_path = staging_dir.join(&manifest.site.name);
    fs::write(&tarball_path, bundle_bytes)
        .map_err(|e| format!("Falha ao gravar o bundle em {:?}: {}", tarball_path, e))?;

    unpack_inspect_publish(&tarball_path, staging_dir, publish)
}

/// Orquestra a delivery a partir do ficheiro do bundle baixado em
/// streaming (§22): confere o digest lendo o ficheiro em blocos —
/// nunca o carrega em RAM —, copia-o pro staging e segue a mesma
/// cauda do despacho em memória.
pub fn dispatch_site_bundle_file(
    bundle_path: &Path,
    manifest: &CiReadyManifest,
    staging_dir: &Path,
    publish: &dyn Fn(&SiteBundleLayout) -> Result<PagesDeploymentReport, String>,
) -> Result<PagesDeploymentReport, String> {
    verify_bundle_file_digest(bundle_path, &manifest.site.digest)?;

    fs::create_dir_all(staging_dir)
        .map_err(|e| format!("Falha ao criar staging {:?}: {}", staging_dir, e))?;
    let tarball_path = staging_dir.join(&manifest.site.name);
    fs::copy(bundle_path, &tarball_path).map_err(|e| {
        format!(
            "Falha ao copiar o bundle de {:?} para {:?}: {}",
            bundle_path, tarball_path, e
        )
    })?;

    unpack_inspect_publish(&tarball_path, staging_dir, publish)
}
