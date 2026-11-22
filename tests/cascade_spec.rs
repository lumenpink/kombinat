use clap::Parser;
use kombinat::cd::cascade::{
    extract_workspace_members, is_tagged_stable_version, update_cargo_toml_dependency,
    update_gostver_for_release,
};
use kombinat::cli::{Cli, Commands};

#[test]
fn test_is_tagged_stable_version_rejects_dev_and_accepts_semver_tags() {
    assert!(is_tagged_stable_version("1.2.3"));
    assert!(is_tagged_stable_version("v0.1.4"));
    assert!(is_tagged_stable_version("3.0.0"));

    // Versões dev/nightly/prerelease devem ser rejeitadas
    assert!(!is_tagged_stable_version("0.1.0-dev.42+20261121.abc1234"));
    assert!(!is_tagged_stable_version("0.2.0-dev.1"));
    assert!(!is_tagged_stable_version("nightly"));
    assert!(!is_tagged_stable_version("latest"));
    assert!(!is_tagged_stable_version("1.0.0-rc.1"));
    assert!(!is_tagged_stable_version("1.0.0+build.9"));
}

#[test]
fn test_update_cargo_toml_dependency_preserves_pin_and_prevents_noop_loop() {
    let input = r#"[dependencies]
urupema = { version = "0.1.2", registry = "gambi" }
joaju-table = { version = "=0.2.0", registry = "gambi" }
serde = "1.0"
"#;

    let updated =
        update_cargo_toml_dependency(input, "urupema", "v0.1.3").expect("deve atualizar urupema");
    assert!(updated.contains(r#"urupema = { version = "0.1.3", registry = "gambi" }"#));
    assert!(updated.contains(r#"joaju-table = { version = "=0.2.0", registry = "gambi" }"#));

    // Preserva pinagem '=' inclusive em versões -dev (removendo build metadata +...)
    let pinned = update_cargo_toml_dependency(&updated, "joaju-table", "0.2.1-dev.57+20261121.abc")
        .expect("deve atualizar joaju-table preservando = em versao dev");
    assert!(pinned.contains(r#"joaju-table = { version = "=0.2.1-dev.57", registry = "gambi" }"#));

    // Anti-loop: se já está na mesma versão, retorna None
    assert!(update_cargo_toml_dependency(&pinned, "joaju-table", "0.2.1-dev.57").is_none());
}

#[test]
fn test_update_gostver_for_gost_and_profile_triggers_assemble() {
    let gv = "GOST_VERSION=\"2.0.0\"\nGOST_PROFILE_URL=\"https://kollontai.2lp.in/profile.md\"\n";

    let (updated, assemble) = update_gostver_for_release(gv, "gost", "v3.0.0");
    assert!(assemble);
    assert!(updated.unwrap().contains("GOST_VERSION=\"3.0.0\""));

    let (same, same_assemble) = update_gostver_for_release(gv, "gost", "2.0.0");
    assert!(same.is_none());
    assert!(!same_assemble);

    // Perfil correspondente deve acionar assemble mesmo sem GOST_PROFILE_VERSION
    let (_, prof_assemble) = update_gostver_for_release(gv, "gost-profile-kollontai", "2.1.0");
    assert!(prof_assemble);

    // Perfil não relacionado não deve acionar assemble
    let (_, unrelated_assemble) = update_gostver_for_release(gv, "gost-profile-lilya", "2.1.0");
    assert!(!unrelated_assemble);
}

#[test]
fn test_extract_workspace_members_reads_multi_crate_repos() {
    let ws = "[workspace]\nmembers = [\"crates/mandu-core\", \"crates/mandu-tui\"]\n";
    let members = extract_workspace_members(ws);
    assert_eq!(members, vec!["crates/mandu-core", "crates/mandu-tui"]);
}

#[test]
fn test_cli_parsing_cascade_command() {
    let cli = Cli::try_parse_from([
        "kn",
        "cascade",
        "--kind",
        "cargo",
        "--package",
        "urupema",
        "--version",
        "0.1.3",
        "--dry-run",
    ])
    .unwrap();
    match cli.command {
        Some(Commands::Cascade(args)) => {
            assert_eq!(args.kind, "cargo");
            assert_eq!(args.package, "urupema");
            assert_eq!(args.version, "0.1.3");
            assert!(args.dry_run);
        }
        _ => panic!("Esperado comando Cascade"),
    }
}
