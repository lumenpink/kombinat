//! Motor de Bumps em Cascata (`kn cascade`) via API da Gambi.
//! Propaga apenas versões taggeadas (estáveis) para dependentes Cargo, GOST/perfis e imagens `gost-ci`.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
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

/// Extrai os nomes das dependências declaradas com `registry = "gambi"` em um `Cargo.toml`.
pub fn extract_gambi_dependencies(content: &str) -> Vec<String> {
    extract_gambi_pinned_dependencies(content)
        .into_keys()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Extrai mapa `pkg -> version_req` (sem `=` nem `+build`) de dependências `registry = "gambi"`.
pub fn extract_gambi_pinned_dependencies(content: &str) -> HashMap<String, String> {
    let mut deps = HashMap::new();
    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            continue;
        }
        if trimmed.contains("registry = \"gambi\"")
            && trimmed.contains("version = \"")
            && let Some((name, _)) = trimmed.split_once('=')
            && let Some(v_start) = trimmed.find("version = \"")
        {
            let pkg = name.trim();
            let val_start = v_start + "version = \"".len();
            if !pkg.is_empty()
                && let Some(v_end_rel) = trimmed[val_start..].find('"')
            {
                let raw_ver = &trimmed[val_start..val_start + v_end_rel];
                let clean = raw_ver
                    .trim()
                    .trim_start_matches('=')
                    .split('+')
                    .next()
                    .unwrap_or("")
                    .to_string();
                deps.insert(pkg.to_string(), clean);
            }
        }
    }
    deps
}

/// Coleta todos os ancestrais transitivos de `target_repo` no grafo de dependências Gambi.
pub fn collect_transitive_ancestors(
    target_repo: &str,
    graph: &HashMap<String, Vec<String>>,
) -> Vec<String> {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    let mut ancestors = BTreeSet::new();

    visited.insert(target_repo.to_string());
    if let Some(direct) = graph.get(target_repo) {
        for dep in direct {
            if visited.insert(dep.clone()) {
                queue.push_back(dep.clone());
            }
        }
    }

    while let Some(curr) = queue.pop_front() {
        ancestors.insert(curr.clone());
        if let Some(next_deps) = graph.get(&curr) {
            for dep in next_deps {
                if visited.insert(dep.clone()) {
                    queue.push_back(dep.clone());
                }
            }
        }
    }

    ancestors.into_iter().collect()
}

/// Retorna o primeiro ancestral transitivo de `target_repo` (excluindo `trigger_pkg`)
/// que ainda possui execução ativa na CI, funcionando como barreira topológica.
pub fn find_blocking_active_ancestor<F>(
    target_repo: &str,
    trigger_pkg: &str,
    graph: &HashMap<String, Vec<String>>,
    mut has_active_ci: F,
) -> Option<String>
where
    F: FnMut(&str) -> bool,
{
    for anc in collect_transitive_ancestors(target_repo, graph) {
        if anc == trigger_pkg || anc == target_repo {
            continue;
        }
        if has_active_ci(&anc) {
            return Some(anc);
        }
    }
    None
}

/// Retorna o primeiro ancestral transitivo de `target_repo` que ainda pina `trigger_pkg`
/// em uma versão anterior à `target_version` (impedindo resolução do Cargo antes de o ancestral convergir).
pub fn find_unconverged_pinned_ancestor(
    target_repo: &str,
    trigger_pkg: &str,
    target_version: &str,
    graph: &HashMap<String, Vec<String>>,
    pinned_by_repo: &HashMap<String, HashMap<String, String>>,
) -> Option<String> {
    let target_clean = normalize_tag_version(target_version);
    let target_base = target_clean.split('+').next().unwrap_or(&target_clean);

    for anc in collect_transitive_ancestors(target_repo, graph) {
        if anc == trigger_pkg || anc == target_repo {
            continue;
        }
        if let Some(anc_pins) = pinned_by_repo.get(&anc)
            && let Some(pinned_ver) = anc_pins.get(trigger_pkg)
            && pinned_ver != target_base
        {
            return Some(anc);
        }
    }
    None
}

/// Constrói argumentos para atualizar todos os pacotes em uma única invocação `cargo update`,
/// evitando falhas de resolução quando um pacote atualizado exige nova versão de outro pacote irmão.
pub fn build_cargo_update_args(bumped: &BTreeSet<String>) -> Vec<String> {
    let mut args = vec!["update".to_string()];
    for pkg in bumped {
        args.push("-p".to_string());
        args.push(pkg.clone());
    }
    args
}

/// Aplica múltiplas atualizações de dependências `registry = "gambi"` em um `Cargo.toml`.
/// Retorna `(Some(novo_conteudo), pacotes_atualizados)` se ao menos um pacote mudou.
pub fn apply_consolidated_cargo_bumps(
    content: &str,
    updates: &HashMap<String, String>,
) -> (Option<String>, Vec<String>) {
    let mut current = content.to_string();
    let mut bumped = Vec::new();

    let mut keys: Vec<&String> = updates.keys().collect();
    keys.sort();

    for pkg in keys {
        let ver = &updates[pkg];
        if let Some(next) = update_cargo_toml_dependency(&current, pkg, ver) {
            current = next;
            bumped.push(pkg.clone());
        }
    }

    if bumped.is_empty() {
        (None, bumped)
    } else {
        (Some(current), bumped)
    }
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

fn fetch_repo_actions_runs(
    forge_url: &str,
    owner: &str,
    repo: &str,
    token: &str,
) -> Option<serde_json::Value> {
    let base = forge_url.trim_end_matches('/');
    let list_url = format!(
        "{}/api/v1/repos/{}/{}/actions/runs?limit=5",
        base, owner, repo
    );
    let mut req = ureq::get(&list_url);
    if !token.is_empty() {
        req = req.header("Authorization", &format!("token {}", token));
    }
    match req.call() {
        Ok(mut resp) if resp.status().as_u16() == 200 => resp.body_mut().read_json().ok(),
        Ok(resp) => {
            eprintln!(
                "  ⚠ Aviso: listagem de runs ativas de '{}/{}' retornou HTTP {}",
                owner,
                repo,
                resp.status()
            );
            None
        }
        Err(e) => {
            eprintln!(
                "  ⚠ Aviso: falha ao consultar runs ativas de '{}/{}': {}",
                owner, repo, e
            );
            None
        }
    }
}

/// Retorna `true` se o repositório possui alguma run em estado `running`, `waiting` ou `queued`.
pub fn repo_has_active_workflow_run(forge_url: &str, owner: &str, repo: &str, token: &str) -> bool {
    let Some(payload) = fetch_repo_actions_runs(forge_url, owner, repo, token) else {
        return false;
    };
    !extract_active_run_ids(&payload).is_empty()
}

type SemverSortKey = (u64, u64, u64, bool, Vec<(u8, u64, String)>);

fn semver_sort_key(raw: &str) -> SemverSortKey {
    let clean = normalize_tag_version(raw);
    let without_build = clean.split('+').next().unwrap_or(&clean);
    let (core, pre) = match without_build.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (without_build, None),
    };
    let mut nums = core.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    let major = nums.next().unwrap_or(0);
    let minor = nums.next().unwrap_or(0);
    let patch = nums.next().unwrap_or(0);

    // SemVer: versão estável (sem prerelease) > versão com prerelease
    let is_stable = pre.is_none();
    let pre_parts = pre
        .map(|p| {
            p.split('.')
                .map(|seg| match seg.parse::<u64>() {
                    Ok(n) => (0u8, n, String::new()),
                    Err(_) => (1u8, 0, seg.to_string()),
                })
                .collect()
        })
        .unwrap_or_default();

    (major, minor, patch, is_stable, pre_parts)
}

/// Seleciona a maior versão SemVer de `package` em uma lista JSON de pacotes do Forgejo.
pub fn select_latest_cargo_version(items: &[serde_json::Value], package: &str) -> Option<String> {
    items
        .iter()
        .filter_map(|item| {
            let name = item.get("name").and_then(|v| v.as_str())?;
            if name != package {
                return None;
            }
            let ver = item.get("version").and_then(|v| v.as_str())?;
            Some(normalize_tag_version(ver))
        })
        .max_by(|a, b| semver_sort_key(a).cmp(&semver_sort_key(b)))
}

/// Consulta a versão mais recente publicada de uma crate Cargo no registry da Gambi.
pub fn fetch_latest_cargo_version(
    forge_url: &str,
    owner: &str,
    package: &str,
    token: &str,
) -> Option<String> {
    let base = forge_url.trim_end_matches('/');
    let url = format!(
        "{}/api/v1/packages/{}?type=cargo&q={}&limit=20",
        base, owner, package
    );
    let mut req = ureq::get(&url);
    if !token.is_empty() {
        req = req.header("Authorization", &format!("token {}", token));
    }
    let mut resp = req.call().ok()?;
    if resp.status().as_u16() != 200 {
        return None;
    }
    let items: serde_json::Value = resp.body_mut().read_json().ok()?;
    items
        .as_array()
        .and_then(|arr| select_latest_cargo_version(arr, package))
}

/// Cancela runs ativas (`running`/`waiting`) de um repositório antes de disparar nova execução.
/// Contorna a limitação do Forgejo Actions onde `concurrency.cancel-in-progress` não derruba
/// runs disparadas por `workflow_dispatch`. Falhas individuais registram aviso sem bloquear.
pub fn cancel_active_workflow_runs(forge_url: &str, owner: &str, repo: &str, token: &str) -> usize {
    let base = forge_url.trim_end_matches('/');
    let Some(payload) = fetch_repo_actions_runs(forge_url, owner, repo, token) else {
        return 0;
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

/// Retorna os alvos `(repo, workflow_file)` que devem ser reconstruídos quando
/// uma ferramenta base do ecossistema é publicada (`ci-image`).
pub fn ci_image_targets_for_package(package: &str) -> Vec<(&'static str, &'static str)> {
    if package == "kombinat" {
        vec![("gost-ci", "build-images.yml"), ("gossnab", "ci.yml")]
    } else {
        vec![("gost-ci", "build-images.yml")]
    }
}

pub fn trigger_workflow_dispatch(
    forge_url: &str,
    owner: &str,
    repo: &str,
    workflow_file: &str,
    token: &str,
    dry_run: bool,
) -> Result<(), String> {
    let url = format!(
        "{}/api/v1/repos/{}/{}/actions/workflows/{}/dispatches",
        forge_url.trim_end_matches('/'),
        owner,
        repo,
        workflow_file
    );
    if dry_run {
        println!(
            "  [DRY-RUN] Cancelaria runs ativas em {}/{} e enviaria POST {} {{\"ref\":\"main\"}}",
            owner, repo, url
        );
        return Ok(());
    }
    let _ = cancel_active_workflow_runs(forge_url, owner, repo, token);
    let resp = ureq::post(&url)
        .header("Authorization", &format!("token {}", token))
        .header("Content-Type", "application/json")
        .send_json(serde_json::json!({ "ref": "main" }))
        .map_err(|e| format!("Falha ao disparar rebuild de {}: {}", repo, e))?;
    let code = resp.status().as_u16();
    if code == 200 || code == 201 || code == 204 {
        println!("  ✓ Rebuild de {} disparado (HTTP {}).", repo, code);
        Ok(())
    } else {
        Err(format!("{} dispatch retornou HTTP {}", repo, code))
    }
}

pub fn trigger_gost_ci_rebuild(
    forge_url: &str,
    owner: &str,
    token: &str,
    dry_run: bool,
) -> Result<(), String> {
    trigger_workflow_dispatch(
        forge_url,
        owner,
        "gost-ci",
        "build-images.yml",
        token,
        dry_run,
    )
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
            let targets = ci_image_targets_for_package(package);
            for (repo, workflow_file) in &targets {
                trigger_workflow_dispatch(forge_url, owner, repo, workflow_file, token, dry_run)?;
            }
            Ok(targets.len())
        }
        CascadeKind::Cargo => {
            let repos = list_owner_repos(forge_url, owner, token)?;
            let mut dep_graph: HashMap<String, Vec<String>> = HashMap::new();
            let mut pinned_by_repo: HashMap<String, HashMap<String, String>> = HashMap::new();
            let mut repo_toml_paths: HashMap<String, Vec<String>> = HashMap::new();
            let mut direct_dependents: Vec<String> = Vec::new();

            for repo in &repos {
                let Some(root_toml) = fetch_raw_file(forge_url, owner, repo, "Cargo.toml", token)
                else {
                    continue;
                };

                let mut candidate_paths = vec!["Cargo.toml".to_string()];
                for member in extract_workspace_members(&root_toml) {
                    candidate_paths.push(format!("{}/Cargo.toml", member));
                }

                let mut repo_deps = BTreeSet::new();
                let mut repo_pins = HashMap::new();
                let mut needs_bump = false;
                for rel in &candidate_paths {
                    let content = if rel == "Cargo.toml" {
                        Some(root_toml.clone())
                    } else {
                        fetch_raw_file(forge_url, owner, repo, rel, token)
                    };
                    if let Some(c) = content {
                        for (dep, pin_ver) in extract_gambi_pinned_dependencies(&c) {
                            repo_deps.insert(dep.clone());
                            repo_pins.insert(dep, pin_ver);
                        }
                        if repo != package
                            && update_cargo_toml_dependency(&c, package, &clean_ver).is_some()
                        {
                            needs_bump = true;
                        }
                    }
                }

                dep_graph.insert(repo.clone(), repo_deps.into_iter().collect());
                pinned_by_repo.insert(repo.clone(), repo_pins);
                if needs_bump {
                    repo_toml_paths.insert(repo.clone(), candidate_paths);
                    direct_dependents.push(repo.clone());
                }
            }

            let mut updated_count = 0usize;
            let mut active_ci_cache: HashMap<String, bool> = HashMap::new();
            let mut latest_ver_cache: HashMap<String, Option<String>> = HashMap::new();
            latest_ver_cache.insert(package.to_string(), Some(clean_ver.clone()));

            for repo in direct_dependents {
                if let Some(blocker) =
                    find_blocking_active_ancestor(&repo, package, &dep_graph, |anc| {
                        *active_ci_cache.entry(anc.to_string()).or_insert_with(|| {
                            repo_has_active_workflow_run(forge_url, owner, anc, token)
                        })
                    })
                {
                    println!(
                        "  ⏳ [CASCADE] Adiando bump de '{}': ancestral '{}' ainda possui CI ativa na Gambi.",
                        repo, blocker
                    );
                    continue;
                }

                if let Some(blocker) = find_unconverged_pinned_ancestor(
                    &repo,
                    package,
                    &clean_ver,
                    &dep_graph,
                    &pinned_by_repo,
                ) {
                    println!(
                        "  ⏳ [CASCADE] Adiando bump de '{}': ancestral '{}' ainda pina versão anterior de '{}'.",
                        repo, blocker, package
                    );
                    continue;
                }

                // Consolida versões mais recentes para todas as dependências Gambi deste repositório
                let mut consolidated_updates: HashMap<String, String> = HashMap::new();
                if let Some(deps) = dep_graph.get(&repo) {
                    for dep in deps {
                        let cached = latest_ver_cache.entry(dep.clone()).or_insert_with(|| {
                            fetch_latest_cargo_version(forge_url, owner, dep, token)
                        });
                        if let Some(v) = cached {
                            consolidated_updates.insert(dep.clone(), v.clone());
                        }
                    }
                }
                consolidated_updates.insert(package.to_string(), clean_ver.clone());

                println!("  -> Atualizando dependente Cargo '{}'...", repo);
                let extra_count = consolidated_updates.len().saturating_sub(1);
                let commit_msg = if extra_count == 0 {
                    format!("chore(deps): bump {} to {}", package, clean_ver)
                } else {
                    format!("chore(deps): bump {} (+{} deps)", package, extra_count)
                };
                let paths_clone = repo_toml_paths.get(&repo).cloned().unwrap_or_default();
                let updates_clone = consolidated_updates.clone();
                let tok_clone = token.to_string();
                let forge_base = forge_url.trim_end_matches('/').to_string();
                let owner_clone = owner.to_string();
                let repo_clone = repo.clone();

                let push_res = clone_commit_and_push(
                    forge_url,
                    owner,
                    &repo,
                    token,
                    &commit_msg,
                    dry_run,
                    move |repo_dir| {
                        let mut all_bumped = BTreeSet::new();
                        for rel in &paths_clone {
                            let full: PathBuf = repo_dir.join(rel);
                            if let Ok(orig) = fs::read_to_string(&full) {
                                let (updated_opt, bumped) =
                                    apply_consolidated_cargo_bumps(&orig, &updates_clone);
                                if let Some(updated) = updated_opt {
                                    fs::write(&full, updated).map_err(|e| e.to_string())?;
                                    for b in bumped {
                                        all_bumped.insert(b);
                                    }
                                }
                            }
                        }

                        if all_bumped.is_empty() {
                            return Ok(());
                        }

                        let gambi_index =
                            format!("sparse+{}/api/packages/{}/cargo/", forge_base, owner_clone);

                        let update_args = build_cargo_update_args(&all_bumped);
                        let mut cargo_cmd = Command::new("cargo");
                        cargo_cmd
                            .args(&update_args)
                            .current_dir(repo_dir)
                            .env("CARGO_REGISTRIES_GAMBI_INDEX", &gambi_index);
                        if !tok_clone.is_empty() {
                            cargo_cmd.env(
                                "CARGO_REGISTRIES_GAMBI_TOKEN",
                                format!("Bearer {}", tok_clone),
                            );
                        }
                        let cargo_out = cargo_cmd.output().map_err(|e| {
                            format!("Falha ao executar cargo {}: {}", update_args.join(" "), e)
                        })?;
                        if !cargo_out.status.success() {
                            return Err(format!(
                                "cargo {} falhou em {}: {}",
                                update_args.join(" "),
                                repo_dir.display(),
                                String::from_utf8_lossy(&cargo_out.stderr)
                            ));
                        }

                        // Pré-validação de compilação antes de enviar o bump para a main
                        let mut check_cmd = Command::new("cargo");
                        check_cmd
                            .args(["check", "--workspace"])
                            .current_dir(repo_dir)
                            .env("CARGO_REGISTRIES_GAMBI_INDEX", &gambi_index);
                        if !tok_clone.is_empty() {
                            check_cmd.env(
                                "CARGO_REGISTRIES_GAMBI_TOKEN",
                                format!("Bearer {}", tok_clone),
                            );
                        }
                        let check_out = check_cmd.output().map_err(|e| {
                            format!("Falha ao executar cargo check em {}: {}", repo_clone, e)
                        })?;
                        if !check_out.status.success() {
                            return Err(format!(
                                "cargo check falhou em {} após bump consolidado (aguardando convergência): {}",
                                repo_clone,
                                String::from_utf8_lossy(&check_out.stderr)
                            ));
                        }
                        Ok(())
                    },
                );

                match push_res {
                    Ok(true) => {
                        updated_count += 1;
                        println!(
                            "  ✓ '{}' atualizado para {} @ {}.",
                            repo, package, clean_ver
                        );
                    }
                    Ok(false) => {}
                    Err(e) => {
                        eprintln!("  ⚠ [CASCADE] Bump de '{}' adiado/ignorado: {}", repo, e);
                    }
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
