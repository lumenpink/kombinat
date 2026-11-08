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
