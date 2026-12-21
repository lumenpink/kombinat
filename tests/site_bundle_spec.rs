//! Contrato do ticket #77: delivery de site com Worker a partir do
//! manifesto `ci_ready` — parse do manifesto, guarda de despacho
//! `cd`, conferência de digest, layout do bundle, `wrangler.jsonc`
//! e orquestração hermética de ponta a ponta em modo simulado.

use flate2::Compression;
use flate2::write::GzEncoder;
use kombinat::cd::crate_publish::{DispatchView, parse_dispatches_json};
use kombinat::cd::pages::{CloudflarePagesConfig, WorkerScript, build_worker_put_body};
use kombinat::cd::site_bundle::{
    cd_dispatch_authorizes, dispatch_site_bundle, parse_ci_ready_manifest, parse_wrangler_config,
    verify_bundle_digest,
};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::fs;
use tempfile::tempdir;

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

fn manifest_json(digest: &str) -> serde_json::Value {
    serde_json::json!({
        "repo": "lumenpink/banca",
        "sha": "0123456789abcdef0123456789abcdef01234567",
        "artifacts": [
            {"type": "site", "name": "site.tar.gz", "version": "0.1.0-dev.600",
             "location": "https://github.com/lumenpink/banca/releases/download/latest/site.tar.gz",
             "digest": digest}
        ]
    })
}

#[test]
fn test_parse_manifest_extracts_site_artifact() {
    let digest = format!("sha256:{}", "a".repeat(64));
    let m = parse_ci_ready_manifest(&manifest_json(&digest)).expect("manifesto válido");
    assert_eq!(m.repo, "lumenpink/banca");
    assert_eq!(m.sha, "0123456789abcdef0123456789abcdef01234567");
    assert_eq!(m.site.name, "site.tar.gz");
    assert_eq!(m.site.digest, digest);
    assert!(m.site.location.starts_with("https://"));
}

#[test]
fn test_parse_manifest_without_site_artifact_fails_named() {
    let body = serde_json::json!({
        "repo": "lumenpink/banca",
        "sha": "0123456789abcdef0123456789abcdef01234567",
        "artifacts": [
            {"type": "binary", "name": "x", "version": "1",
             "location": "https://example.com/x", "digest": format!("sha256:{}", "a".repeat(64))}
        ]
    });
    let err = parse_ci_ready_manifest(&body).expect_err("sem artefato site deve recusar");
    assert!(err.contains("ERR_SITE_MANIFEST"), "erro nomeado: {err}");
}

#[test]
fn test_parse_manifest_bad_digest_and_bad_sha_fail_named() {
    let err = parse_ci_ready_manifest(&manifest_json("sha256:xyz"))
        .expect_err("digest fora da forma deve recusar");
    assert!(err.contains("ERR_SITE_MANIFEST"), "erro nomeado: {err}");

    let mut body = manifest_json(&format!("sha256:{}", "a".repeat(64)));
    body["sha"] = serde_json::json!("abc");
    let err = parse_ci_ready_manifest(&body).expect_err("sha curto deve recusar");
    assert!(err.contains("ERR_SITE_MANIFEST"), "erro nomeado: {err}");
}

#[test]
fn test_cd_dispatch_guard_matches_kind_cd_and_sha() {
    let body = serde_json::json!([
        {"app": "banca", "version": "0123456789abcdef0123456789abcdef01234567",
         "kind": "cd", "status": "running"},
        {"app": "banca", "version": "ffffffffffffffffffffffffffffffffffffffff",
         "kind": "cd", "status": "pending"},
        {"app": "banca", "version": "0123456789abcdef0123456789abcdef01234567",
         "kind": "publish-dev", "status": "pending"},
        {"app": "outro", "version": "0123456789abcdef0123456789abcdef01234567",
         "kind": "cd", "status": "pending"}
    ]);
    let dispatches: Vec<DispatchView> = parse_dispatches_json(&body);
    assert!(cd_dispatch_authorizes(
        &dispatches,
        "banca",
        "0123456789abcdef0123456789abcdef01234567"
    ));
    // SHA sem despacho cd correspondente não autoriza.
    assert!(!cd_dispatch_authorizes(
        &dispatches,
        "banca",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    ));
    // Despacho encerrado não autoriza invocação nova.
    let done = vec![DispatchView {
        app: "banca".to_string(),
        version: "0123456789abcdef0123456789abcdef01234567".to_string(),
        kind: "cd".to_string(),
        status: "success".to_string(),
    }];
    assert!(!cd_dispatch_authorizes(
        &done,
        "banca",
        "0123456789abcdef0123456789abcdef01234567"
    ));
}

#[test]
fn test_verify_bundle_digest_ok_and_mismatch_named() {
    let bytes = b"bundle-bytes";
    let digest = format!("sha256:{}", sha256_hex(bytes));
    assert!(verify_bundle_digest(bytes, &digest).is_ok());
    let err = verify_bundle_digest(bytes, &format!("sha256:{}", "0".repeat(64)))
        .expect_err("digest divergente deve recusar");
    assert!(
        err.contains("ERR_SITE_BUNDLE_DIGEST_MISMATCH"),
        "erro nomeado: {err}"
    );
}

const WRANGLER: &str = r#"{
  // comentário JSONC
  "name": "banca",
  "main": "src/worker.js",
  "compatibility_date": "2024-09-23",
  "compatibility_flags": ["nodejs_compat"],
  "assets": { "directory": "./site", "binding": "ASSETS", "run_worker_first": true },
  "vars": { "AMBIENTE": "producao" },
  "kv_namespaces": [ { "binding": "CACHE", "id": "abc123" } ]
}"#;

#[test]
fn test_parse_wrangler_config_derives_metadata() {
    let cfg = parse_wrangler_config(WRANGLER).expect("wrangler.jsonc válido");
    assert_eq!(cfg.name, "banca");
    assert_eq!(cfg.main, "src/worker.js");
    assert_eq!(cfg.compatibility_date.as_deref(), Some("2024-09-23"));
    assert_eq!(cfg.compatibility_flags, vec!["nodejs_compat".to_string()]);
    assert_eq!(cfg.run_worker_first, Some(true));
    // vars viram binding plain_text; kv_namespaces passam; o binding
    // de assets (ASSETS) NÃO entra — é implícito no metadata.assets.
    let text = serde_json::to_string(&cfg.bindings).unwrap();
    assert!(text.contains("AMBIENTE"), "bindings: {text}");
    assert!(text.contains("kv_namespace"), "bindings: {text}");
    assert!(!text.contains("ASSETS"), "bindings: {text}");
}

#[test]
fn test_worker_put_body_carries_module_and_metadata() {
    let script = WorkerScript {
        module_name: "worker.js".to_string(),
        source: "export default { fetch() { return new Response('oi') } }".to_string(),
        compatibility_date: Some("2024-09-23".to_string()),
        compatibility_flags: vec![],
        run_worker_first: Some(true),
        bindings: vec![],
    };
    let body = build_worker_put_body(&script, "jwt-de-mentira", "----BoundaryTeste");
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("name=\"metadata\""), "corpo: {text}");
    assert!(text.contains("\"jwt\":\"jwt-de-mentira\""), "corpo: {text}");
    assert!(text.contains("run_worker_first"), "corpo: {text}");
    assert!(
        text.contains("name=\"worker.js\"; filename=\"worker.js\""),
        "corpo: {text}"
    );
    assert!(
        text.contains("application/javascript+module"),
        "corpo: {text}"
    );
    assert!(text.contains("new Response('oi')"), "corpo: {text}");
}

fn build_bundle(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let enc = GzEncoder::new(&mut out, Compression::default());
        let mut tar = tar::Builder::new(enc);
        for (path, content) in files {
            let mut header = tar::Header::new_gnu();
            header.set_path(path).unwrap();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            tar.append(&header, &content[..]).unwrap();
        }
        let enc = tar.into_inner().unwrap();
        enc.finish().unwrap();
    }
    out
}

#[test]
fn test_dispatch_site_bundle_end_to_end_simulated() {
    let bundle = build_bundle(&[
        ("site/index.html", b"<html>banca</html>"),
        ("src/worker.js", b"export default { fetch() {} }"),
        ("wrangler.jsonc", WRANGLER.as_bytes()),
    ]);
    let digest = format!("sha256:{}", sha256_hex(&bundle));
    let manifest = parse_ci_ready_manifest(&manifest_json(&digest)).unwrap();

    let tmp = tempdir().unwrap();
    let seen = RefCell::new(false);
    let report = dispatch_site_bundle(&bundle, &manifest, tmp.path(), &|layout| {
        *seen.borrow_mut() = true;
        let worker = layout
            .worker
            .as_ref()
            .expect("bundle com worker.js deve expor o Worker");
        assert!(layout.assets_dir.join("index.html").exists());
        let cfg = CloudflarePagesConfig {
            account_id: String::new(),
            api_token: String::new(),
            simulated: true,
        };
        kombinat::cd::pages::publish_worker_site(
            "banca",
            &layout.assets_dir,
            &worker.to_script(),
            &cfg,
        )
        .map_err(|e| e.to_string())
    })
    .expect("dispatch simulado deve concluir");
    assert!(*seen.borrow());
    assert_eq!(report.project_name, "banca");
    assert!(report.files_count >= 1);
}

#[test]
fn test_dispatch_site_bundle_digest_mismatch_publishes_nothing() {
    let bundle = build_bundle(&[("site/index.html", b"<html>x</html>")]);
    let manifest =
        parse_ci_ready_manifest(&manifest_json(&format!("sha256:{}", "0".repeat(64)))).unwrap();
    let tmp = tempdir().unwrap();
    let called = RefCell::new(false);
    let err = dispatch_site_bundle(&bundle, &manifest, tmp.path(), &|_layout| {
        *called.borrow_mut() = true;
        unreachable!("digest divergente não pode chegar ao publicador")
    })
    .expect_err("digest divergente deve recusar");
    assert!(err.contains("ERR_SITE_BUNDLE_DIGEST_MISMATCH"), "{err}");
    assert!(!*called.borrow());
}

#[test]
fn test_dispatch_site_bundle_static_site_without_worker() {
    let bundle = build_bundle(&[("site/index.html", b"<html>estatico</html>")]);
    let digest = format!("sha256:{}", sha256_hex(&bundle));
    let manifest = parse_ci_ready_manifest(&manifest_json(&digest)).unwrap();
    let tmp = tempdir().unwrap();
    let report = dispatch_site_bundle(&bundle, &manifest, tmp.path(), &|layout| {
        assert!(layout.worker.is_none(), "site sem módulo é estático puro");
        let cfg = CloudflarePagesConfig {
            account_id: String::new(),
            api_token: String::new(),
            simulated: true,
        };
        kombinat::cd::pages::publish_pages_site("banca", &layout.assets_dir, "main", &cfg)
            .map_err(|e| e.to_string())
    })
    .expect("site estático deve publicar pelo caminho de assets");
    assert_eq!(report.files_count, 1);
    let _ = fs::metadata(tmp.path());
}

#[test]
fn test_worker_put_body_without_run_worker_first_has_no_assets_config() {
    // Mutação dirigida (ph7): mapear run_worker_first: false como
    // ausente — ou injetar config sem declaração — tem de falhar.
    let script = WorkerScript {
        module_name: "worker.js".to_string(),
        source: "export default {}".to_string(),
        compatibility_date: None,
        compatibility_flags: vec![],
        run_worker_first: None,
        bindings: vec![],
    };
    let body = build_worker_put_body(&script, "jwt", "----B");
    let text = String::from_utf8_lossy(&body);
    assert!(!text.contains("\"config\""), "corpo: {text}");
    assert!(
        text.contains("\"compatibility_date\":\"2024-09-23\""),
        "corpo: {text}"
    );

    let cfg = parse_wrangler_config(
        r#"{ "name": "x", "main": "worker.js", "assets": { "directory": "./site" } }"#,
    )
    .expect("wrangler sem run_worker_first é válido");
    assert_eq!(cfg.run_worker_first, None);
}
