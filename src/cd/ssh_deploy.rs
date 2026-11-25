use std::env;
use std::io;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeployOutcome {
    Success,
    RolledBack { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshDeployConfig {
    pub host: String,
    pub user: String,
    pub key_path: PathBuf,
    pub timeout_secs: u64,
    pub simulated: bool,
}

impl Default for SshDeployConfig {
    fn default() -> Self {
        Self {
            host: "obione".to_string(),
            user: "lumen".to_string(),
            key_path: PathBuf::from("/etc/gossnab/keys/deploy_key"),
            timeout_secs: 15,
            simulated: false,
        }
    }
}

/// Resolve o usuário SSH canônico para o nó alvo.
/// Precedência: `DEPLOY_SSH_USER_<HOST>` -> mapeamento canônico (`obione`/`obitwo` = `ubuntu`)
/// -> `DEPLOY_SSH_USER` -> `"lumen"`.
pub fn resolve_ssh_user_for_host(host: &str) -> String {
    let normalized = host.trim();
    let host_env_key = format!(
        "DEPLOY_SSH_USER_{}",
        normalized.to_ascii_uppercase().replace(['-', '.'], "_")
    );
    if let Ok(explicit) = env::var(&host_env_key) {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }

    if normalized.eq_ignore_ascii_case("obione") || normalized.eq_ignore_ascii_case("obitwo") {
        return "ubuntu".to_string();
    }

    env::var("DEPLOY_SSH_USER").unwrap_or_else(|_| "lumen".to_string())
}

impl SshDeployConfig {
    pub fn from_env(host: &str) -> Self {
        let user = resolve_ssh_user_for_host(host);
        let key_path = env::var("DEPLOY_SSH_KEY")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/etc/gossnab/keys/deploy_key"));
        let simulated = env::var("KOMBINAT_SIMULATED_SSH").is_ok() || !key_path.exists();

        Self {
            host: host.to_string(),
            user,
            key_path,
            timeout_secs: 15,
            simulated,
        }
    }
}

pub fn build_stack_deploy_commands(slug: &str) -> Vec<String> {
    vec![
        format!("docker compose -f ~/stacks/{}/compose.yaml pull", slug),
        format!("docker compose -f ~/stacks/{}/compose.yaml up -d", slug),
        "docker image prune -f".to_string(),
    ]
}

/// Retorna `true` para stacks que hospedam o próprio executor (`gossnab`),
/// exigindo `up -d` desacoplado via `nohup` para que a recriação do container
/// não derrube a sessão SSH antes do `start`.
pub fn is_self_hosted_stack(slug: &str) -> bool {
    slug.trim().eq_ignore_ascii_case("gossnab")
}

pub fn build_tagged_stack_deploy_commands(slug: &str, tag: &str) -> Vec<String> {
    if is_self_hosted_stack(slug) {
        return vec![
            format!(
                "IMAGE_TAG={} docker compose -f ~/stacks/{}/compose.yaml pull",
                tag, slug
            ),
            format!(
                "nohup sh -c 'sleep 1 && IMAGE_TAG={} docker compose -f ~/stacks/{}/compose.yaml up -d && docker image prune -f' >/dev/null 2>&1 </dev/null &",
                tag, slug
            ),
        ];
    }

    vec![
        format!(
            "IMAGE_TAG={} docker compose -f ~/stacks/{}/compose.yaml pull",
            tag, slug
        ),
        format!(
            "IMAGE_TAG={} docker compose -f ~/stacks/{}/compose.yaml up -d",
            tag, slug
        ),
        "docker image prune -f".to_string(),
    ]
}

pub fn verify_deploy_health<F>(health_check: F) -> bool
where
    F: FnOnce(&str) -> bool,
{
    health_check("http://127.0.0.1:8080/healthz")
}

pub fn check_http_health(url: &str) -> bool {
    ureq::get(url)
        .call()
        .map(|r| r.status().as_u16() == 200)
        .unwrap_or(false)
}

/// Verifica saúde de uma stack recém-subida:
/// - Aguarda breve warm-up (~3s) quando não está em modo simulado;
/// - Se `url` apontar para `127.0.0.1` ou `localhost`, executa a probe no nó alvo via SSH
///   (ou verifica se o container está `running` via `docker compose ps`), evitando bater no
///   loopback do próprio container `gossnabd`.
pub fn check_stack_health(config: &SshDeployConfig, stack: &str, url: &str) -> bool {
    if config.simulated {
        return true;
    }
    std::thread::sleep(std::time::Duration::from_secs(3));

    if url.contains("127.0.0.1") || url.contains("localhost") {
        let remote_probe = format!(
            "curl -fsS --max-time 5 '{}' >/dev/null 2>&1 || docker compose -f ~/stacks/{}/compose.yaml ps --status running --quiet | grep -q .",
            url, stack
        );
        return execute_ssh_command(config, &remote_probe).is_ok();
    }

    if check_http_health(url) {
        return true;
    }
    // Fallback: verificar se container está running no compose do nó alvo
    let ps_probe = format!(
        "docker compose -f ~/stacks/{}/compose.yaml ps --status running --quiet | grep -q .",
        stack
    );
    execute_ssh_command(config, &ps_probe).is_ok()
}

pub fn build_rollback_command(slug: &str, previous_tag: &str) -> String {
    format!(
        "IMAGE_TAG={} docker compose -f ~/stacks/{}/compose.yaml up -d",
        previous_tag, slug
    )
}

pub fn execute_ssh_command(config: &SshDeployConfig, command: &str) -> Result<String, io::Error> {
    if config.simulated {
        return Ok(format!("[simulated-ssh-output] {}", command));
    }

    let target = format!("{}@{}", config.user, config.host);
    let output = Command::new("ssh")
        .arg("-i")
        .arg(&config.key_path)
        .arg("-o")
        .arg("StrictHostKeyChecking=accept-new")
        .arg(&target)
        .arg(command)
        .output()?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let err_msg = String::from_utf8_lossy(&output.stderr).to_string();
        Err(io::Error::other(format!(
            "Falha ao executar comando SSH em {}: {}",
            target, err_msg
        )))
    }
}

pub fn execute_stack_deploy<F>(
    stack: &str,
    tag: &str,
    previous_tag: &str,
    config: &SshDeployConfig,
    health_check: F,
) -> Result<DeployOutcome, Box<dyn std::error::Error>>
where
    F: FnOnce(&str) -> bool,
{
    let commands = build_tagged_stack_deploy_commands(stack, tag);
    for cmd in commands {
        execute_ssh_command(config, &cmd)?;
    }

    if is_self_hosted_stack(stack) {
        return Ok(DeployOutcome::Success);
    }

    let probe_url = format!("http://{}:8080/healthz", config.host);
    let healthy = health_check(&probe_url);

    if healthy {
        Ok(DeployOutcome::Success)
    } else {
        let rollback_cmd = build_rollback_command(stack, previous_tag);
        let _ = execute_ssh_command(config, &rollback_cmd);
        Ok(DeployOutcome::RolledBack {
            reason: format!("Health probe failed for {}", stack),
        })
    }
}

pub fn execute_stack_rollback(
    stack: &str,
    tag: &str,
    config: &SshDeployConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let rollback_cmd = build_rollback_command(stack, tag);
    execute_ssh_command(config, &rollback_cmd)?;
    Ok(())
}

pub fn execute_mock_deploy<F>(stack: &str, _previous_tag: &str, health_check: F) -> DeployOutcome
where
    F: FnOnce(&str) -> bool,
{
    let healthy = health_check("http://127.0.0.1:8080/healthz");
    if healthy {
        DeployOutcome::Success
    } else {
        DeployOutcome::RolledBack {
            reason: format!("Health probe failed for {}", stack),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ssh_user_mapping_for_nodes() {
        assert_eq!(SshDeployConfig::from_env("obione").user, "ubuntu");
        assert_eq!(SshDeployConfig::from_env("obitwo").user, "ubuntu");
        assert_eq!(SshDeployConfig::from_env("OBIONE").user, "ubuntu");
        assert_eq!(SshDeployConfig::from_env("obizero").user, "lumen");
    }
}
