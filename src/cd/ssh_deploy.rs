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
