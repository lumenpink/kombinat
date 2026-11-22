#[test]
fn test_build_ssh_compose_commands() {
    let cmds = kombinat::cd::build_stack_deploy_commands("gossnab");
    assert_eq!(cmds.len(), 3);
    assert_eq!(
        cmds[0],
        "docker compose -f ~/stacks/gossnab/compose.yaml pull"
    );
    assert_eq!(
        cmds[1],
        "docker compose -f ~/stacks/gossnab/compose.yaml up -d"
    );
    assert_eq!(cmds[2], "docker image prune -f");
}

#[test]
fn test_deploy_verification_and_rollback() {
    let success = kombinat::cd::verify_deploy_health(|_| true);
    assert!(success, "Deve aprovar deploy quando health check passar");

    let failure = kombinat::cd::verify_deploy_health(|_| false);
    assert!(!failure, "Deve reprovar deploy quando health check falhar");

    let rollback_cmd = kombinat::cd::build_rollback_command("gossnab", "v1.3.0");
    assert!(
        rollback_cmd.contains("v1.3.0"),
        "Comando de rollback deve fixar versao estavel anterior"
    );
}

#[test]
fn test_execute_stack_deploy_full_cycle_success() {
    use kombinat::cd::ssh_deploy::{DeployOutcome, SshDeployConfig, execute_stack_deploy};
    use std::path::PathBuf;

    let config = SshDeployConfig {
        host: "obione".to_string(),
        user: "lumen".to_string(),
        key_path: PathBuf::from("/etc/gossnab/keys/deploy_key"),
        timeout_secs: 15,
        simulated: true,
    };

    let outcome = execute_stack_deploy("matraca", "2.0.0", "1.9.0", &config, |_url| true)
        .expect("deploy must succeed when probe returns true");

    assert_eq!(outcome, DeployOutcome::Success);
}

#[test]
fn test_execute_stack_deploy_full_cycle_failure_triggers_rollback() {
    use kombinat::cd::ssh_deploy::{DeployOutcome, SshDeployConfig, execute_stack_deploy};
    use std::path::PathBuf;

    let config = SshDeployConfig {
        host: "obione".to_string(),
        user: "lumen".to_string(),
        key_path: PathBuf::from("/etc/gossnab/keys/deploy_key"),
        timeout_secs: 15,
        simulated: true,
    };

    let outcome = execute_stack_deploy("matraca", "2.0.0", "1.9.0", &config, |_url| false)
        .expect("deploy execution must return rollback outcome when probe returns false");

    match outcome {
        DeployOutcome::RolledBack { reason } => {
            assert!(reason.contains("Health probe failed"));
        }
        DeployOutcome::Success => panic!("deve ter feito rollback"),
    }
}

#[test]
fn test_mutation_execute_stack_rollback_success() {
    use kombinat::cd::ssh_deploy::{SshDeployConfig, execute_stack_rollback};
    use std::path::PathBuf;

    let config = SshDeployConfig {
        host: "obione".to_string(),
        user: "lumen".to_string(),
        key_path: PathBuf::from("/etc/gossnab/keys/deploy_key"),
        timeout_secs: 15,
        simulated: true,
    };

    let result = execute_stack_rollback("matraca", "v1.9.0", &config);
    assert!(result.is_ok(), "rollback simulado deve ser bem-sucedido");
}

#[test]
fn test_mutation_tagged_commands_contain_tag() {
    use kombinat::cd::ssh_deploy::build_tagged_stack_deploy_commands;

    let cmds = build_tagged_stack_deploy_commands("fuxico", "v3.1.0");
    assert_eq!(cmds.len(), 3);
    assert!(cmds[0].starts_with("IMAGE_TAG=v3.1.0 docker compose"));
    assert!(cmds[1].starts_with("IMAGE_TAG=v3.1.0 docker compose"));
}

#[test]
fn test_gossnab_self_deploy_uses_detached_nohup_and_skips_sync_probe() {
    use kombinat::cd::ssh_deploy::{
        DeployOutcome, SshDeployConfig, build_tagged_stack_deploy_commands, execute_stack_deploy,
        is_self_hosted_stack,
    };
    use std::path::PathBuf;

    assert!(is_self_hosted_stack("gossnab"));
    assert!(!is_self_hosted_stack("lacraia"));

    let cmds = build_tagged_stack_deploy_commands("gossnab", "latest");
    assert_eq!(cmds.len(), 2);
    assert!(cmds[0].contains("docker compose -f ~/stacks/gossnab/compose.yaml pull"));
    assert!(cmds[1].starts_with("nohup sh -c 'sleep 1 && IMAGE_TAG=latest docker compose -f ~/stacks/gossnab/compose.yaml up -d"));
    assert!(cmds[1].ends_with("&"));

    let config = SshDeployConfig {
        host: "obizero".to_string(),
        user: "lumen".to_string(),
        key_path: PathBuf::from("/etc/gossnab/keys/id_deploy"),
        timeout_secs: 15,
        simulated: true,
    };
    // Mesmo que a closure de health_check retornasse false, auto-deploy desacoplado não deve disparar rollback síncrono
    let outcome = execute_stack_deploy("gossnab", "latest", "previous", &config, |_| {
        panic!("health probe síncrona não deve rodar no auto-deploy desacoplado do gossnab")
    })
    .expect("auto-deploy do gossnab deve concluir com sucesso");
    assert_eq!(outcome, DeployOutcome::Success);
}
