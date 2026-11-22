use kombinat::cd::pratilera::{
    ApkSignatureConfig, build_pratilera_index_v1, package_and_sign_jar_file,
};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_cli_parsing_delivery_detects_mobile() {
    let toml = r#"
[project]
name = "lacraia"

[mobile]
target = "pratilera"
app_id = "in.twolp.lacraia.app"
"#;
    let config = kombinat::cd::delivery::DeliveryConfig::from_toml(toml, "lacraia").unwrap();
    assert!(config.mobile.is_some());
    assert_eq!(config.mobile.unwrap().app_id, "in.twolp.lacraia.app");
}

#[test]
fn test_build_pratilera_index_v1_and_sign_jar() {
    let tmp = tempdir().unwrap();
    let keystore = tmp.path().join("test.keystore");
    fs::write(&keystore, b"mock_keystore").unwrap();

    let sig_cfg = ApkSignatureConfig {
        keystore_path: keystore,
        key_alias: "in_twolp".to_string(),
        keystore_password: Some("secret".to_string()),
        simulated: true,
    };

    let index_json = build_pratilera_index_v1(
        "in.twolp.lacraia.app",
        "lacraia",
        "0.2.1",
        "lacraia.apk",
        "deadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef",
        6543210,
        346,
        26,
        34,
        None,
    );

    assert_eq!(index_json["repo"]["address"], "https://bucket.2lp.in");
    let apps = index_json["apps"].as_array().expect("apps array");
    assert!(
        apps.iter()
            .any(|a| a["packageName"] == "in.twolp.lacraia.app")
    );

    let packages = index_json["packages"].as_object().expect("packages object");
    assert!(packages.contains_key("in.twolp.lacraia.app"));

    // Testa geração e assinatura hermética do JAR
    let json_bytes = serde_json::to_vec_pretty(&index_json).unwrap();
    let jar_bytes = package_and_sign_jar_file(&json_bytes, &sig_cfg).expect("JAR package and sign");
    assert!(!jar_bytes.is_empty());
}
