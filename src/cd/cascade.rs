//! Motor de Bumps em Cascata (`kn cascade`) via API da Gambi.
//! Propaga apenas versões taggeadas (estáveis) para dependentes Cargo, GOST/perfis e imagens `gost-ci`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CascadeKind {
    Cargo,
    Gost,
    CiImage,
}

impl CascadeKind {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "cargo" => Ok(Self::Cargo),
            "gost" | "profile" => Ok(Self::Gost),
            "ci-image" | "ci" | "gost-ci" => Ok(Self::CiImage),
            other => Err(format!(
                "Tipo de cascata inválido '{}'. Use: cargo, gost ou ci-image",
                other
            )),
        }
    }
}

/// Retorna `true` apenas para versões SemVer estáveis/taggeadas (`X.Y.Z` ou `vX.Y.Z`).
/// Rejeita explicitamente `-dev`, `nightly`, `-alpha`, `-beta`, `-rc` e build metadata (`+...`).
pub fn is_tagged_stable_version(version: &str) -> bool {
    let trimmed = version.trim();
    let clean = trimmed.strip_prefix('v').unwrap_or(trimmed);
    if clean.is_empty() || clean.contains('-') || clean.contains('+') {
        return false;
    }
    let parts: Vec<&str> = clean.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    parts
        .iter()
        .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

pub fn normalize_tag_version(version: &str) -> String {
    let trimmed = version.trim();
    trimmed.strip_prefix('v').unwrap_or(trimmed).to_string()
}

/// Atualiza a versão de uma dependência `registry = "gambi"` em um `Cargo.toml`.
/// Preserva o prefixo de pinagem (`=`) quando já presente e remove build metadata (`+...`)
/// que não é usado em requisitos SemVer do Cargo. Retorna `None` se não houver mudança.
pub fn update_cargo_toml_dependency(content: &str, pkg: &str, new_version: &str) -> Option<String> {
    let normalized = normalize_tag_version(new_version);
    let clean_ver = normalized
        .split('+')
        .next()
        .unwrap_or(&normalized)
        .to_string();
    let mut changed = false;
    let mut out_lines = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim_start();
        let is_target_dep = trimmed.starts_with(pkg)
            && trimmed[pkg.len()..].trim_start().starts_with('=')
            && trimmed.contains("registry = \"gambi\"")
            && trimmed.contains("version = \"");

        if is_target_dep && let Some(v_start) = line.find("version = \"") {
            let val_start = v_start + "version = \"".len();
            if let Some(v_end_rel) = line[val_start..].find('"') {
                let val_end = val_start + v_end_rel;
                let current = &line[val_start..val_end];
                let replacement = if current.starts_with('=') {
                    format!("={}", clean_ver)
                } else {
                    clean_ver.clone()
                };
                if current != replacement {
                    let mut updated = String::with_capacity(line.len() + 16);
                    updated.push_str(&line[..val_start]);
                    updated.push_str(&replacement);
                    updated.push_str(&line[val_end..]);
                    out_lines.push(updated);
                    changed = true;
                    continue;
                }
            }
        }
        out_lines.push(line.to_string());
    }

    if !changed {
        return None;
    }

    let mut result = out_lines.join("\n");
    if content.ends_with('\n') {
        result.push('\n');
    }
    Some(result)
}

/// Atualiza `GOSTVER` quando `gost` ou um perfil `gost-profile-*` lança versão taggeada.
/// Retorna `(novo_conteudo, precisa_assemble)`.
pub fn update_gostver_for_release(
    content: &str,
    source_repo: &str,
    new_version: &str,
) -> (Option<String>, bool) {
    let clean_ver = normalize_tag_version(new_version);

    if source_repo == "gost" {
        let mut changed = false;
        let mut out = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("GOST_VERSION")
                && let Some(val_part) = rest.trim_start().strip_prefix('=')
            {
                let cur = val_part.trim().trim_matches('"').trim_matches('\'');
                if cur != clean_ver {
                    out.push(format!("GOST_VERSION=\"{}\"", clean_ver));
                    changed = true;
                    continue;
                }
            }
            out.push(line.to_string());
        }
        if changed {
            let mut res = out.join("\n");
            if content.ends_with('\n') {
                res.push('\n');
            }
            return (Some(res), true);
        }
        return (None, false);
    }

    if let Some(profile_name) = source_repo.strip_prefix("gost-profile-") {
        let lower = content.to_ascii_lowercase();
        let references_profile = lower.contains(profile_name)
            || lower.contains(&format!("https://{}.2lp.in", profile_name));
        if !references_profile {
            return (None, false);
        }

        // Atualiza GOST_PROFILE_VERSION se existir; caso contrário sinaliza assemble para recompilar .gost/GOST.md
        let mut changed = false;
        let mut out = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("GOST_PROFILE_VERSION")
                && let Some(val_part) = rest.trim_start().strip_prefix('=')
            {
                let cur = val_part.trim().trim_matches('"').trim_matches('\'');
                if cur != clean_ver {
                    out.push(format!("GOST_PROFILE_VERSION=\"{}\"", clean_ver));
                    changed = true;
                    continue;
                }
            }
            out.push(line.to_string());
        }
        if changed {
            let mut res = out.join("\n");
            if content.ends_with('\n') {
                res.push('\n');
            }
            return (Some(res), true);
        }
        return (None, true);
    }

    (None, false)
}

/// Extrai os diretórios de membros declarados em `[workspace] members = [...]` de um `Cargo.toml`.
pub fn extract_workspace_members(cargo_toml: &str) -> Vec<String> {
    let Ok(val) = toml::from_str::<toml::Value>(cargo_toml) else {
        return Vec::new();
    };
    val.get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(|m| m.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.trim_matches('/').to_string()))
                .filter(|s| !s.is_empty() && !s.contains('*'))
                .collect()
        })
        .unwrap_or_default()
}

fn fetch_raw_file(
    forge_url: &str,
    owner: &str,
    repo: &str,
    path: &str,
    token: &str,
) -> Option<String> {
    let url = format!(
        "{}/api/v1/repos/{}/{}/raw/{}",
        forge_url.trim_end_matches('/'),
        owner,
        repo,
        path.trim_start_matches('/')
    );
    let mut req = ureq::get(&url);
    if !token.is_empty() {
        req = req.header("Authorization", &format!("token {}", token));
    }
    let mut resp = req.call().ok()?;
    if resp.status().as_u16() == 200 {
        resp.body_mut().read_to_string().ok()
    } else {
        None
    }
}

fn list_owner_repos(forge_url: &str, owner: &str, token: &str) -> Result<Vec<String>, String> {
    let base = forge_url.trim_end_matches('/');
    let mut repos = Vec::new();
    let mut page = 1usize;

    loop {
        let url = format!(
            "{}/api/v1/users/{}/repos?limit=50&page={}",
            base, owner, page
        );
        let mut req = ureq::get(&url);
        if !token.is_empty() {
            req = req.header("Authorization", &format!("token {}", token));
        }
        let mut resp = req
            .call()
            .map_err(|e| format!("Falha ao listar repositórios em '{}': {}", url, e))?;
        let items: Vec<serde_json::Value> = resp
            .body_mut()
            .read_json()
            .map_err(|e| format!("JSON inválido ao listar repositórios: {}", e))?;
        if items.is_empty() {
            break;
        }
        for item in items {
            if item.get("fork").and_then(|v| v.as_bool()).unwrap_or(false) {
                continue;
            }
            if let Some(name) = item.get("name").and_then(|v| v.as_str()) {
                repos.push(name.to_string());
            }
        }
        page += 1;
    }

    repos.sort();
    Ok(repos)
}

fn build_auth_clone_url(forge_url: &str, owner: &str, repo: &str, token: &str) -> String {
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

fn clone_commit_and_push<F>(
    forge_url: &str,
    owner: &str,
    repo: &str,
    token: &str,
    commit_msg: &str,
    dry_run: bool,
    mutator: F,
) -> Result<bool, String>
where
    F: FnOnce(&Path) -> Result<(), String>,
{
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let repo_dir = tmp.path().join(repo);
    let clone_url = build_auth_clone_url(forge_url, owner, repo, token);

    let clone_out = Command::new("git")
        .args([
            "clone",
            "--depth",
            "1",
            &clone_url,
            &repo_dir.to_string_lossy(),
        ])
        .output()
        .map_err(|e| format!("Falha ao executar git clone para {}: {}", repo, e))?;
    if !clone_out.status.success() {
        return Err(format!(
            "git clone falhou para {}: {}",
            repo,
            String::from_utf8_lossy(&clone_out.stderr)
        ));
    }

    mutator(&repo_dir)?;

    let status_out = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(&repo_dir)
        .output()
        .map_err(|e| e.to_string())?;
    let dirty = String::from_utf8_lossy(&status_out.stdout);
    if dirty.trim().is_empty() {
        return Ok(false);
    }

    if dry_run {
        println!("  [DRY-RUN] {} teria alterações:\n{}", repo, dirty.trim());
        return Ok(true);
    }

    let _ = Command::new("git")
        .args(["config", "user.name", "Kombinat Bot"])
        .current_dir(&repo_dir)
        .status();
    let _ = Command::new("git")
        .args(["config", "user.email", "kombinat@2lp.in"])
        .current_dir(&repo_dir)
        .status();

    let add = Command::new("git")
        .args(["add", "-A"])
        .current_dir(&repo_dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !add.status.success() {
        return Err(format!(
            "git add falhou em {}: {}",
            repo,
            String::from_utf8_lossy(&add.stderr)
        ));
    }

    let commit = Command::new("git")
        .args(["commit", "-m", commit_msg])
        .current_dir(&repo_dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !commit.status.success() {
        return Err(format!(
            "git commit falhou em {}: {}",
            repo,
            String::from_utf8_lossy(&commit.stderr)
        ));
    }

    let push = Command::new("git")
        .args(["push", "origin", "main"])
        .current_dir(&repo_dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !push.status.success() {
        return Err(format!(
            "git push falhou em {}: {}",
            repo,
            String::from_utf8_lossy(&push.stderr)
        ));
    }

    Ok(true)
}

/// Extrai os IDs de runs em estado ativo (`running`, `waiting`, `queued`) do JSON da API de Actions.
pub fn extract_active_run_ids(payload: &serde_json::Value) -> Vec<u64> {
    payload
        .get("workflow_runs")
        .and_then(|v| v.as_array())
        .map(|runs| {
            runs.iter()
                .filter_map(|run| {
                    let status = run
                        .get("status")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    if matches!(status.as_str(), "running" | "waiting" | "queued") {
                        run.get("id").and_then(|id| id.as_u64())
                    } else {
                        None
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Cancela runs ativas (`running`/`waiting`) de um repositório antes de disparar nova execução.
/// Contorna a limitação do Forgejo Actions onde `concurrency.cancel-in-progress` não derruba
/// runs disparadas por `workflow_dispatch`. Falhas individuais registram aviso sem bloquear.
pub fn cancel_active_workflow_runs(forge_url: &str, owner: &str, repo: &str, token: &str) -> usize {
    let base = forge_url.trim_end_matches('/');
    let list_url = format!(
        "{}/api/v1/repos/{}/{}/actions/runs?limit=5",
        base, owner, repo
    );
    let mut req = ureq::get(&list_url);
    if !token.is_empty() {
        req = req.header("Authorization", &format!("token {}", token));
    }
    let payload: serde_json::Value = match req.call() {
        Ok(mut resp) if resp.status().as_u16() == 200 => match resp.body_mut().read_json() {
            Ok(v) => v,
            Err(e) => {
                eprintln!(
                    "  ⚠ Aviso: JSON inválido ao listar runs ativas de '{}/{}': {}",
                    owner, repo, e
                );
                return 0;
            }
        },
        Ok(resp) => {
            eprintln!(
                "  ⚠ Aviso: listagem de runs ativas de '{}/{}' retornou HTTP {}",
                owner,
                repo,
                resp.status()
            );
            return 0;
        }
        Err(e) => {
            eprintln!(
                "  ⚠ Aviso: falha ao consultar runs ativas de '{}/{}': {}",
                owner, repo, e
            );
            return 0;
        }
    };

    let active_ids = extract_active_run_ids(&payload);
    let mut cancelled = 0usize;
    for run_id in active_ids {
        let cancel_url = format!(
            "{}/api/v1/repos/{}/{}/actions/runs/{}/cancel",
            base, owner, repo, run_id
        );
        let mut cancel_req = ureq::post(&cancel_url);
        if !token.is_empty() {
            cancel_req = cancel_req.header("Authorization", &format!("token {}", token));
        }
        match cancel_req.send_empty() {
            Ok(resp) if matches!(resp.status().as_u16(), 200 | 202 | 204) => {
                println!(
                    "  ✓ Run ativa #{} de '{}/{}' cancelada antes do novo disparo.",
                    run_id, owner, repo
                );
                cancelled += 1;
            }
            Ok(resp) => {
                eprintln!(
                    "  ⚠ Aviso: cancelamento da run #{} retornou HTTP {} (prosseguindo).",
                    run_id,
                    resp.status()
                );
            }
            Err(e) => {
                eprintln!(
                    "  ⚠ Aviso: falha ao cancelar run #{} de '{}/{}': {} (prosseguindo).",
                    run_id, owner, repo, e
                );
            }
        }
    }
    cancelled
}

pub fn trigger_gost_ci_rebuild(
    forge_url: &str,
    owner: &str,
    token: &str,
    dry_run: bool,
) -> Result<(), String> {
    let url = format!(
        "{}/api/v1/repos/{}/gost-ci/actions/workflows/build-images.yml/dispatches",
        forge_url.trim_end_matches('/'),
        owner
    );
    if dry_run {
        println!(
            "  [DRY-RUN] Cancelaria runs ativas em {}/gost-ci e enviaria POST {} {{\"ref\":\"main\"}}",
            owner, url
        );
        return Ok(());
    }
    let _ = cancel_active_workflow_runs(forge_url, owner, "gost-ci", token);
    let resp = ureq::post(&url)
        .header("Authorization", &format!("token {}", token))
        .header("Content-Type", "application/json")
        .send_json(serde_json::json!({ "ref": "main" }))
        .map_err(|e| format!("Falha ao disparar rebuild do gost-ci: {}", e))?;
    let code = resp.status().as_u16();
    if code == 200 || code == 201 || code == 204 {
        println!("  ✓ Rebuild das imagens gost-ci disparado (HTTP {}).", code);
        Ok(())
    } else {
        Err(format!("gost-ci dispatch retornou HTTP {}", code))
    }
}

pub fn execute_cascade(
    kind: CascadeKind,
    package: &str,
    version: &str,
    forge_url: &str,
    owner: &str,
    token: &str,
    dry_run: bool,
) -> Result<usize, String> {
    if kind == CascadeKind::Gost && !is_tagged_stable_version(version) {
        println!(
            "★ [CASCADE] Ignorando norma/perfil '{}' @ '{}' — apenas versões taggeadas (estáveis) disparam bump GOST.",
            package, version
        );
        return Ok(0);
    }

    let clean_ver = normalize_tag_version(version);
    println!(
        "★ [CASCADE] Iniciando propagação ({:?}) de '{}' @ '{}'...",
        kind, package, clean_ver
    );

    match kind {
        CascadeKind::CiImage => {
            trigger_gost_ci_rebuild(forge_url, owner, token, dry_run)?;
            Ok(1)
        }
        CascadeKind::Cargo => {
            let repos = list_owner_repos(forge_url, owner, token)?;
            let mut updated_count = 0usize;

            for repo in repos {
                if repo == package {
                    continue;
                }
                let Some(root_toml) = fetch_raw_file(forge_url, owner, &repo, "Cargo.toml", token)
                else {
                    continue;
                };

                let mut candidate_paths = vec!["Cargo.toml".to_string()];
                for member in extract_workspace_members(&root_toml) {
                    candidate_paths.push(format!("{}/Cargo.toml", member));
                }

                let mut needs_bump = false;
                for rel in &candidate_paths {
                    let content = if rel == "Cargo.toml" {
                        Some(root_toml.clone())
                    } else {
                        fetch_raw_file(forge_url, owner, &repo, rel, token)
                    };
                    if let Some(c) = content
                        && update_cargo_toml_dependency(&c, package, &clean_ver).is_some()
                    {
                        needs_bump = true;
                        break;
                    }
                }

                if !needs_bump {
                    continue;
                }

                println!("  -> Atualizando dependente Cargo '{}'...", repo);
                let commit_msg = format!("chore(deps): bump {} to {}", package, clean_ver);
                let paths_clone = candidate_paths.clone();
                let pkg_name = package.to_string();
                let ver_clone = clean_ver.clone();
                let tok_clone = token.to_string();
                let forge_base = forge_url.trim_end_matches('/').to_string();
                let owner_clone = owner.to_string();

                let did_push = clone_commit_and_push(
                    forge_url,
                    owner,
                    &repo,
                    token,
                    &commit_msg,
                    dry_run,
                    move |repo_dir| {
                        for rel in &paths_clone {
                            let full: PathBuf = repo_dir.join(rel);
                            if let Ok(orig) = fs::read_to_string(&full)
                                && let Some(updated) =
                                    update_cargo_toml_dependency(&orig, &pkg_name, &ver_clone)
                            {
                                fs::write(&full, updated).map_err(|e| e.to_string())?;
                            }
                        }

                        // Atualiza Cargo.lock via cargo update -p <pkg>
                        let gambi_index =
                            format!("sparse+{}/api/packages/{}/cargo/", forge_base, owner_clone);
                        let mut cargo_cmd = Command::new("cargo");
                        cargo_cmd
                            .args(["update", "-p", &pkg_name])
                            .current_dir(repo_dir)
                            .env("CARGO_REGISTRIES_GAMBI_INDEX", &gambi_index);
                        if !tok_clone.is_empty() {
                            cargo_cmd.env(
                                "CARGO_REGISTRIES_GAMBI_TOKEN",
                                format!("Bearer {}", tok_clone),
                            );
                        }
                        let cargo_out = cargo_cmd.output().map_err(|e| {
                            format!("Falha ao executar cargo update -p {}: {}", pkg_name, e)
                        })?;
                        if !cargo_out.status.success() {
                            return Err(format!(
                                "cargo update -p {} falhou em {}: {}",
                                pkg_name,
                                repo_dir.display(),
                                String::from_utf8_lossy(&cargo_out.stderr)
                            ));
                        }
                        Ok(())
                    },
                )?;

                if did_push {
                    updated_count += 1;
                    println!(
                        "  ✓ '{}' atualizado para {} @ {}.",
                        repo, package, clean_ver
                    );
                }
            }

            println!(
                "✓ Cascata Cargo concluída ({} repositório(s) atualizado(s)).",
                updated_count
            );
            Ok(updated_count)
        }
        CascadeKind::Gost => {
            let repos = list_owner_repos(forge_url, owner, token)?;
            let mut updated_count = 0usize;

            for repo in repos {
                if repo == package {
                    continue;
                }
                let Some(gostver) = fetch_raw_file(forge_url, owner, &repo, "GOSTVER", token)
                else {
                    continue;
                };
                let (new_gostver, needs_assemble) =
                    update_gostver_for_release(&gostver, package, &clean_ver);
                if new_gostver.is_none() && !needs_assemble {
                    continue;
                }

                println!(
                    "  -> Atualizando norma/perfil em '{}' (com assemble)...",
                    repo
                );
                let commit_msg = format!("chore(gost): bump {} to {}", package, clean_ver);
                let new_gv_clone = new_gostver.clone();

                let did_push = clone_commit_and_push(
                    forge_url,
                    owner,
                    &repo,
                    token,
                    &commit_msg,
                    dry_run,
                    move |repo_dir| {
                        if let Some(updated_gv) = new_gv_clone {
                            fs::write(repo_dir.join("GOSTVER"), updated_gv)
                                .map_err(|e| e.to_string())?;
                        }
                        let assemble = Command::new("cccp")
                            .args(["-C", &repo_dir.to_string_lossy(), "repo", "assemble"])
                            .output()
                            .map_err(|e| format!("Falha ao executar cccp repo assemble: {}", e))?;
                        if !assemble.status.success() {
                            return Err(format!(
                                "cccp repo assemble falhou em {}: {}",
                                repo_dir.display(),
                                String::from_utf8_lossy(&assemble.stderr)
                            ));
                        }
                        Ok(())
                    },
                )?;

                if did_push {
                    updated_count += 1;
                    println!(
                        "  ✓ '{}' atualizado e recompilado (.gost/GOST.md) para {} @ {}.",
                        repo, package, clean_ver
                    );
                }
            }

            println!(
                "✓ Cascata GOST concluída ({} repositório(s) atualizado(s)).",
                updated_count
            );
            Ok(updated_count)
        }
    }
}
