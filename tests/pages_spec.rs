use kombinat::cd::pages::{CloudflarePagesConfig, collect_site_assets, publish_pages_site};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_collect_site_assets_recursively() {
    let dir = tempdir().unwrap();
    let site_root = dir.path().join("dist");
    fs::create_dir_all(site_root.join("assets")).unwrap();

    fs::write(
        site_root.join("index.html"),
        b"<!doctype html><html></html>",
    )
    .unwrap();
    fs::write(site_root.join("assets/style.css"), b"body { color: red; }").unwrap();

    let assets = collect_site_assets(&site_root).expect("must scan assets");
    assert_eq!(assets.len(), 2);

    assert!(assets.iter().any(|a| a.relative_path == "index.html"));
    assert!(assets.iter().any(|a| a.relative_path == "assets/style.css"));
}

#[test]
fn test_publish_pages_site_simulation_report() {
    let dir = tempdir().unwrap();
    let site_root = dir.path().join("book");
    fs::create_dir_all(&site_root).unwrap();
    fs::write(site_root.join("index.html"), b"<h1>GOST Docs</h1>").unwrap();

    let config = CloudflarePagesConfig {
        account_id: "mock_account_123".to_string(),
        api_token: "mock_token_abc".to_string(),
        simulated: true,
    };

    let report = publish_pages_site("gost-manual", &site_root, "main", &config)
        .expect("publishing must succeed in simulated mode");

    assert_eq!(report.project_name, "gost-manual");
    assert_eq!(report.files_count, 1);
    assert!(report.url.contains("gost-manual.pages.dev"));
}

#[test]
fn test_cli_parsing_publish_site() {
    use clap::Parser;
    use kombinat::cli::{Cli, Commands, PublishCommands};

    let args = [
        "kn",
        "publish",
        "site",
        "matraca-docs",
        "/tmp/site",
        "--branch",
        "main",
    ];

    let cli = Cli::try_parse_from(args).expect("parsing kn publish site must succeed");
    match cli.command {
        Some(Commands::Publish(p)) => match p.command {
            PublishCommands::Site(s) => {
                assert_eq!(s.app, "matraca-docs");
                assert_eq!(s.dir, std::path::PathBuf::from("/tmp/site"));
                assert_eq!(s.branch, "main");
            }
            _ => panic!("deve ser PublishCommands::Site"),
        },
        _ => panic!("deve parsear como Publish"),
    }
}

#[test]
fn test_mutation_publish_empty_dir_rejected() {
    let dir = tempdir().unwrap();
    let empty_site = dir.path().join("empty");
    fs::create_dir_all(&empty_site).unwrap();

    let config = CloudflarePagesConfig {
        account_id: "test".to_string(),
        api_token: "test".to_string(),
        simulated: true,
    };

    let result = publish_pages_site("empty-site", &empty_site, "main", &config);
    assert!(result.is_err(), "deve rejeitar diretório vazio sem assets");
}

#[test]
fn test_mutation_non_existent_site_dir_fails() {
    let config = CloudflarePagesConfig::default();
    let result = publish_pages_site(
        "my-site",
        std::path::Path::new("/tmp/non_existent_pages_dir_xyz"),
        "main",
        &config,
    );
    assert!(result.is_err(), "deve falhar se o diretório não existir");
}

#[test]
fn test_mutation_file_passed_instead_of_dir_fails() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("single.html");
    fs::write(&file, b"content").unwrap();

    let config = CloudflarePagesConfig::default();
    let result = publish_pages_site("my-site", &file, "main", &config);
    assert!(
        result.is_err(),
        "deve falhar se um arquivo for passado como diretório"
    );
}
