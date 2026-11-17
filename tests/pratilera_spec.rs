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
