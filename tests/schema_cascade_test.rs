use std::fs;

#[test]
fn test_external_gossnab_schema_exists_and_valid() {
    let spec = fs::read_to_string("docs/external/gossnab.yaml")
        .expect("docs/external/gossnab.yaml deve existir");
    assert!(spec.contains("openapi: 3."), "Schema deve ser OpenAPI 3.x");
    assert!(
        spec.contains("/api/v1/artifacts/pending-cd"),
        "Schema deve conter pending-cd"
    );
    assert!(
        spec.contains("/api/v1/events/deployment"),
        "Schema deve conter events/deployment"
    );
}

#[test]
fn test_fail_fast_deserialization_from_gossnab_models() {
    let bad_json = r#"{
        "id": "550e8400-e29b-41d4-a716-446655440000",
        "app": "lauda",
        "version": "1.4.0",
        "channel": "stable",
        "commit_sha": "a1b2c3d4e5f67890abcdef1234567890abcdef12",
        "file_name": "lauda.tar.gz",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "staging_download_url": "https://gambi.2lp.in/lauda.tar.gz",
        "campo_desconhecido": "violacao_contrato"
    }"#;
    let res: Result<kombinat::contracts::gossnab::StagingArtifact, _> =
        serde_json::from_str(bad_json);
    assert!(
        res.is_err(),
        "Deve rejeitar campos nao declarados no schema externo"
    );
}

#[test]
fn test_sync_external_schema_function() {
    let tmp_dest = std::env::temp_dir().join("test_gossnab_schema.yaml");
    let fake_source = "openapi: 3.1.0\ninfo:\n  title: Mock\n  version: 1.0.0\n";
    let tmp_src = std::env::temp_dir().join("mock_openapi.yaml");
    fs::write(&tmp_src, fake_source).unwrap();

    let res = kombinat::contracts::sync_external_schema(&tmp_src, &tmp_dest);
    assert!(res.is_ok(), "Deve sincronizar schema com sucesso");
    assert!(tmp_dest.exists(), "Arquivo sincronizado deve existir");

    let _ = fs::remove_file(tmp_dest);
    let _ = fs::remove_file(tmp_src);
}
