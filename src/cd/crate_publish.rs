//! Publish da dev sob despacho do Gossnab (Ticket #58).
//!
//! Ponta do Kombinat no contrato com o gossnab#94: o Gossnab valida
//! os checks verdes no GitHub e despacha; este módulo executa — e só
//! executa sob despacho. Fluxo: validar repo/SHA → conferir o
//! despacho vivo na API do Gossnab → checkout exato do SHA a partir
//! do repo na Gambi → `cargo publish --no-verify --registry gambi`
//! naquele commit. Sem despacho, sem publish; SHA divergente ou
//! inexistente falha antes de publicar qualquer coisa.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Registro de despacho como visto pela API do Gossnab
/// (`GET /api/v1/dispatches`) — só os campos da guarda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DispatchView {
    pub app: String,
    pub version: String,
    pub kind: String,
    pub status: String,
}

/// Extrai as vistas de despacho de uma resposta JSON da API do
/// Gossnab, ignorando campos que a guarda não usa.
pub fn parse_dispatches_json(body: &serde_json::Value) -> Vec<DispatchView> {
    let mut out = Vec::new();
    if let Some(items) = body.as_array() {
        for item in items {
            out.push(DispatchView {
                app: item["app"].as_str().unwrap_or("").to_string(),
                version: item["version"].as_str().unwrap_or("").to_string(),
                kind: item["kind"].as_str().unwrap_or("").to_string(),
                status: item["status"].as_str().unwrap_or("").to_string(),
            });
        }
    }
    out
}

/// Existe um despacho vivo autorizando este publish? Casa exata de
/// app (nome do repo), `kind = "publish-dev"` e `version = SHA`, com
/// status `pending` ou `running` — o despacho que disparou esta
/// execução. Status encerrado não autoriza invocação nova.
pub fn dispatch_authorizes(dispatches: &[DispatchView], repo: &str, sha: &str) -> bool {
    dispatches.iter().any(|d| {
        d.app == repo
            && d.kind == "publish-dev"
            && d.version == sha
            && (d.status == "pending" || d.status == "running")
    })
}

/// Busca os dispatches `publish-dev` de um repo na API do Gossnab.
pub fn fetch_publish_dispatches(
    gossnab_url: &str,
    repo: &str,
) -> Result<Vec<DispatchView>, String> {
    let url = format!(
        "{}/api/v1/dispatches?app={}&kind=publish-dev&limit=50",
        gossnab_url.trim_end_matches('/'),
        repo
    );
    let mut resp = ureq::get(&url)
        .header("User-Agent", "kombinat/1.0.0")
        .call()
        .map_err(|e| {
            format!(
                "ERR_CRATE_PUBLISH_GOSSNAB_UNREACHABLE: não foi possível conferir o despacho em {}: {}",
                url, e
            )
        })?;
    let body: serde_json::Value = resp
        .body_mut()
        .read_json()
        .map_err(|e| format!("Resposta inválida do Gossnab ao conferir despacho: {}", e))?;
    Ok(parse_dispatches_json(&body))
}

/// Divide `dono/nome` validando a forma (um único `/`, partes não
/// vazias, sem espaços).
pub fn parse_repo_full_name(full: &str) -> Result<(String, String), String> {
    let trimmed = full.trim();
    let parts: Vec<&str> = trimmed.split('/').collect();
    if parts.len() != 2
        || parts
            .iter()
            .any(|p| p.is_empty() || p.contains(char::is_whitespace))
    {
        return Err(format!(
            "ERR_CRATE_PUBLISH_REPO_INVALID: repo '{}' fora da forma <dono>/<nome>",
            full
        ));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

/// O SHA do despacho precisa ser hex completo de 40 caracteres.
pub fn validate_sha(sha: &str) -> Result<(), String> {
    if sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(format!(
            "ERR_CRATE_PUBLISH_SHA_INVALID: SHA '{}' não é um hex de 40 caracteres",
            sha
        ))
    }
}

fn git(args: &[&str], dir: Option<&Path>) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.args(args);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Falha ao executar git {:?}: {}", args, e))?;
    if !out.status.success() {
        return Err(format!(
            "git {:?} falhou: {}",
            args,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Clona `clone_url` sob `dest` e faz o checkout exato de `sha`,
/// conferindo `rev-parse HEAD == sha` ao fim. Qualquer divergência
/// ou SHA inexistente é erro — e nada foi publicado.
pub fn checkout_exact_sha(clone_url: &str, sha: &str, dest: &Path) -> Result<PathBuf, String> {
    validate_sha(sha)?;
    let dir = dest.join(format!("checkout-{}", &sha[..12]));
    if dir.exists() {
        std::fs::remove_dir_all(&dir)
            .map_err(|e| format!("Falha ao limpar checkout anterior {}: {}", dir.display(), e))?;
    }
    git(&["clone", clone_url, &dir.to_string_lossy()], None)?;
    git(&["checkout", sha], Some(&dir))?;
    let head = git(&["rev-parse", "HEAD"], Some(&dir))?;
    if head != sha {
        return Err(format!(
            "ERR_CRATE_PUBLISH_SHA_DIVERGENT: checkout terminou em {} mas o despacho manda {}",
            head, sha
        ));
    }
    Ok(dir)
}

/// Nome e versão do pacote de um manifesto Cargo.
pub fn manifest_package(manifest_text: &str) -> Result<(String, String), String> {
    let value: toml::Value = manifest_text
        .parse()
        .map_err(|e| format!("Cargo.toml do checkout não é TOML válido: {}", e))?;
    let package = value
        .get("package")
        .ok_or("ERR_CRATE_PUBLISH_NOT_A_CRATE: manifesto sem tabela [package]")?;
    let name = package
        .get("name")
        .and_then(|n| n.as_str())
        .ok_or("ERR_CRATE_PUBLISH_NOT_A_CRATE: manifesto sem package.name")?;
    let version = package
        .get("version")
        .and_then(|v| v.as_str())
        .ok_or("ERR_CRATE_PUBLISH_NOT_A_CRATE: manifesto sem package.version")?;
    Ok((name.to_string(), version.to_string()))
}

/// Pedido de publish da dev, como vem do despacho.
#[derive(Debug, Clone)]
pub struct CratePublishRequest {
    pub repo_full_name: String,
    pub sha: String,
    pub clone_url: String,
    pub work_root: PathBuf,
}

/// Relatório do publish executado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CratePublishReport {
    pub repo_full_name: String,
    pub sha: String,
    pub package: String,
    pub version: String,
    pub registry: String,
}

/// Executor de produção do `cargo publish`: `--no-verify` porque os
/// checks daquele SHA já rodaram e aprovaram no GitHub (contrato);
/// a credencial do registro é do ambiente da Kombinat.
pub fn cargo_publish_runner(checkout: &Path) -> Result<String, String> {
    let out = Command::new("cargo")
        .args(["publish", "--no-verify", "--registry", "gambi"])
        .current_dir(checkout)
        .output()
        .map_err(|e| format!("Falha ao executar 'cargo publish': {}", e))?;
    if out.status.success() {
        Ok("cargo publish concluído".to_string())
    } else {
        Err(format!(
            "cargo publish saiu com {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Executa o publish da dev sob despacho. `dispatches` é a lista
/// consultada na API do Gossnab; `publish_runner` executa o publish
/// no diretório do checkout (injetável para teste).
pub fn publish_dev_crate(
    req: &CratePublishRequest,
    dispatches: &[DispatchView],
    publish_runner: &dyn Fn(&Path) -> Result<String, String>,
) -> Result<CratePublishReport, String> {
    validate_sha(&req.sha)?;
    let (_owner, name) = parse_repo_full_name(&req.repo_full_name)?;

    // A guarda vem antes de qualquer efeito: sem despacho vivo do
    // par (repo, SHA), não há clone nem publish.
    if !dispatch_authorizes(dispatches, &name, &req.sha) {
        return Err(format!(
            "ERR_CRATE_PUBLISH_NO_DISPATCH: nenhum despacho publish-dev vivo do Gossnab para {} @ {} — sem despacho, sem publish",
            req.repo_full_name, req.sha
        ));
    }

    let checkout = checkout_exact_sha(&req.clone_url, &req.sha, &req.work_root)?;

    let manifest_path = checkout.join("Cargo.toml");
    if !manifest_path.is_file() {
        return Err(format!(
            "ERR_CRATE_PUBLISH_NOT_A_CRATE: {} @ {} não tem Cargo.toml na raiz",
            req.repo_full_name, req.sha
        ));
    }
    let manifest_text = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Falha ao ler {}: {}", manifest_path.display(), e))?;
    let (package, version) = manifest_package(&manifest_text)?;

    publish_runner(&checkout)?;

    Ok(CratePublishReport {
        repo_full_name: req.repo_full_name.clone(),
        sha: req.sha.clone(),
        package,
        version,
        registry: "gambi".to_string(),
    })
}

/// URL de clone autenticada da forja, no mesmo padrão da cascata.
pub fn build_clone_url(forge_url: &str, owner: &str, repo: &str, token: &str) -> String {
    let stripped = forge_url
        .trim_end_matches('/')
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    if token.is_empty() {
        format!("https://{}/{}/{}.git", stripped, owner, repo)
    } else {
        format!(
            "https://{}:{}@{}/{}/{}.git",
            owner, token, stripped, owner, repo
        )
    }
}
