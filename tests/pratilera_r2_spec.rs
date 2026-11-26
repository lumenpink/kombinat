use kombinat::cd::pratilera::{
    ApkSignatureConfig, build_pratilera_index_v1, package_and_sign_jar_file, pratilera_r2_apk_keys,
    resolve_apk_version_code,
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

    assert_eq!(
        index_json["repo"]["address"],
        "https://bucket.2lp.in/pratilera"
    );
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

#[test]
fn test_pratilera_r2_apk_keys_uses_pratilera_prefix_only() {
    let keys = pratilera_r2_apk_keys("mocambo");
    assert_eq!(keys, ["pratilera/mocambo.apk"]);
}

#[test]
fn test_resolve_apk_version_code_from_dev_and_semver_versions() {
    let tmp = tempdir().unwrap();
    let fake_apk = tmp.path().join("mocambo.apk");
    fs::write(&fake_apk, b"PK\x03\x04dummy").unwrap();

    assert_eq!(
        resolve_apk_version_code(
            &fake_apk,
            "0.3.0-dev.94+20261124.3f981b0-dev.20261125.ca7a1ca"
        ),
        94
    );
    assert_eq!(
        resolve_apk_version_code(&fake_apk, "0.6.0-dev.211+20261125.b2df7ca"),
        211
    );
    assert_eq!(resolve_apk_version_code(&fake_apk, "1.2.3"), 10203);
}
