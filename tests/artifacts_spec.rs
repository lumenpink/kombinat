use kombinat::cd::artifacts::{
    ArtifactConfig, build_artifact_object_key, infer_content_type, publish_artifact,
};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_build_artifact_object_key() {
    let key = build_artifact_object_key("artifacts", "cccp", "3.0.0", "cccp-v3.0.0.tar.gz");
    assert_eq!(key, "artifacts/cccp/3.0.0/cccp-v3.0.0.tar.gz");

    let custom = build_artifact_object_key("sbom", "gossnab", "1.0.0", "sbom.json");
    assert_eq!(custom, "sbom/gossnab/1.0.0/sbom.json");
}

#[test]
fn test_infer_content_type() {
    assert_eq!(infer_content_type("archive.tar.gz"), "application/gzip");
    assert_eq!(infer_content_type("package.zip"), "application/zip");
    assert_eq!(infer_content_type("sbom.json"), "application/json");
    assert_eq!(infer_content_type("checksums.txt"), "text/plain");
    assert_eq!(infer_content_type("binary.bin"), "application/octet-stream");
}

#[test]
fn test_publish_artifact_computes_hash_and_metadata() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("bundle.tar.gz");
    fs::write(&file_path, b"dummy tarball content for artifact test").unwrap();

    let config = ArtifactConfig {
        target_prefix: "releases".to_string(),
        public_base_url: "https://artifacts.2lp.in".to_string(),
        force: false,
    };

    let report = publish_artifact(&file_path, "matraca", "2.1.0", "stable", &config)
        .expect("publishing artifact must succeed");

    assert_eq!(report.app, "matraca");
    assert_eq!(report.version, "2.1.0");
    assert_eq!(report.content_type, "application/gzip");
    assert_eq!(report.object_key, "releases/matraca/2.1.0/bundle.tar.gz");
    assert_eq!(
        report.public_url,
        "https://artifacts.2lp.in/releases/matraca/2.1.0/bundle.tar.gz"
    );
    assert!(!report.sha256.is_empty());
    assert_eq!(report.size_bytes, 39);
}

#[test]
fn test_cli_parsing_publish_artifact() {
    use clap::Parser;
    use kombinat::cli::{Cli, Commands, PublishCommands};

    let args = [
        "kn",
        "publish",
        "artifact",
        "/tmp/sbom.json",
        "--app",
        "gossnab",
        "--version",
        "1.0.0",
        "--target-prefix",
        "sboms",
    ];

    let cli = Cli::try_parse_from(args).expect("parsing kn publish artifact must succeed");
    match cli.command {
        Some(Commands::Publish(p)) => match p.command {
            PublishCommands::Artifact(a) => {
                assert_eq!(a.app, "gossnab");
                assert_eq!(a.version, "1.0.0");
                assert_eq!(a.target_prefix, "sboms");
                assert_eq!(a.channel, "stable");
                assert!(!a.force);
            }
            _ => panic!("deve ser PublishCommands::Artifact"),
        },
        _ => panic!("deve parsear como Publish"),
    }
}

#[test]
fn test_mutation_publish_artifact_missing_file_fails() {
    let config = ArtifactConfig::default();
    let result = publish_artifact(
        std::path::Path::new("/tmp/does_not_exist_file.tar.gz"),
        "testapp",
        "0.1.0",
        "stable",
        &config,
    );
    assert!(result.is_err(), "deve falhar se o arquivo não existir");
}

#[test]
fn test_mutation_object_key_trims_slashes() {
    let key = build_artifact_object_key("/custom-prefix/", "/app/", "/v1.0/", "/file.xml");
    assert_eq!(key, "custom-prefix/app/v1.0/file.xml");
}

#[test]
fn test_mutation_infer_content_type_additional_extensions() {
    assert_eq!(infer_content_type("doc.pdf"), "application/pdf");
    assert_eq!(infer_content_type("manifest.xml"), "application/xml");
    assert_eq!(infer_content_type("key.minisig"), "text/plain");
}
