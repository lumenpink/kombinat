//! Contrato do ticket #78: curadoria da Banca encadeada na
//! delivery — payload da receita, idempotência por livro-razão e
//! integração por branch + PR com forja falsa e repo local.

use kombinat::cd::cascade::{BumpForge, CombinedStatus, PrInfo};
use kombinat::cd::curation::{
    CurationAsset, CurationLedger, CurationOutcome, CurationRequest, build_pipeline_payload,
    curation_key, integrate_curation, run_curation,
};
use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

fn req() -> CurationRequest {
    CurationRequest {
        app: "tatupeba".to_string(),
        channel: "nightly".to_string(),
        version: "0.1.0-dev.88".to_string(),
        commit: "0123456789abcdef0123456789abcdef01234567".to_string(),
        assets: vec![CurationAsset {
            filename: "tatupeba-linux-amd64.tar.gz".to_string(),
            sha256: "a".repeat(64),
            size: Some(42),
        }],
    }
}

#[test]
fn test_payload_shape_for_banca_pipeline() {
    let payload = build_pipeline_payload(&req());
    assert_eq!(payload["app"], "tatupeba");
    assert_eq!(payload["channel"], "nightly");
    assert_eq!(payload["version"], "0.1.0-dev.88");
    assert_eq!(payload["repo_slug"], "lumen/tatupeba");
    let asset = &payload["assets"][0];
    assert_eq!(asset["filename"], "tatupeba-linux-amd64.tar.gz");
    assert_eq!(asset["sha256"], "a".repeat(64));
    assert_eq!(asset["size"], 42);
    assert!(
        asset["url"]
            .as_str()
            .unwrap()
            .contains("tatupeba/nightly/tatupeba-linux-amd64.tar.gz"),
        "url: {}",
        asset["url"]
    );
}

#[test]
fn test_curation_key_is_app_channel_version() {
    assert_eq!(curation_key(&req()), "tatupeba|nightly|0.1.0-dev.88");
}

#[test]
fn test_ledger_roundtrip_persists() {
    let tmp = tempdir().unwrap();
    let path = tmp.path().join("ledger.json");
    let mut ledger = CurationLedger::load(&path).unwrap();
    assert!(!ledger.contains("tatupeba|nightly|0.1.0-dev.88"));
    ledger.record("tatupeba|nightly|0.1.0-dev.88").unwrap();
    let reloaded = CurationLedger::load(&path).unwrap();
    assert!(reloaded.contains("tatupeba|nightly|0.1.0-dev.88"));
}

#[test]
fn test_run_curation_skips_when_ledger_has_key() {
    let tmp = tempdir().unwrap();
    let mut ledger = CurationLedger::load(&tmp.path().join("l.json")).unwrap();
    ledger.record(&curation_key(&req())).unwrap();
    let called = RefCell::new(false);
    let outcome = run_curation(&req(), &mut ledger, &|_r| {
        *called.borrow_mut() = true;
        Ok(CurationOutcome::NoChanges)
    })
    .unwrap();
    assert_eq!(outcome, CurationOutcome::Skipped);
    assert!(!*called.borrow(), "executor não pode rodar em skip");
}

#[test]
fn test_run_curation_records_on_success_and_not_on_error() {
    let tmp = tempdir().unwrap();
    let mut ledger = CurationLedger::load(&tmp.path().join("l.json")).unwrap();
    let outcome = run_curation(&req(), &mut ledger, &|_r| {
        Ok(CurationOutcome::Integrated { pr: 7 })
    })
    .unwrap();
    assert_eq!(outcome, CurationOutcome::Integrated { pr: 7 });
    assert!(ledger.contains(&curation_key(&req())));

    let mut ledger2 = CurationLedger::load(&tmp.path().join("l2.json")).unwrap();
    let err = run_curation(&req(), &mut ledger2, &|_r| {
        Err("ERR_CURATION_RECIPE_FAILED: boom".to_string())
    })
    .expect_err("erro do executor propaga");
    assert!(err.contains("ERR_CURATION_RECIPE_FAILED"));
    assert!(
        !ledger2.contains(&curation_key(&req())),
        "falha não se regista — curadoria segue tentável"
    );
}

struct FakeForge {
    status: String,
}

impl BumpForge for FakeForge {
    fn create_or_find_pr(
        &self,
        _repo: &str,
        _head_branch: &str,
        _title: &str,
        _body: &str,
    ) -> Result<PrInfo, String> {
        Ok(PrInfo {
            number: 7,
            head_sha: "deadbeef".to_string(),
        })
    }
    fn combined_status(&self, _repo: &str, _sha: &str) -> Result<CombinedStatus, String> {
        Ok(CombinedStatus {
            state: self.status.clone(),
            contexts: vec![],
        })
    }
    fn merge_pr(&self, _repo: &str, _number: u64) -> Result<bool, String> {
        Ok(true)
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {:?}: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
}

fn make_banca_repo() -> (tempfile::TempDir, std::path::PathBuf) {
    let tmp = tempdir().unwrap();
    let repo = tmp.path().join("banca");
    fs::create_dir_all(repo.join("site/downloads")).unwrap();
    fs::write(repo.join("site/downloads/catalog.json"), "{\"apps\":{}}").unwrap();
    git(&repo, &["init", "-b", "main"]);
    git(&repo, &["config", "user.email", "t@t.t"]);
    git(&repo, &["config", "user.name", "Teste"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-m", "init"]);
    (tmp, repo)
}

#[test]
fn test_integrate_curation_merges_pr_with_recipe_diff() {
    let (_tmp, repo) = make_banca_repo();
    let forge = FakeForge {
        status: "success".to_string(),
    };
    let outcome = integrate_curation(
        &forge,
        &repo.to_string_lossy(),
        &req(),
        |checkout: &Path, _r: &CurationRequest| {
            fs::write(
                checkout.join("site/downloads/catalog.json"),
                "{\"apps\":{\"tatupeba\":{}}}",
            )
            .map_err(|e| e.to_string())
        },
        1,
        &|| {},
    )
    .expect("integração deve concluir");
    assert_eq!(outcome, CurationOutcome::Integrated { pr: 7 });
}

#[test]
fn test_integrate_curation_no_diff_no_pr() {
    let (_tmp, repo) = make_banca_repo();
    let forge = FakeForge {
        status: "success".to_string(),
    };
    let outcome = integrate_curation(
        &forge,
        &repo.to_string_lossy(),
        &req(),
        |_checkout: &Path, _r: &CurationRequest| Ok(()),
        1,
        &|| {},
    )
    .expect("sem diff é NoChanges, não erro");
    assert_eq!(outcome, CurationOutcome::NoChanges);
}

#[test]
fn test_integrate_curation_pending_ci_leaves_pr_open_loudly() {
    let (_tmp, repo) = make_banca_repo();
    let forge = FakeForge {
        status: "pending".to_string(),
    };
    let outcome = integrate_curation(
        &forge,
        &repo.to_string_lossy(),
        &req(),
        |checkout: &Path, _r: &CurationRequest| {
            fs::write(checkout.join("site/downloads/catalog.json"), "{}").map_err(|e| e.to_string())
        },
        1,
        &|| {},
    )
    .expect("CI pendente não é erro de integração — é PR aberto visível");
    assert_eq!(outcome, CurationOutcome::PrOpened { pr: 7 });
}

#[test]
fn test_run_curation_pr_opened_is_not_recorded() {
    // PR aberto aguardando verde não é curadoria concluída: o
    // livro não regista, para a próxima execução retentar a
    // integração (mutação dirigida da ph7).
    let tmp = tempdir().unwrap();
    let mut ledger = CurationLedger::load(&tmp.path().join("l3.json")).unwrap();
    let outcome = run_curation(&req(), &mut ledger, &|_r| {
        Ok(CurationOutcome::PrOpened { pr: 9 })
    })
    .unwrap();
    assert_eq!(outcome, CurationOutcome::PrOpened { pr: 9 });
    assert!(!ledger.contains(&curation_key(&req())));
}
