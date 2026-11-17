use kombinat::cd::banca::{
    BancaConfig, BancaEntry, BancaManifest, apply_banca_retention_and_sync, build_banca_object_key,
};

#[test]
fn test_build_banca_object_key() {
    let key = build_banca_object_key("gossnab", "stable", "gossnabd-x86_64-linux");
    assert_eq!(key, "banca-artifacts/gossnab/stable/gossnabd-x86_64-linux");
}

#[test]
fn test_banca_manifest_serialization_and_entry_upsert() {
    let mut manifest = BancaManifest::default();
    assert_eq!(manifest.version, 1);
    assert!(manifest.entries.is_empty());

    let entry = BancaEntry {
        app: "cccp".to_string(),
        version: "3.0.0".to_string(),
        channel: "stable".to_string(),
        platform: "x86_64-unknown-linux-gnu".to_string(),
        url: "https://banca.2lp.in/banca-artifacts/cccp/stable/cccp-x86_64-linux".to_string(),
        sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
        size_bytes: 1234567,
        published_at: "2026-11-16T22:00:00Z".to_string(),
    };

    manifest.upsert_entry(entry.clone());
    assert_eq!(manifest.entries.len(), 1);

    // Re-upsert da mesma versão/app/platform substitui a entrada existente
    let mut updated = entry.clone();
    updated.size_bytes = 1234999;
    manifest.upsert_entry(updated);
    assert_eq!(manifest.entries.len(), 1);
    assert_eq!(manifest.entries[0].size_bytes, 1234999);
}

#[test]
fn test_banca_retention_purges_excess_manifest_entries_and_objects() {
    let mut manifest = BancaManifest::default();

    // Adiciona 7 versões estáveis
    for i in 1..=7 {
        manifest.upsert_entry(BancaEntry {
            app: "kn".to_string(),
            version: format!("1.0.{}", i),
            channel: "stable".to_string(),
            platform: "x86_64-unknown-linux-gnu".to_string(),
            url: format!(
                "https://banca.2lp.in/banca-artifacts/kn/stable/kn-1.0.{}",
                i
            ),
            sha256: format!("hash{}", i),
            size_bytes: 1000,
            published_at: format!("2026-11-16T22:0{}:00Z", i),
        });
    }

    assert_eq!(manifest.entries.len(), 7);

    // Retenção estável máxima: 5
    let (retained_entries, purged_keys) =
        apply_banca_retention_and_sync(&mut manifest, "kn", "stable", 5);

    assert_eq!(retained_entries.len(), 5);
    assert_eq!(purged_keys.len(), 2);
    assert_eq!(manifest.entries.len(), 5);

    // Os dois mais antigos (1.0.1 e 1.0.2) devem estar na lista de purga
    assert!(purged_keys.iter().any(|k| k.contains("1.0.1")));
    assert!(purged_keys.iter().any(|k| k.contains("1.0.2")));
}

#[test]
fn test_banca_config_defaults_and_env_overrides() {
    let cfg = BancaConfig::default();
    assert_eq!(cfg.bucket, "banca-artifacts");
    assert_eq!(cfg.max_stable, 5);
    assert_eq!(cfg.max_nightly, 10);
    assert_eq!(cfg.public_base_url, "https://banca.2lp.in");
}

#[test]
fn test_cli_parsing_publish_banca() {
    use clap::Parser;
    use kombinat::cli::{Cli, Commands, PublishCommands};

    let args = [
        "kn",
        "publish",
        "banca",
        "/tmp/kn-x86_64-linux",
        "--app",
        "kn",
        "--version",
        "0.2.0",
        "--channel",
        "stable",
        "--platform",
        "x86_64-unknown-linux-gnu",
    ];

    let cli = Cli::try_parse_from(args).expect("parsing kn publish banca must succeed");
    match cli.command {
        Some(Commands::Publish(p)) => match p.command {
            PublishCommands::Banca(b) => {
                assert_eq!(b.app, "kn");
                assert_eq!(b.version, "0.2.0");
                assert_eq!(b.channel, "stable");
                assert_eq!(b.platform, "x86_64-unknown-linux-gnu");
                assert!(b.purge_gambi);
            }
            _ => panic!("deve ser PublishCommands::Banca"),
        },
        _ => panic!("deve parsear como Publish"),
    }
}

#[test]
fn test_mutation_banca_retention_below_limit_purges_zero() {
    let mut manifest = BancaManifest::default();
    manifest.upsert_entry(BancaEntry {
        app: "cccp".to_string(),
        version: "3.0.0".to_string(),
        channel: "stable".to_string(),
        platform: "x86_64-linux".to_string(),
        url: "https://banca.2lp.in/banca-artifacts/cccp/stable/cccp".to_string(),
        sha256: "hash".to_string(),
        size_bytes: 500,
        published_at: "2026-11-16T22:00:00Z".to_string(),
    });

    let (retained, purged) = apply_banca_retention_and_sync(&mut manifest, "cccp", "stable", 5);
    assert_eq!(retained.len(), 1);
    assert!(
        purged.is_empty(),
        "nenhum item deve ser purgado se abaixo do limite"
    );
}

#[test]
fn test_mutation_gambi_purge_network_failure_handling() {
    use kombinat::cd::banca::purge_gambi_staging;

    // Host inexistente deve falhar de forma limpa retornando Err
    let result = purge_gambi_staging(
        "http://127.0.0.1:59999",
        "lumen",
        "app",
        "1.0.0",
        "bin",
        "dummy-token",
    );
    assert!(
        result.is_err(),
        "deve capturar falha de conexão e retornar Err"
    );
}
