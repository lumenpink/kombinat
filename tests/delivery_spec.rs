use kombinat::cd::delivery::DeliveryConfig;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_delivery_config_sites_minimal_presence_activates_with_defaults() {
    let toml = r#"
[sites]
domain = "travesti.2lp.in"
"#;

    let config = DeliveryConfig::from_toml(toml, "travesti").expect("parse minimal sites delivery");

    // Apenas sites deve estar ativo
    assert!(config.sites.is_some());
    assert!(config.binaries.is_none());
    assert!(config.mobile.is_none());
    assert!(config.artifacts.is_none());
    assert!(config.services.is_none());

    let sites = config.sites.unwrap();
    assert_eq!(sites.domain.as_deref(), Some("travesti.2lp.in"));
    assert_eq!(
        sites.name, "travesti",
        "deve herdar o nome do projeto por padrão"
    );
    assert_eq!(
        sites.dir, "site",
        "deve usar site/ como padrão da Kollontai"
    );
    assert_eq!(sites.target, "cloudflare-pages");
}

#[test]
fn test_delivery_config_full_sections_parsing() {
    let toml = r#"
[project]
name = "matraca"

[binaries]
platforms = ["x86_64-unknown-linux-gnu"]

[artifacts]
prefix = "releases/matraca"

[mobile]
name = "Matraca Mobile"
app_id = "org.pink.matraca"

[sites]
domain = "matraca.2lp.in"

[services]
stack = "matraca"
node = "obione"
"#;

    let config = DeliveryConfig::from_toml(toml, "matraca").expect("parse full delivery");

    assert!(config.binaries.is_some());
    assert!(config.artifacts.is_some());
    assert!(config.mobile.is_some());
    assert!(config.sites.is_some());
    assert!(config.services.is_some());

    let bin = config.binaries.unwrap();
    assert_eq!(bin.name, "matraca");
    assert_eq!(bin.target, "banca");
    assert_eq!(bin.platforms, vec!["x86_64-unknown-linux-gnu"]);
    assert!(
        !bin.purge_gambi,
        "purge_gambi deve ter padrão false quando omitido"
    );

    let mobile = config.mobile.unwrap();
    assert_eq!(mobile.target, "pratilera");
    assert_eq!(mobile.app_id, "org.pink.matraca");
}

#[test]
fn test_load_delivery_from_dir_gost_folder() {
    let dir = tempdir().unwrap();
    let gost_dir = dir.path().join(".gost");
    fs::create_dir_all(&gost_dir).unwrap();

    let delivery_file = gost_dir.join("delivery.toml");
    fs::write(
        &delivery_file,
        r#"
[sites]
domain = "docs.2lp.in"
"#,
    )
    .unwrap();

    let config = DeliveryConfig::load_from_repo_dir(dir.path())
        .expect("must load .gost/delivery.toml from repo dir");

    assert!(config.sites.is_some());
}

#[test]
fn test_mutation_missing_delivery_toml_returns_not_found() {
    let dir = tempdir().unwrap();
    let result = DeliveryConfig::load_from_repo_dir(dir.path());
    assert!(result.is_err(), "deve falhar se delivery.toml não existir");
}

#[test]
fn test_mutation_active_deliveries_summary() {
    let toml = r#"
[sites]
domain = "site.2lp.in"

[services]
stack = "my-service"
"#;
    let config = DeliveryConfig::from_toml(toml, "sample").unwrap();
    let summary = config.active_deliveries_summary();
    assert_eq!(summary.len(), 2);
    assert!(summary[0].contains("sites"));
    assert!(summary[1].contains("services"));
}

#[test]
fn test_cli_parsing_delivery_command() {
    use clap::Parser;
    use kombinat::cli::{Cli, Commands};

    let args = [
        "kn",
        "delivery",
        "/tmp/project",
        "--channel",
        "nightly",
        "--dry-run",
    ];

    let cli = Cli::try_parse_from(args).expect("parsing kn delivery must succeed");
    match cli.command {
        Some(Commands::Delivery(d)) => {
            assert_eq!(d.dir, std::path::PathBuf::from("/tmp/project"));
            assert_eq!(d.channel, "nightly");
            assert!(d.dry_run);
        }
        _ => panic!("deve parsear como Commands::Delivery"),
    }
}
