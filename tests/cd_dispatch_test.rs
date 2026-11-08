use kombinat::contracts::gossnab::StagingArtifact;
use uuid::Uuid;

#[test]
fn test_dispatch_artifact_validation_and_staging_purge() {
    let artifact = StagingArtifact {
        id: Uuid::new_v4(),
        app: "lauda".to_string(),
        version: "1.4.0".to_string(),
        channel: "stable".to_string(),
        commit_sha: "a1b2c3d4e5f67890abcdef1234567890abcdef12".to_string(),
        file_name: "lauda-x86_64-linux.tar.gz".to_string(),
        sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
        staging_download_url:
            "https://gambi.2lp.in/api/packages/lumen/generic/lauda/1.4.0/lauda.tar.gz".to_string(),
    };

    // Teste de validação de integridade sha256
    let valid_data = b""; // hash de b"" é e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
    let is_valid = kombinat::cd::verify_sha256(valid_data, &artifact.sha256);
    assert!(is_valid, "Deve validar hash SHA-256 do binario");

    let bad_data = b"dados_adulterados";
    let is_bad = kombinat::cd::verify_sha256(bad_data, &artifact.sha256);
    assert!(!is_bad, "Deve rejeitar binario com hash divergente");

    // Teste de geração de rota de purga
    let purge_url = kombinat::cd::build_gambi_purge_url("lumen", &artifact);
    assert_eq!(
        purge_url,
        "https://gambi.2lp.in/api/packages/lumen/generic/lauda/1.4.0/lauda-x86_64-linux.tar.gz"
    );
}
