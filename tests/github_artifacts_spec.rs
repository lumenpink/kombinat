//! Testes da redistribuição de artefatos das releases do GitHub
//! (kombinat#59 — spec-59; formato do lumen/gost-profile-kollontai#35).
//!
//! Aceite coberto: artefato estável chega à Banca; artefato da
//! prerelease dev (rolante) chega à Banca pelo mesmo caminho; o
//! índice da Pratilera é regenerado de um APK vindo de release;
//! reprocessar o mesmo artefato (versão + SHA) não duplica entrega.

use kombinat::cd::banca::{BancaConfig, BancaStore};
use kombinat::cd::delivery::DeliveryConfig;
use kombinat::cd::github_artifacts::{
    asset_version, parse_releases_json, plan_redistribution, redistribute, select_release,
    BancaSink, DeliveredLedger, PlannedDestination,
};
use kombinat::cd::pratilera::PratileraConfig;
use std::collections::HashMap;
use std::path::PathBuf;
use tempfile::tempdir;

const BIN_BYTES: &[u8] = b"binario-compilado-de-teste";
const APK_BYTES: &[u8] = b"apk-de-teste-lacraia";

fn releases_body() -> serde_json::Value {
    serde_json::json!([
        {
            "tag_name": "dev",
            "prerelease": true,
            "assets": [
                { "name": "lacraia-0.2.0-dev.362.apk",
                  "browser_download_url": "https://github.com/lumenpink/lacraia/releases/download/dev/lacraia-0.2.0-dev.362.apk",
                  "size": 22 },
                { "name": "lacraia-0.2.0-dev.362-linux-x86_64.tar.gz",
                  "browser_download_url": "https://github.com/lumenpink/lacraia/releases/download/dev/lacraia-0.2.0-dev.362-linux-x86_64.tar.gz",
                  "size": 26 }
            ]
        },
        {
            "tag_name": "v1.2.0",
            "prerelease": false,
            "assets": [
                { "name": "lacraia-1.2.0-linux-x86_64.tar.gz",
                  "browser_download_url": "https://github.com/lumenpink/lacraia/releases/download/v1.2.0/lacraia-1.2.0-linux-x86_64.tar.gz",
                  "size": 26 },
                { "name": "lacraia-1.2.0.apk",
                  "browser_download_url": "https://github.com/lumenpink/lacraia/releases/download/v1.2.0/lacraia-1.2.0.apk",
                  "size": 22 },
                { "name": "notes.txt",
                  "browser_download_url": "https://github.com/lumenpink/lacraia/releases/download/v1.2.0/notes.txt",
                  "size": 3 }
            ]
        }
    ])
}

fn config() -> DeliveryConfig {
    DeliveryConfig::from_toml(
        r#"
[project]
name = "lacraia"

[binaries]
name = "lacraia"
target = "banca"
platforms = ["linux-x86_64"]

[mobile]
name = "lacraia"
app_id = "in.lp2.lacraia"
target = "pratilera"
"#,
        "lacraia",
    )
    .expect("delivery.toml de teste")
}

#[derive(Default)]
struct FakeStore {
    objects: HashMap<String, Vec<u8>>,
    puts: Vec<String>,
}

impl BancaStore for FakeStore {
    fn put_object(
        &mut self,
        key: &str,
        data: &[u8],
        _content_type: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.puts.push(key.to_string());
        self.objects.insert(key.to_string(), data.to_vec());
        Ok(())
    }
    fn get_object(&mut self, key: &str) -> Result<Option<Vec<u8>>, Box<dyn std::error::Error>> {
        Ok(self.objects.get(key).cloned())
    }
    fn delete_object(&mut self, key: &str) -> Result<bool, Box<dyn std::error::Error>> {
        Ok(self.objects.remove(key).is_some())
    }
}

fn fetcher() -> impl Fn(&str) -> Result<Vec<u8>, String> {
    |url: &str| {
        if url.ends_with(".apk") {
            Ok(APK_BYTES.to_vec())
        } else if url.ends_with(".tar.gz") {
            Ok(BIN_BYTES.to_vec())
        } else {
            Err(format!("URL inesperada no teste: {}", url))
        }
    }
}

// ---------- Seleção de release e versão ----------

#[test]
fn select_release_follows_the_canonical_format() {
    let releases = parse_releases_json(&releases_body());
    assert_eq!(releases.len(), 2);

    let stable = select_release(&releases, "stable", Some("1.2.0")).expect("release da tag");
    assert_eq!(stable.tag_name, "v1.2.0");
    assert!(!stable.prerelease);
    assert_eq!(stable.assets.len(), 3);

    let dev = select_release(&releases, "dev", None).expect("prerelease rolante");
    assert_eq!(dev.tag_name, "dev");
    assert!(dev.prerelease);

    assert!(select_release(&releases, "stable", Some("9.9.9")).is_err());
    assert!(select_release(&releases, "stable", None).is_err());
    assert!(select_release(&releases, "beta", None).is_err());
}

#[test]
fn asset_version_extraction_from_canonical_names() {
    assert_eq!(
        asset_version("lacraia", "lacraia-0.2.0-dev.362.apk").as_deref(),
        Some("0.2.0-dev.362")
    );
    assert_eq!(
        asset_version("lacraia", "lacraia-1.2.0-linux-x86_64.tar.gz").as_deref(),
        Some("1.2.0")
    );
    assert_eq!(
        asset_version("cccp", "cccp-3.2.2-linux-x86_64.tar.gz").as_deref(),
        Some("3.2.2")
    );
    assert_eq!(asset_version("lacraia", "notes.txt"), None);
}

#[test]
fn plan_classifies_assets_by_delivery_config() {
    let releases = parse_releases_json(&releases_body());
    let stable = select_release(&releases, "stable", Some("1.2.0")).unwrap();
    let plan = plan_redistribution(&config(), stable, "stable", Some("1.2.0"));
    assert_eq!(plan.len(), 2, "notes.txt fica fora do plano: {:?}", plan);
    let banca = plan
        .iter()
        .find(|p| matches!(p.destination, PlannedDestination::Banca { .. }))
        .expect("binário planejado pra Banca");
    assert_eq!(banca.asset_name, "lacraia-1.2.0-linux-x86_64.tar.gz");
    assert_eq!(banca.version, "1.2.0");
    match &banca.destination {
        PlannedDestination::Banca { platform } => assert_eq!(platform, "linux-x86_64"),
        _ => unreachable!(),
    }
    let apk = plan
        .iter()
        .find(|p| matches!(p.destination, PlannedDestination::Pratilera))
        .expect("APK planejado pra Pratilera");
    assert_eq!(apk.version, "1.2.0");
}

// ---------- Redistribuição ponta a ponta ----------

struct Rig {
    store: FakeStore,
    cfg: BancaConfig,
    pratilera_dir: PathBuf,
    scratch: PathBuf,
    _tmp: tempfile::TempDir,
}

fn rig() -> Rig {
    let tmp = tempdir().expect("tempdir");
    let pratilera_dir = tmp.path().join("pratilera");
    let scratch = tmp.path().join("scratch");
    std::fs::create_dir_all(&pratilera_dir).unwrap();
    std::fs::create_dir_all(&scratch).unwrap();
    Rig {
        store: FakeStore::default(),
        cfg: BancaConfig::default(),
        pratilera_dir,
        scratch,
        _tmp: tmp,
    }
}

#[test]
fn stable_binary_reaches_banca_and_dev_apk_regenerates_pratilera_index() {
    let releases = parse_releases_json(&releases_body());
    let config = config();
    let mut rig = rig();
    let mut ledger = DeliveredLedger::default();
    let fetch = fetcher();

    // Estável → Banca.
    let stable = select_release(&releases, "stable", Some("1.2.0")).unwrap();
    let report = {
        let mut sink = BancaSink {
            store: &mut rig.store,
            cfg: &rig.cfg,
        };
        let pratilera = PratileraConfig {
            repo_dir: rig.pratilera_dir.clone(),
            retention_limit: 5,
        };
        redistribute(
            &config,
            stable,
            "stable",
            Some("1.2.0"),
            &mut ledger,
            &fetch,
            Some(&mut sink),
            Some(&pratilera),
            &rig.scratch,
        )
        .expect("redistribuição estável")
    };
    assert_eq!(report.delivered.len(), 2);
    let key = "banca-artifacts/lacraia/stable/lacraia-1.2.0-linux-x86_64.tar.gz";
    assert_eq!(
        rig.store.objects.get(key).map(|v| v.as_slice()),
        Some(BIN_BYTES),
        "o artefato estável está na Banca, byte a byte"
    );
    let manifest = rig
        .store
        .objects
        .get("banca-artifacts/banca.json")
        .expect("manifesto da Banca atualizado");
    let manifest_text = String::from_utf8_lossy(manifest);
    assert!(manifest_text.contains("\"lacraia\"") && manifest_text.contains("1.2.0"));

    // Dev (rolante) → APK regenera o índice da Pratilera.
    let dev = select_release(&releases, "dev", None).unwrap();
    let report = {
        let mut sink = BancaSink {
            store: &mut rig.store,
            cfg: &rig.cfg,
        };
        let pratilera = PratileraConfig {
            repo_dir: rig.pratilera_dir.clone(),
            retention_limit: 5,
        };
        redistribute(
            &config,
            dev,
            "dev",
            None,
            &mut ledger,
            &fetch,
            Some(&mut sink),
            Some(&pratilera),
            &rig.scratch,
        )
        .expect("redistribuição dev")
    };
    assert_eq!(report.delivered.len(), 2);
    let apk_path = rig.pratilera_dir.join("lacraia-0.2.0-dev.362.apk");
    assert_eq!(std::fs::read(&apk_path).unwrap(), APK_BYTES);
    let index = std::fs::read_to_string(rig.pratilera_dir.join("packages.json"))
        .expect("índice da Pratilera regenerado");
    assert!(
        index.contains("0.2.0-dev.362") && index.contains("lacraia-0.2.0-dev.362.apk"),
        "índice com a versão dev do artefato: {}",
        index
    );
    // E o binário dev foi pra Banca no canal nightly.
    let nightly_key = "banca-artifacts/lacraia/nightly/lacraia-0.2.0-dev.362-linux-x86_64.tar.gz";
    assert_eq!(
        rig.store.objects.get(nightly_key).map(|v| v.as_slice()),
        Some(BIN_BYTES)
    );
}

#[test]
fn reprocessing_the_same_artifacts_delivers_nothing_twice() {
    let releases = parse_releases_json(&releases_body());
    let config = config();
    let mut rig = rig();
    let mut ledger = DeliveredLedger::default();
    let fetch = fetcher();
    let dev = select_release(&releases, "dev", None).unwrap();

    let run = |rig: &mut Rig, ledger: &mut DeliveredLedger| {
        let mut sink = BancaSink {
            store: &mut rig.store,
            cfg: &rig.cfg,
        };
        let pratilera = PratileraConfig {
            repo_dir: rig.pratilera_dir.clone(),
            retention_limit: 5,
        };
        redistribute(
            &config,
            dev,
            "dev",
            None,
            ledger,
            &fetch,
            Some(&mut sink),
            Some(&pratilera),
            &rig.scratch,
        )
        .expect("redistribuição dev")
    };

    let first = run(&mut rig, &mut ledger);
    assert_eq!(first.delivered.len(), 2);
    let puts_after_first = rig.store.puts.len();
    assert!(puts_after_first > 0);

    let second = run(&mut rig, &mut ledger);
    assert!(
        second.delivered.is_empty(),
        "segunda passada não entrega nada: {:?}",
        second
    );
    assert_eq!(second.skipped_already_delivered.len(), 2);
    assert_eq!(
        rig.store.puts.len(),
        puts_after_first,
        "nenhum PUT novo na Banca ao reprocessar"
    );
    // O índice da Pratilera segue com uma única entrada do APK.
    let index = std::fs::read_to_string(rig.pratilera_dir.join("packages.json")).unwrap();
    assert_eq!(index.matches("\"lacraia-0.2.0-dev.362.apk\"").count(), 1);
}

// ---------- Fase 7: mutantes e fronteiras ----------

#[test]
fn stable_selection_never_takes_a_prerelease() {
    let body = serde_json::json!([
        { "tag_name": "v2.0.0", "prerelease": true, "assets": [] }
    ]);
    let releases = parse_releases_json(&body);
    assert!(
        select_release(&releases, "stable", Some("2.0.0")).is_err(),
        "prerelease com a tag da versão não é release estável"
    );
}

#[test]
fn plan_respects_absent_sections_and_dev_naming() {
    // Sem [mobile], o APK fica fora; sem [binaries], o binário fica fora.
    let only_binaries = DeliveryConfig::from_toml(
        "[project]\nname = \"lacraia\"\n\n[binaries]\nname = \"lacraia\"\ntarget = \"banca\"\nplatforms = [\"linux-x86_64\"]\n",
        "lacraia",
    )
    .unwrap();
    let releases = parse_releases_json(&releases_body());
    let stable = select_release(&releases, "stable", Some("1.2.0")).unwrap();
    let plan = plan_redistribution(&only_binaries, stable, "stable", Some("1.2.0"));
    assert_eq!(plan.len(), 1);
    assert!(matches!(plan[0].destination, PlannedDestination::Banca { .. }));

    // No dev, artefato fora da nomeação canônica não tem versão: fora do plano.
    let dev_body = serde_json::json!([
        { "tag_name": "dev", "prerelease": true, "assets": [
            { "name": "lacraia.apk", "browser_download_url": "https://x/lacraia.apk", "size": 1 }
        ]}
    ]);
    let dev_releases = parse_releases_json(&dev_body);
    let dev = select_release(&dev_releases, "dev", None).unwrap();
    assert!(plan_redistribution(&config(), dev, "dev", None).is_empty());
    assert_eq!(asset_version("lacraia", "outroapp-1.0.0.apk"), None);
    assert_eq!(asset_version("lacraia", "lacraia-.apk"), None);
}

#[test]
fn same_version_with_new_bytes_is_a_new_artifact() {
    // Idempotência é por versão + SHA: rebuild com bytes diferentes
    // da mesma versão É artefato novo e deve ser entregue.
    let releases = parse_releases_json(&releases_body());
    let config = config();
    let mut rig = rig();
    let mut ledger = DeliveredLedger::default();
    let dev = select_release(&releases, "dev", None).unwrap();

    let run_with = |rig: &mut Rig,
                    ledger: &mut DeliveredLedger,
                    bytes: &'static [u8]| {
        let fetch = move |url: &str| {
            if url.ends_with(".tar.gz") {
                Ok(bytes.to_vec())
            } else if url.ends_with(".apk") {
                Ok(APK_BYTES.to_vec())
            } else {
                Err("url inesperada".to_string())
            }
        };
        let mut sink = BancaSink {
            store: &mut rig.store,
            cfg: &rig.cfg,
        };
        let pratilera = PratileraConfig {
            repo_dir: rig.pratilera_dir.clone(),
            retention_limit: 5,
        };
        redistribute(
            &config,
            dev,
            "dev",
            None,
            ledger,
            &fetch,
            Some(&mut sink),
            Some(&pratilera),
            &rig.scratch,
        )
        .expect("redistribuição")
    };

    let first = run_with(&mut rig, &mut ledger, BIN_BYTES);
    assert_eq!(first.delivered.len(), 2);
    let second = run_with(&mut rig, &mut ledger, b"binario-rebuild-diferente");
    assert_eq!(
        second.delivered,
        vec!["lacraia-0.2.0-dev.362-linux-x86_64.tar.gz".to_string()],
        "só o binário mudou de SHA: só ele é entregue de novo"
    );
    assert_eq!(
        second.skipped_already_delivered,
        vec!["lacraia-0.2.0-dev.362.apk".to_string()]
    );
}

#[test]
fn cli_parses_redistribute() {
    use clap::Parser;
    use kombinat::cli::{Cli, Commands};
    let cli = Cli::try_parse_from([
        "kn",
        "redistribute",
        "--repo",
        "lumenpink/lacraia",
        "--channel",
        "stable",
        "--version",
        "1.2.0",
    ])
    .expect("parse do redistribute");
    match cli.command {
        Some(Commands::Redistribute(args)) => {
            assert_eq!(args.repo, "lumenpink/lacraia");
            assert_eq!(args.channel, "stable");
            assert_eq!(args.version.as_deref(), Some("1.2.0"));
        }
        other => panic!("esperava Commands::Redistribute, veio {:?}", other),
    }
}

#[test]
fn ledger_roundtrip_and_missing_sink_is_an_error() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("ledger.json");
    let mut ledger = DeliveredLedger::default();
    ledger.record("lacraia", "1.2.0", "stable", "lacraia-1.2.0.apk", "abc123");
    ledger.save(&path).expect("salva o livro");
    let loaded = DeliveredLedger::load(&path).expect("carrega o livro");
    assert!(loaded.contains("lacraia", "1.2.0", "abc123"));
    assert!(!loaded.contains("lacraia", "1.2.0", "outro-sha"));

    // Destino planejado sem o sink correspondente é erro de fiação.
    let releases = parse_releases_json(&releases_body());
    let stable = select_release(&releases, "stable", Some("1.2.0")).unwrap();
    let mut ledger = DeliveredLedger::default();
    let scratch = dir.path().join("scratch");
    std::fs::create_dir_all(&scratch).unwrap();
    let err = redistribute(
        &config(),
        stable,
        "stable",
        Some("1.2.0"),
        &mut ledger,
        &fetcher(),
        None,
        None,
        &scratch,
    )
    .expect_err("sem sink da Banca o plano não executa");
    assert!(!err.is_empty());
}
