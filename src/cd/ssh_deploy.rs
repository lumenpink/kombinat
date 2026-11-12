#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeployOutcome {
    Success,
    RolledBack { reason: String },
}

pub fn build_stack_deploy_commands(slug: &str) -> Vec<String> {
    vec![
        format!("docker compose -f ~/stacks/{}/compose.yaml pull", slug),
        format!("docker compose -f ~/stacks/{}/compose.yaml up -d", slug),
        "docker image prune -f".to_string(),
    ]
}

pub fn verify_deploy_health<F>(health_check: F) -> bool
where
    F: FnOnce(&str) -> bool,
{
    health_check("http://127.0.0.1:8080/healthz")
}

pub fn build_rollback_command(slug: &str, previous_tag: &str) -> String {
    format!(
        "IMAGE_TAG={} docker compose -f ~/stacks/{}/compose.yaml up -d",
        previous_tag, slug
    )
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
