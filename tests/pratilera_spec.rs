use kombinat::cd::pratilera::{
    ApkSignatureConfig, PratileraConfig, apply_pratilera_retention, publish_apk, sign_apk,
};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_sign_apk_and_integrity_check() {
    let dir = tempdir().unwrap();
    let apk_path = dir.path().join("app-unsigned.apk");
    // Simula arquivo APK com cabeçalho zip válido
    fs::write(&apk_path, b"PK\x03\x04mock_apk_content_uncompressed").unwrap();

    let keystore_path = dir.path().join("release.keystore");
    fs::write(&keystore_path, b"mock_keystore_data").unwrap();

    let config = ApkSignatureConfig {
        keystore_path,
        key_alias: "production".to_string(),
        keystore_password: Some("secret".to_string()),
        simulated: true,
    };

    let signed = sign_apk(&apk_path, &config).expect("signing must succeed in simulated env");
    assert!(signed.exists());
    assert!(signed.to_string_lossy().contains("-signed.apk"));
}

#[test]
fn test_publish_apk_and_metadata_generation() {
    let dir = tempdir().unwrap();
    let repo_dir = dir.path().join("repo");
    fs::create_dir_all(&repo_dir).unwrap();

    let signed_apk = dir.path().join("fuxico-v1.0.0-signed.apk");
    fs::write(&signed_apk, b"PK\x03\x04mock_signed_apk_bytes").unwrap();

    let config = PratileraConfig {
        repo_dir: repo_dir.clone(),
        retention_limit: 5,
    };

    let report = publish_apk(&signed_apk, "fuxico", "1.0.0", "stable", &config)
        .expect("publishing must succeed");

    assert_eq!(report.app, "fuxico");
    assert_eq!(report.version, "1.0.0");
    assert!(report.destination.exists());

    // Verifica que packages.json foi gerado / atualizado
    let index_file = repo_dir.join("packages.json");
    assert!(index_file.exists());
    let index_content = fs::read_to_string(&index_file).unwrap();
    assert!(index_content.contains("fuxico"));
    assert!(index_content.contains("1.0.0"));
}

#[test]
fn test_pratilera_retention_purges_older_versions() {
    let dir = tempdir().unwrap();
    let repo_dir = dir.path().join("repo");
    fs::create_dir_all(&repo_dir).unwrap();

    let config = PratileraConfig {
        repo_dir: repo_dir.clone(),
        retention_limit: 3,
    };

    // Publica 5 versões
    for v in ["1.0.0", "1.0.1", "1.0.2", "1.0.3", "1.0.4"] {
        let apk = dir.path().join(format!("fuxico-v{}-signed.apk", v));
        fs::write(&apk, format!("apk content for {}", v)).unwrap();
        publish_apk(&apk, "fuxico", v, "stable", &config).unwrap();
    }

    let purged = apply_pratilera_retention(&repo_dir, "fuxico", 3).unwrap();
    assert_eq!(purged.len(), 2, "deve purgar as duas versões mais antigas");

    // As duas mais antigas (1.0.0 e 1.0.1) devem ter sido excluídas
    assert!(!repo_dir.join("fuxico-1.0.0.apk").exists());
    assert!(!repo_dir.join("fuxico-1.0.1.apk").exists());
    // As mais recentes devem permanecer
    assert!(repo_dir.join("fuxico-1.0.2.apk").exists());
    assert!(repo_dir.join("fuxico-1.0.3.apk").exists());
    assert!(repo_dir.join("fuxico-1.0.4.apk").exists());
}

#[test]
fn test_mutation_invalid_apk_format_rejected() {
    let dir = tempdir().unwrap();
    let corrupt_apk = dir.path().join("corrupt.apk");
    fs::write(&corrupt_apk, b"NOT_A_ZIP_HEADER").unwrap();

    let keystore = dir.path().join("mock.keystore");
    fs::write(&keystore, b"mock").unwrap();

    let config = ApkSignatureConfig {
        keystore_path: keystore,
        key_alias: "production".to_string(),
        keystore_password: None,
        simulated: true,
    };

    let result = sign_apk(&corrupt_apk, &config);
    assert!(result.is_err(), "deve rejeitar binário sem cabeçalho ZIP");
}

#[test]
fn test_mutation_missing_keystore_fails_fast() {
    let dir = tempdir().unwrap();
    let apk_path = dir.path().join("valid.apk");
    fs::write(&apk_path, b"PK\x03\x04valid_mock_apk").unwrap();

    let non_existent_keystore = dir.path().join("does_not_exist.keystore");

    let config = ApkSignatureConfig {
        keystore_path: non_existent_keystore,
        key_alias: "production".to_string(),
        keystore_password: None,
        simulated: true,
    };

    let result = sign_apk(&apk_path, &config);
    assert!(
        result.is_err(),
        "deve falhar rapidamente se a keystore não existir"
    );
}

#[test]
fn test_mutation_cli_parsing_publish_apk() {
    use clap::Parser;
    use kombinat::cli::{Cli, Commands, PublishCommands};

    let args = [
        "kn",
        "publish",
        "apk",
        "/tmp/app.apk",
        "--app",
        "fuxico",
        "--version",
        "1.2.3",
        "--retention",
        "7",
    ];

    let cli = Cli::try_parse_from(args).expect("parsing kn publish apk must succeed");
    match cli.command {
        Some(Commands::Publish(p)) => match p.command {
            PublishCommands::Apk(a) => {
                assert_eq!(a.app, "fuxico");
                assert_eq!(a.version, "1.2.3");
                assert_eq!(a.retention, 7);
                assert_eq!(a.channel, "stable");
            }
            _ => panic!("deve parsear como PublishCommands::Apk"),
        },
        _ => panic!("deve parsear como PublishCommands::Apk"),
    }
}
