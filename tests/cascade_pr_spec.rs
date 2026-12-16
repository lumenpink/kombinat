//! Testes da cascata sem verificação local (kombinat#60 — spec-60).
//!
//! Aceite coberto: o bump vira branch + PR na forja; verde lido no
//! run mergeia via API; vermelho não mergeia e o PR fica aberto com
//! o run identificado; nenhum `cargo check` no caminho do bump e
//! nenhum push direto na main.

use kombinat::cd::cascade::{
    BumpForge, BumpOutcome, CombinedStatus, PrInfo, await_ci_and_merge, bump_branch_name,
    clone_commit_and_open_pr_with_url, parse_combined_status, parse_pr_info,
};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::Path;
use tempfile::tempdir;

// ---------- Dublê da forja ----------

#[derive(Default)]
struct FakeForge {
    created: RefCell<Vec<(String, String)>>,
    statuses: RefCell<VecDeque<CombinedStatus>>,
    merge_calls: RefCell<usize>,
    merge_result: bool,
    status_queries: RefCell<usize>,
}

impl FakeForge {
    fn with_statuses(states: Vec<CombinedStatus>) -> Self {
        Self {
            statuses: RefCell::new(states.into()),
            merge_result: true,
            ..Default::default()
        }
    }
}

impl BumpForge for FakeForge {
    fn create_or_find_pr(
        &self,
        _repo: &str,
        head_branch: &str,
        title: &str,
        _body: &str,
    ) -> Result<PrInfo, String> {
        self.created
            .borrow_mut()
            .push((head_branch.to_string(), title.to_string()));
        Ok(PrInfo {
            number: 7,
            head_sha: "0123456789abcdef0123456789abcdef01234567".to_string(),
        })
    }
    fn combined_status(&self, _repo: &str, _sha: &str) -> Result<CombinedStatus, String> {
        *self.status_queries.borrow_mut() += 1;
        Ok(self
            .statuses
            .borrow_mut()
            .pop_front()
            .unwrap_or(CombinedStatus {
                state: "pending".to_string(),
                contexts: vec![],
            }))
    }
    fn merge_pr(&self, _repo: &str, _number: u64) -> Result<bool, String> {
        *self.merge_calls.borrow_mut() += 1;
        Ok(self.merge_result)
    }
}

fn status(state: &str) -> CombinedStatus {
    CombinedStatus {
        state: state.to_string(),
        contexts: vec![(
            "CI / Checks".to_string(),
            state.to_string(),
            "https://gambi.2lp.in/run/1".to_string(),
        )],
    }
}

fn pr() -> PrInfo {
    PrInfo {
        number: 7,
        head_sha: "0123456789abcdef0123456789abcdef01234567".to_string(),
    }
}

// ---------- await_ci_and_merge ----------

#[test]
fn green_on_first_poll_merges_via_forge() {
    let forge = FakeForge::with_statuses(vec![status("success")]);
    let sleeps = RefCell::new(0usize);
    let outcome = await_ci_and_merge(&forge, "repo", &pr(), 5, &|| {
        *sleeps.borrow_mut() += 1;
    })
    .expect("fluxo verde");
    assert!(matches!(outcome, BumpOutcome::Merged { pr: 7 }));
    assert_eq!(*forge.merge_calls.borrow(), 1);
}

#[test]
fn pending_then_green_waits_and_merges() {
    let forge = FakeForge::with_statuses(vec![
        status("pending"),
        status("pending"),
        status("success"),
    ]);
    let sleeps = RefCell::new(0usize);
    let outcome = await_ci_and_merge(&forge, "repo", &pr(), 5, &|| {
        *sleeps.borrow_mut() += 1;
    })
    .expect("fluxo com espera");
    assert!(matches!(outcome, BumpOutcome::Merged { pr: 7 }));
    assert_eq!(*forge.status_queries.borrow(), 3);
    assert_eq!(
        *sleeps.borrow(),
        2,
        "dorme entre consultas, não em loop seco"
    );
}

#[test]
fn red_never_merges_and_reports_the_run() {
    let forge = FakeForge::with_statuses(vec![status("failure")]);
    let outcome = await_ci_and_merge(&forge, "repo", &pr(), 5, &|| {})
        .expect("fluxo vermelho não é erro do chamador");
    match outcome {
        BumpOutcome::Red { pr, status } => {
            assert_eq!(pr, 7);
            assert_eq!(status.state, "failure");
            assert_eq!(status.contexts.len(), 1);
            assert_eq!(status.contexts[0].2, "https://gambi.2lp.in/run/1");
        }
        other => panic!("esperava Red, veio {:?}", other),
    }
    assert_eq!(*forge.merge_calls.borrow(), 0, "vermelho nunca mergeia");
}

#[test]
fn pending_forever_exhausts_the_budget_without_merging() {
    let forge = FakeForge::with_statuses(vec![]);
    let outcome = await_ci_and_merge(&forge, "repo", &pr(), 3, &|| {}).expect("fluxo pendente");
    assert!(matches!(outcome, BumpOutcome::Pending { pr: 7 }));
    assert_eq!(
        *forge.status_queries.borrow(),
        3,
        "orçamento de tentativas respeitado"
    );
    assert_eq!(*forge.merge_calls.borrow(), 0);
}

#[test]
fn forge_saying_not_merged_is_an_error() {
    let mut forge = FakeForge::with_statuses(vec![status("success")]);
    forge.merge_result = false;
    let err = await_ci_and_merge(&forge, "repo", &pr(), 5, &|| {})
        .expect_err("merge não confirmado pela forja é erro — a forja é a verdade");
    assert!(!err.is_empty());
}

// ---------- Peças puras ----------

#[test]
fn branch_name_and_payload_parsing() {
    assert_eq!(bump_branch_name("cccp", "3.2.2"), "cascade/bump-cccp-3.2.2");
    assert_eq!(
        bump_branch_name("gost-profile-lilya", "2.3.0-dev.1+meta"),
        "cascade/bump-gost-profile-lilya-2.3.0-dev.1-meta"
    );

    let status_body = serde_json::json!({
        "state": "success",
        "statuses": [
            { "context": "CI / Checks", "status": "success", "target_url": "/run/9" },
            { "context": "CI / Build", "status": "success", "target_url": "/run/10" }
        ]
    });
    let parsed = parse_combined_status(&status_body);
    assert_eq!(parsed.state, "success");
    assert_eq!(parsed.contexts.len(), 2);
    assert_eq!(parsed.contexts[0].0, "CI / Checks");

    let pr_body = serde_json::json!({ "number": 42, "head": { "sha": "abc123" } });
    let info = parse_pr_info(&pr_body).expect("PR parseável");
    assert_eq!(info.number, 42);
    assert_eq!(info.head_sha, "abc123");
}

// ---------- Fluxo git + PR contra remote local ----------

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git");
    assert!(
        out.status.success(),
        "git {:?} falhou: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn fixture_remote() -> (tempfile::TempDir, String, String) {
    let dir = tempdir().expect("tempdir");
    let work = dir.path().join("work");
    std::fs::create_dir_all(&work).unwrap();
    git(&work, &["init", "-b", "main"]);
    git(&work, &["config", "user.email", "teste@2lp.in"]);
    git(&work, &["config", "user.name", "Teste"]);
    std::fs::write(work.join("VERSION.txt"), "1.0.0\n").unwrap();
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-m", "base"]);
    let main_sha = git(&work, &["rev-parse", "HEAD"]);
    let bare = dir.path().join("remote.git");
    git(
        dir.path(),
        &[
            "clone",
            "--bare",
            work.to_str().unwrap(),
            bare.to_str().unwrap(),
        ],
    );
    (dir, bare.to_string_lossy().to_string(), main_sha)
}

#[test]
fn bump_pushes_a_branch_opens_pr_and_merges_on_green() {
    let (_dir, remote, main_sha) = fixture_remote();
    let forge = FakeForge::with_statuses(vec![status("success")]);

    let outcome = clone_commit_and_open_pr_with_url(
        &remote,
        "downstream",
        "cccp",
        "3.2.2",
        "chore(deps): bump cccp to 3.2.2",
        false,
        &forge,
        5,
        &|| {},
        |repo_dir| {
            std::fs::write(repo_dir.join("VERSION.txt"), "3.2.2\n").map_err(|e| e.to_string())
        },
    )
    .expect("fluxo do bump");

    assert!(matches!(outcome, BumpOutcome::Merged { pr: 7 }));
    // A branch do bump existe no remote; a main NÃO se moveu.
    let bare = Path::new(&remote);
    let branch_sha = git(bare, &["rev-parse", "refs/heads/cascade/bump-cccp-3.2.2"]);
    assert_ne!(branch_sha, main_sha);
    assert_eq!(git(bare, &["rev-parse", "main"]), main_sha);
    // O commit da branch carrega o bump.
    let content = git(bare, &["show", "cascade/bump-cccp-3.2.2:VERSION.txt"]);
    assert_eq!(content, "3.2.2");
    // O PR foi aberto com a branch e o título do bump.
    let created = forge.created.borrow();
    assert_eq!(created.len(), 1);
    assert_eq!(created[0].0, "cascade/bump-cccp-3.2.2");
    assert_eq!(created[0].1, "chore(deps): bump cccp to 3.2.2");
}

#[test]
fn bump_without_changes_opens_no_pr() {
    let (_dir, remote, _main_sha) = fixture_remote();
    let forge = FakeForge::with_statuses(vec![status("success")]);
    let outcome = clone_commit_and_open_pr_with_url(
        &remote,
        "downstream",
        "cccp",
        "3.2.2",
        "chore(deps): bump cccp to 3.2.2",
        false,
        &forge,
        5,
        &|| {},
        |_repo_dir| Ok(()),
    )
    .expect("fluxo sem mudanças");
    assert!(matches!(outcome, BumpOutcome::NoChanges));
    assert!(forge.created.borrow().is_empty());
    assert_eq!(*forge.merge_calls.borrow(), 0);
}

// ---------- Fase 7: mutantes e fronteiras ----------

#[test]
fn zero_attempt_budget_still_queries_once() {
    let forge = FakeForge::with_statuses(vec![status("success")]);
    let outcome = await_ci_and_merge(&forge, "repo", &pr(), 0, &|| {}).expect("orçamento zero");
    assert!(matches!(outcome, BumpOutcome::Merged { pr: 7 }));
    assert_eq!(*forge.status_queries.borrow(), 1);
}

#[test]
fn status_query_error_propagates_without_merging() {
    struct ErrForge;
    impl BumpForge for ErrForge {
        fn create_or_find_pr(
            &self,
            _repo: &str,
            _head: &str,
            _title: &str,
            _body: &str,
        ) -> Result<PrInfo, String> {
            unreachable!()
        }
        fn combined_status(&self, _repo: &str, _sha: &str) -> Result<CombinedStatus, String> {
            Err("forja fora do ar".to_string())
        }
        fn merge_pr(&self, _repo: &str, _number: u64) -> Result<bool, String> {
            panic!("merge jamais é chamado quando a leitura do status falha");
        }
    }
    let err = await_ci_and_merge(&ErrForge, "repo", &pr(), 3, &|| {})
        .expect_err("erro de leitura se propaga");
    assert!(err.contains("forja fora do ar"));
    assert!(parse_pr_info(&serde_json::json!({ "number": 3 })).is_none());
}

#[test]
fn dry_run_reports_without_pushing_or_pr() {
    let (_dir, remote, main_sha) = fixture_remote();
    let forge = FakeForge::with_statuses(vec![status("success")]);
    let outcome = clone_commit_and_open_pr_with_url(
        &remote,
        "downstream",
        "cccp",
        "3.2.2",
        "chore(deps): bump cccp to 3.2.2",
        true,
        &forge,
        5,
        &|| {},
        |repo_dir| {
            std::fs::write(repo_dir.join("VERSION.txt"), "3.2.2\n").map_err(|e| e.to_string())
        },
    )
    .expect("dry-run");
    assert!(matches!(outcome, BumpOutcome::DryRun));
    let bare = Path::new(&remote);
    assert_eq!(git(bare, &["rev-parse", "main"]), main_sha);
    let branches = git(bare, &["branch", "--list", "cascade/*"]);
    assert!(
        branches.is_empty(),
        "dry-run não empurra branch: {}",
        branches
    );
    assert!(forge.created.borrow().is_empty());
}

#[test]
fn red_ci_end_to_end_leaves_pr_branch_and_main_untouched() {
    let (_dir, remote, main_sha) = fixture_remote();
    let forge = FakeForge::with_statuses(vec![status("failure")]);
    let outcome = clone_commit_and_open_pr_with_url(
        &remote,
        "downstream",
        "cccp",
        "3.2.2",
        "chore(deps): bump cccp to 3.2.2",
        false,
        &forge,
        5,
        &|| {},
        |repo_dir| {
            std::fs::write(repo_dir.join("VERSION.txt"), "3.2.2\n").map_err(|e| e.to_string())
        },
    )
    .expect("fluxo vermelho");
    match outcome {
        BumpOutcome::Red { pr, status } => {
            assert_eq!(pr, 7);
            assert_eq!(status.state, "failure");
        }
        other => panic!("esperava Red, veio {:?}", other),
    }
    assert_eq!(*forge.merge_calls.borrow(), 0);
    let bare = Path::new(&remote);
    // A branch do bump existe (o PR está aberto na forja), a main não se moveu.
    assert!(
        git(
            bare,
            &[
                "rev-parse",
                "--verify",
                "refs/heads/cascade/bump-cccp-3.2.2"
            ]
        )
        .len()
            == 40
    );
    assert_eq!(git(bare, &["rev-parse", "main"]), main_sha);
}

// ---------- Regressão de fonte: o portão antigo sumiu ----------

#[test]
fn cascade_source_has_no_local_check_and_no_direct_main_push() {
    let source = include_str!("../src/cd/cascade.rs");
    assert!(
        !source.contains("cargo check"),
        "a pré-validação por compilação local saiu do caminho do bump"
    );
    assert!(
        !source.contains("\"check\", \"--workspace\""),
        "nenhuma invocação de verificação por compilação resta na cascata"
    );
    assert!(
        !source.contains("\"push\", \"origin\", \"main\""),
        "push direto na main fere o merge exclusivo da forja"
    );
}
