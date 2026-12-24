//! Testes do publish da dev sob despacho (kombinat#58 — spec-58;
//! contrato com o gossnab#94).
//!
//! Aceite coberto: despacho com SHA X publica exatamente o commit X;
//! SHA inexistente/divergente falha sem publicar; nenhum publish
//! acontece sem despacho correspondente do Gossnab.

use kombinat::cd::crate_publish::{
    CratePublishRequest, DispatchView, checkout_exact_sha, dispatch_authorizes,
    parse_dispatches_json, parse_repo_full_name, publish_dev_crate, validate_sha,
};
use std::cell::RefCell;
use std::path::Path;
use tempfile::tempdir;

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

/// Repo local com dois commits: sha1 tem o manifesto da crate-teste;
/// sha2 muda src/lib.rs (marcador v2).
fn fixture_repo() -> (tempfile::TempDir, String, String) {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.email", "teste@2lp.in"]);
    git(root, &["config", "user.name", "Teste"]);
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"crate-teste\"\nversion = \"0.3.0-dev.7\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src").join("lib.rs"), "pub const V: u8 = 1;\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-m", "c1"]);
    let sha1 = git(root, &["rev-parse", "HEAD"]);
    std::fs::write(root.join("src").join("lib.rs"), "pub const V: u8 = 2;\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-m", "c2"]);
    let sha2 = git(root, &["rev-parse", "HEAD"]);
    (dir, sha1, sha2)
}

fn dispatch(app: &str, version: &str, status: &str) -> DispatchView {
    DispatchView {
        app: app.to_string(),
        version: version.to_string(),
        kind: "publish-dev".to_string(),
        status: status.to_string(),
    }
}

// ---------- Validações puras ----------

#[test]
fn repo_full_name_and_sha_validation() {
    assert_eq!(
        parse_repo_full_name("lumen/cccp").unwrap(),
        ("lumen".to_string(), "cccp".to_string())
    );
    for bad in ["sem-barra", "/cccp", "lumen/", "a/b/c", ""] {
        assert!(
            parse_repo_full_name(bad).is_err(),
            "'{}' deve ser recusado",
            bad
        );
    }
    assert!(validate_sha("0123456789abcdef0123456789abcdef01234567").is_ok());
    for bad in ["f1e2d3c4", "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz", ""] {
        assert!(validate_sha(bad).is_err(), "'{}' deve ser recusado", bad);
    }
}

#[test]
fn dispatch_authorization_is_exact_and_live() {
    let sha = "0123456789abcdef0123456789abcdef01234567";
    // Despacho vivo (pending/running) do par exato autoriza.
    assert!(dispatch_authorizes(
        &[dispatch("cccp", sha, "pending")],
        "cccp",
        sha
    ));
    assert!(dispatch_authorizes(
        &[dispatch("cccp", sha, "running")],
        "cccp",
        sha
    ));
    // Status encerrado não é o despacho vivo que disparou a execução.
    assert!(!dispatch_authorizes(
        &[dispatch("cccp", sha, "success")],
        "cccp",
        sha
    ));
    assert!(!dispatch_authorizes(
        &[dispatch("cccp", sha, "failed")],
        "cccp",
        sha
    ));
    // SHA, app ou kind diversos não autorizam.
    assert!(!dispatch_authorizes(
        &[dispatch(
            "cccp",
            "ffffffffffffffffffffffffffffffffffffffff",
            "pending"
        )],
        "cccp",
        sha
    ));
    assert!(!dispatch_authorizes(
        &[dispatch("outro", sha, "pending")],
        "cccp",
        sha
    ));
    let mut cd = dispatch("cccp", sha, "pending");
    cd.kind = "cd".to_string();
    assert!(!dispatch_authorizes(&[cd], "cccp", sha));
    // Lista vazia: sem despacho, sem publish.
    assert!(!dispatch_authorizes(&[], "cccp", sha));
}

#[test]
fn dispatches_json_parsing_ignores_extra_fields() {
    let body = serde_json::json!([
        { "id": "disp-1", "app": "cccp", "version": "abc", "channel": "dev",
          "kind": "publish-dev", "status": "running", "command": "kn publish crate ...",
          "created_at": "2026-12-16T00:00:00Z" },
        { "id": "disp-2", "app": "gossnab", "version": "def", "channel": "stable",
          "kind": "cd", "status": "success" }
    ]);
    let views = parse_dispatches_json(&body);
    assert_eq!(views.len(), 2);
    assert_eq!(views[0].app, "cccp");
    assert_eq!(views[0].kind, "publish-dev");
    assert_eq!(views[0].status, "running");
    assert_eq!(views[1].kind, "cd");
}

// ---------- Checkout exato ----------

#[test]
fn checkout_lands_exactly_on_the_dispatched_sha() {
    let (dir, sha1, sha2) = fixture_repo();
    let work = tempdir().expect("workdir");
    let url = dir.path().to_string_lossy().to_string();

    let path1 = checkout_exact_sha(&url, &sha1, work.path()).expect("checkout sha1");
    assert_eq!(git(&path1, &["rev-parse", "HEAD"]), sha1);
    let lib1 = std::fs::read_to_string(path1.join("src").join("lib.rs")).unwrap();
    assert!(lib1.contains("V: u8 = 1"), "conteúdo do commit 1: {}", lib1);

    let path2 = checkout_exact_sha(&url, &sha2, work.path()).expect("checkout sha2");
    assert_eq!(git(&path2, &["rev-parse", "HEAD"]), sha2);
    let lib2 = std::fs::read_to_string(path2.join("src").join("lib.rs")).unwrap();
    assert!(lib2.contains("V: u8 = 2"));
}

#[test]
fn checkout_unknown_sha_fails() {
    let (dir, _sha1, _sha2) = fixture_repo();
    let work = tempdir().expect("workdir");
    let url = dir.path().to_string_lossy().to_string();
    let err = checkout_exact_sha(
        &url,
        "ffffffffffffffffffffffffffffffffffffffff",
        work.path(),
    )
    .expect_err("SHA inexistente não faz checkout");
    assert!(!err.is_empty());
}

// ---------- Publish sob despacho ----------

fn request(url: &str, sha: &str, work: &Path) -> CratePublishRequest {
    CratePublishRequest {
        repo_full_name: "lumen/crate-teste".to_string(),
        sha: sha.to_string(),
        clone_url: url.to_string(),
        work_root: work.to_path_buf(),
    }
}

#[test]
fn publish_runs_at_the_dispatched_commit() {
    let (dir, sha1, _sha2) = fixture_repo();
    let work = tempdir().expect("workdir");
    let url = dir.path().to_string_lossy().to_string();
    let req = request(&url, &sha1, work.path());
    let dispatches = vec![dispatch("crate-teste", &sha1, "running")];

    let observed: RefCell<Option<(String, String)>> = RefCell::new(None);
    let runner = |checkout: &Path| {
        let head = git(checkout, &["rev-parse", "HEAD"]);
        let manifest = std::fs::read_to_string(checkout.join("Cargo.toml")).unwrap();
        *observed.borrow_mut() = Some((head, manifest));
        Ok("cargo publish simulado".to_string())
    };

    let report = publish_dev_crate(&req, &dispatches, &runner).expect("publish sob despacho");
    assert_eq!(report.sha, sha1);
    assert_eq!(report.package, "crate-teste");
    assert_eq!(report.version, "0.3.0-dev.7");
    assert_eq!(report.registry, "gambi");
    let (head, _manifest) = observed.borrow().clone().expect("o executor rodou");
    assert_eq!(head, sha1, "o publish roda exatamente no commit despachado");
}

#[test]
fn publish_without_dispatch_is_refused_and_never_runs() {
    let (dir, sha1, _sha2) = fixture_repo();
    let work = tempdir().expect("workdir");
    let url = dir.path().to_string_lossy().to_string();
    let req = request(&url, &sha1, work.path());

    let ran = RefCell::new(false);
    let runner = |_checkout: &Path| {
        *ran.borrow_mut() = true;
        Ok("não deveria".to_string())
    };

    // Sem despacho algum.
    let err = publish_dev_crate(&req, &[], &runner).expect_err("sem despacho, sem publish");
    assert!(
        err.contains("ERR_CRATE_PUBLISH_NO_DISPATCH"),
        "erro nomeado esperado: {}",
        err
    );
    // Despacho de outro SHA também não autoriza.
    let other = vec![dispatch(
        "crate-teste",
        "ffffffffffffffffffffffffffffffffffffffff",
        "running",
    )];
    let err = publish_dev_crate(&req, &other, &runner).expect_err("despacho de outro SHA não vale");
    assert!(err.contains("ERR_CRATE_PUBLISH_NO_DISPATCH"));
    assert!(!*ran.borrow(), "o executor nunca é invocado sem despacho");
}

// ---------- Fase 7: mutantes e fronteiras ----------

#[test]
fn publish_of_a_non_crate_repo_is_refused() {
    // Repo despachado que não é crate: sem Cargo.toml no commit.
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.email", "teste@2lp.in"]);
    git(root, &["config", "user.name", "Teste"]);
    std::fs::write(root.join("README.md"), "# site\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-m", "c1"]);
    let sha = git(root, &["rev-parse", "HEAD"]);

    let work = tempdir().expect("workdir");
    let req = CratePublishRequest {
        repo_full_name: "lumen/crate-teste".to_string(),
        sha: sha.clone(),
        clone_url: root.to_string_lossy().to_string(),
        work_root: work.path().to_path_buf(),
    };
    let dispatches = vec![dispatch("crate-teste", &sha, "running")];
    let ran = RefCell::new(false);
    let runner = |_checkout: &Path| {
        *ran.borrow_mut() = true;
        Ok("não deveria".to_string())
    };
    let err = publish_dev_crate(&req, &dispatches, &runner)
        .expect_err("repo sem Cargo.toml não é crate publicável");
    assert!(
        err.contains("ERR_CRATE_PUBLISH_NOT_A_CRATE"),
        "erro nomeado esperado: {}",
        err
    );
    assert!(!*ran.borrow());
}

#[test]
fn checkout_is_repeatable_for_the_same_sha() {
    let (dir, sha1, _sha2) = fixture_repo();
    let work = tempdir().expect("workdir");
    let url = dir.path().to_string_lossy().to_string();
    let first = checkout_exact_sha(&url, &sha1, work.path()).expect("primeiro checkout");
    let second = checkout_exact_sha(&url, &sha1, work.path()).expect("segundo checkout (retry)");
    assert_eq!(first, second);
    assert_eq!(git(&second, &["rev-parse", "HEAD"]), sha1);
}

#[test]
fn clone_url_and_manifest_edges() {
    use kombinat::cd::crate_publish::{build_clone_url, manifest_package};
    assert_eq!(
        build_clone_url("https://gambi.2lp.in", "lumen", "cccp", ""),
        "https://gambi.2lp.in/lumen/cccp.git"
    );
    assert_eq!(
        build_clone_url("https://gambi.2lp.in/", "lumen", "cccp", "segredo"),
        "https://lumen:segredo@gambi.2lp.in/lumen/cccp.git"
    );
    // Manifesto virtual de workspace não é crate publicável.
    assert!(manifest_package("[workspace]\nmembers = []\n").is_err());
    // Versão herdada do workspace não é string no manifesto da crate.
    assert!(manifest_package("[package]\nname = \"x\"\nversion.workspace = true\n").is_err());
}

#[test]
fn cli_parses_publish_crate_with_contract_args() {
    use clap::Parser;
    use kombinat::cli::{Cli, Commands, PublishArgs, PublishCommands};
    let cli = Cli::try_parse_from([
        "kn",
        "publish",
        "crate",
        "--repo",
        "lumen/cccp",
        "--sha",
        "0123456789abcdef0123456789abcdef01234567",
    ])
    .expect("parse do publish crate");
    match cli.command {
        Some(Commands::Publish(PublishArgs {
            command: PublishCommands::Crate(args),
        })) => {
            assert_eq!(args.repo, "lumen/cccp");
            assert_eq!(args.sha, "0123456789abcdef0123456789abcdef01234567");
            assert_eq!(args.forge, "https://gambi.2lp.in");
        }
        other => panic!("esperava PublishCommands::Crate, veio {:?}", other),
    }
}

#[test]
fn publish_with_dispatch_but_unknown_sha_fails_before_running() {
    let (dir, _sha1, _sha2) = fixture_repo();
    let work = tempdir().expect("workdir");
    let url = dir.path().to_string_lossy().to_string();
    let ghost = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
    let req = request(&url, ghost, work.path());
    let dispatches = vec![dispatch("crate-teste", ghost, "pending")];

    let ran = RefCell::new(false);
    let runner = |_checkout: &Path| {
        *ran.borrow_mut() = true;
        Ok("não deveria".to_string())
    };
    let err = publish_dev_crate(&req, &dispatches, &runner)
        .expect_err("SHA fora do repo falha sem publicar");
    assert!(!err.is_empty());
    assert!(
        !*ran.borrow(),
        "o executor nunca é invocado com SHA inválido"
    );
}

// ---------- Conferência de despacho autenticada (Ticket #73) ----------
//
// Em produção, os 14 primeiros despachos publish-dev morreram porque a
// conferência era um GET sem autenticação: atrás do Authelia, a
// resposta é a página HTML de login, não JSON. Estes testes sobem um
// Gossnab falso que imita esse comportamento: sem o Bearer do token de
// serviço, devolve HTML; com ele, devolve os despachos.

use kombinat::gossnab::GossnabClient;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

struct AuthFake {
    base_url: String,
    heads: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl AuthFake {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake");
        listener.set_nonblocking(true).expect("nonblocking");
        let port = listener.local_addr().unwrap().port();
        let heads = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let heads_c = Arc::clone(&heads);
        let stop_c = Arc::clone(&stop);
        let handle = std::thread::spawn(move || {
            while !stop_c.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        stream
                            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
                            .ok();
                        let mut buf = [0u8; 8192];
                        let n = stream.read(&mut buf).unwrap_or(0);
                        let head = String::from_utf8_lossy(&buf[..n]).to_string();
                        heads_c.lock().unwrap().push(head.clone());
                        let head_lower = head.to_ascii_lowercase();
                        let (status, ctype, body): (u16, &str, Vec<u8>) = if head_lower
                            .contains("authorization: bearer goss_svc_teste")
                        {
                            (
                                    200,
                                    "application/json",
                                    br#"[{"app":"cccp","version":"0123456789abcdef0123456789abcdef01234567","kind":"publish-dev","status":"pending"}]"#
                                        .to_vec(),
                                )
                        } else {
                            (
                                    200,
                                    "text/html",
                                    b"<html><head><title>Authelia</title></head><body>login</body></html>"
                                        .to_vec(),
                                )
                        };
                        let resp = format!(
                            "HTTP/1.1 {} OK\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                            status,
                            ctype,
                            body.len()
                        );
                        let _ = stream.write_all(resp.as_bytes());
                        let _ = stream.write_all(&body);
                        let _ = stream.flush();
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            base_url: format!("http://127.0.0.1:{}", port),
            heads,
            stop,
            handle: Some(handle),
        }
    }
}

impl Drop for AuthFake {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

#[test]
fn dispatch_conference_uses_service_token() {
    let server = AuthFake::start();
    let client =
        GossnabClient::new(server.base_url.clone()).with_token(Some("goss_svc_teste".to_string()));
    let dispatches = client
        .fetch_publish_dispatches("cccp")
        .expect("com token de serviço, a conferência devolve os despachos");
    assert_eq!(dispatches.len(), 1);
    assert_eq!(dispatches[0].app, "cccp");
    assert_eq!(dispatches[0].kind, "publish-dev");
    assert_eq!(
        dispatches[0].version,
        "0123456789abcdef0123456789abcdef01234567"
    );
    let heads = server.heads.lock().unwrap();
    assert!(
        heads.iter().any(|h| h
            .to_ascii_lowercase()
            .contains("authorization: bearer goss_svc_teste")),
        "o pedido tem que carregar o Bearer do token de serviço: {:?}",
        *heads
    );
}

#[test]
fn dispatch_conference_without_token_reproves_on_html() {
    let server = AuthFake::start();
    let client = GossnabClient::new(server.base_url.clone());
    let err = client
        .fetch_publish_dispatches("cccp")
        .expect_err("sem token, a resposta é o HTML do Authelia e a conferência reprova");
    assert!(
        err.contains("Resposta inválida do Gossnab"),
        "o erro nomeia a resposta inválida, como em produção: {}",
        err
    );
}

// ---------- Mapeamento host→dono e sanitização de credenciais (Ticket #93) ----------

#[test]
fn clone_url_maps_host_to_canonical_owner() {
    use kombinat::cd::crate_publish::build_clone_url;

    // Na Gambi, o dono é sempre `lumen`, mesmo quando o despacho traz `lumenpink` (dono no GitHub).
    let gambi_no_tok = build_clone_url("https://gambi.2lp.in", "lumenpink", "lauda", "");
    assert_eq!(gambi_no_tok, "https://gambi.2lp.in/lumen/lauda.git");
    assert!(
        !gambi_no_tok.contains("lumenpink"),
        "URL da Gambi nunca carrega dono do GitHub: {}",
        gambi_no_tok
    );

    let gambi_with_tok = build_clone_url("https://gambi.2lp.in/", "lumenpink", "lauda", "segredo");
    assert_eq!(
        gambi_with_tok,
        "https://lumen:segredo@gambi.2lp.in/lumen/lauda.git"
    );
    assert!(
        !gambi_with_tok.contains("lumenpink"),
        "URL autenticada da Gambi nunca carrega dono do GitHub: {}",
        gambi_with_tok
    );

    // No GitHub (vice-versa), o dono é sempre `lumenpink`, nunca `lumen`.
    let gh_no_tok = build_clone_url("https://github.com", "lumen", "lauda", "");
    assert_eq!(gh_no_tok, "https://github.com/lumenpink/lauda.git");
    assert!(
        !gh_no_tok.contains("/lumen/"),
        "URL do GitHub nunca carrega dono da Gambi: {}",
        gh_no_tok
    );

    let gh_with_tok = build_clone_url("https://github.com/", "lumen", "lauda", "segredo");
    assert_eq!(
        gh_with_tok,
        "https://lumenpink:segredo@github.com/lumenpink/lauda.git"
    );
    assert!(
        !gh_with_tok.contains("lumen:") && !gh_with_tok.contains("/lumen/"),
        "URL autenticada do GitHub nunca carrega dono da Gambi: {}",
        gh_with_tok
    );

    // Host desconhecido/local preserva o dono recebido.
    assert_eq!(
        build_clone_url("https://forge.teste:8443", "outro", "lauda", "seg"),
        "https://outro:seg@forge.teste:8443/outro/lauda.git"
    );
}

#[test]
fn clone_failure_sanitizes_embedded_credentials() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind 404 fake");
    let port = listener.local_addr().unwrap().port();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_c = Arc::clone(&stop);
    let handle = std::thread::spawn(move || {
        listener.set_nonblocking(true).ok();
        while !stop_c.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let mut buf = [0u8; 4096];
                    let _ = stream.read(&mut buf);
                    let _ = stream.write_all(
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    );
                    let _ = stream.flush();
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    let work = tempdir().expect("workdir");
    let secret = "segredo_tok_publish_93";
    let clone_url = format!("http://lumen:{}@127.0.0.1:{}/lumen/lauda.git", secret, port);
    let err = checkout_exact_sha(
        &clone_url,
        "0123456789abcdef0123456789abcdef01234567",
        work.path(),
    )
    .expect_err("clone contra 404 deve falhar");
    stop.store(true, Ordering::SeqCst);
    let _ = handle.join();

    assert!(
        !err.contains(secret),
        "erro de clone vazou a credencial embutida: {}",
        err
    );
    assert!(
        err.contains("***@127.0.0.1"),
        "erro deve preservar a URL sanitizada com ***: {}",
        err
    );
}

#[test]
fn resolve_forge_owner_and_sanitize_url_edges() {
    use kombinat::cd::crate_publish::{resolve_forge_owner, sanitize_url_credentials};

    assert_eq!(
        resolve_forge_owner("https://GAMBI.2LP.IN:443/", "lumenpink"),
        "lumen"
    );
    assert_eq!(
        resolve_forge_owner("http://u:p@gambi.2lp.in/extra", "outro"),
        "lumen"
    );
    assert_eq!(
        resolve_forge_owner("https://GitHub.com/", "lumen"),
        "lumenpink"
    );
    assert_eq!(
        resolve_forge_owner("https://forge.teste:8443", "dono_custom"),
        "dono_custom"
    );

    assert_eq!(
        sanitize_url_credentials(
            "clone https://lumen:tok1@gambi.2lp.in/lumen/lauda.git e http://tok2@127.0.0.1:8080/r.git"
        ),
        "clone https://***@gambi.2lp.in/lumen/lauda.git e http://***@127.0.0.1:8080/r.git"
    );
    assert_eq!(
        sanitize_url_credentials(
            "contato lumen@2lp.in em https://gambi.2lp.in/lumen/lauda.git?q=a@b"
        ),
        "contato lumen@2lp.in em https://gambi.2lp.in/lumen/lauda.git?q=a@b"
    );
    assert_eq!(
        sanitize_url_credentials("fatal: 'https://user:seg@gambi.2lp.in' falhou"),
        "fatal: 'https://***@gambi.2lp.in' falhou"
    );
}
