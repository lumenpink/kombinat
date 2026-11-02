use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceMode {
    LocalReady,
    EphemeralClone(String),
}

/// Inspeciona o estado do repositório local.
/// Se o diretório não existir, tiver modificações locais (dirty),
/// estiver em outra branch ou com conflito, desvia para clone efêmero isolado.
pub fn audit_workspace(path: &Path) -> WorkspaceMode {
    if !path.exists() {
        return WorkspaceMode::EphemeralClone("path_does_not_exist".to_string());
    }

    // 1. Verificar se a working tree está limpa
    let status_output = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(path)
        .output();

    match status_output {
        Ok(out) => {
            if !out.status.success() || !out.stdout.is_empty() {
                return WorkspaceMode::EphemeralClone("working_tree_dirty".to_string());
            }
        }
        Err(_) => {
            return WorkspaceMode::EphemeralClone("git_command_failed".to_string());
        }
    }

    // 2. Verificar se está na branch main
    let branch_output = Command::new("git")
        .args(["branch", "--show-current"])
        .current_dir(path)
        .output();

    match branch_output {
        Ok(out) => {
            let branch = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if branch != "main" {
                return WorkspaceMode::EphemeralClone(format!("active_branch_{branch}"));
            }
        }
        Err(_) => {
            return WorkspaceMode::EphemeralClone("git_branch_failed".to_string());
        }
    }

    WorkspaceMode::LocalReady
}

/// Aplica a atualização de versão de uma dependência Cargo em um manifesto Cargo.toml
pub fn apply_cargo_dependency_update(
    raw: &str,
    pkg: &str,
    new_version: &str,
) -> Result<String, String> {
    let mut updated_lines = Vec::new();
    let mut replaced = false;

    for line in raw.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with(pkg) && (trimmed[pkg.len()..].trim_start().starts_with('=')) {
            // Linha com a dependência (ex.: joaju-pedigree = { version = "0.2.0", ... })
            if let Some(v_idx) = line.find("version") {
                if let Some(first_quote) = line[v_idx..].find('"') {
                    let start = v_idx + first_quote + 1;
                    if let Some(second_quote) = line[start..].find('"') {
                        let end = start + second_quote;
                        let new_line = format!("{}{}{}", &line[..start], new_version, &line[end..]);
                        updated_lines.push(new_line);
                        replaced = true;
                        continue;
                    }
                }
            }
        }
        updated_lines.push(line.to_string());
    }

    if !replaced {
        return Err(format!("Dependência {pkg} não encontrada no Cargo.toml"));
    }

    let mut result = updated_lines.join("\n");
    if raw.ends_with('\n') {
        result.push('\n');
    }
    Ok(result)
}

/// Aplica a atualização de versão em constantes ou variáveis em scripts build.rs
pub fn apply_c_abi_update(raw: &str, key: &str, new_version: &str) -> Result<String, String> {
    let mut updated_lines = Vec::new();
    let mut replaced = false;

    for line in raw.lines() {
        if line.contains(key) && line.contains('=') {
            if let Some(first_quote) = line.find('"') {
                let start = first_quote + 1;
                if let Some(second_quote) = line[start..].find('"') {
                    let end = start + second_quote;
                    let new_line = format!("{}{}{}", &line[..start], new_version, &line[end..]);
                    updated_lines.push(new_line);
                    replaced = true;
                    continue;
                }
            }
        }
        updated_lines.push(line.to_string());
    }

    if !replaced {
        return Err(format!("Chave {key} não encontrada no arquivo"));
    }

    let mut result = updated_lines.join("\n");
    if raw.ends_with('\n') {
        result.push('\n');
    }
    Ok(result)
}
