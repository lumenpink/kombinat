//! Contrato do ticket #77: delivery de site com Worker a partir do
//! manifesto `ci_ready` — parse do manifesto, guarda de despacho
//! `cd`, conferência de digest, layout do bundle, `wrangler.jsonc`
//! e orquestração hermética de ponta a ponta em modo simulado.

use flate2::Compression;
use flate2::write::GzEncoder;
use kombinat::cd::crate_publish::{DispatchView, parse_dispatches_json};
use kombinat::cd::pages::{
    CloudflarePagesConfig, WorkerScript, build_worker_put_body, collect_site_assets,
};
use kombinat::cd::site_bundle::{
    cd_dispatch_authorizes, dispatch_site_bundle, dispatch_site_bundle_file, download_bundle,
    parse_ci_ready_manifest, parse_wrangler_config, verify_bundle_digest,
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
    // vars viram binding plain_text; kv_namespaces passam. O binding
    // de assets viaja no campo próprio `assets_binding` (contrato
    // §20.1.6, ticket #86): NÃO é implícito no metadata.assets — é o
    // construtor do corpo do PUT que o junta aos bindings.
    assert_eq!(cfg.assets_binding.as_deref(), Some("ASSETS"));
    let text = serde_json::to_string(&cfg.bindings).unwrap();
    assert!(text.contains("AMBIENTE"), "bindings: {text}");
    assert!(text.contains("kv_namespace"), "bindings: {text}");
    assert!(!text.contains("ASSETS"), "bindings: {text}");
}

#[test]
fn test_parse_wrangler_config_without_assets_binding_declares_none() {
    let cfg = parse_wrangler_config(r#"{ "name": "x", "main": "worker.js" }"#)
        .expect("wrangler sem assets é válido");
    assert_eq!(cfg.assets_binding, None);
    let cfg = parse_wrangler_config(
        r#"{ "name": "x", "main": "worker.js", "assets": { "directory": "./site" } }"#,
    )
    .expect("wrangler com assets sem binding é válido");
    assert_eq!(cfg.assets_binding, None);
}

#[test]
fn test_worker_put_body_includes_declared_assets_binding() {
    // Mutação dirigida (ph7 do #86, 3/3 morta; `cccp mutate`
    // quebrado pelo cccp#238): (1) não empurrar o binding de assets
    // no corpo → este teste falha; (2) nome hardcoded "ASSETS" em
    // vez do declarado → este teste falha na variante FICHEIROS;
    // (3) parser ignorar assets.binding → o teste do parser falha.
    // O defeito do #86: sem a entrada {type: assets} nos bindings do
    // metadata, a Cloudflare publica o Worker com bindings: [] e
    // env.ASSETS fica undefined (500/1101 na Banca, laudo
    // tulipa-infra#277).
    let script = WorkerScript {
        module_name: "worker.js".to_string(),
        source: "export default { fetch(req, env) { return env.ASSETS.fetch(req) } }".to_string(),
        compatibility_date: Some("2024-09-23".to_string()),
        compatibility_flags: vec![],
        run_worker_first: Some(true),
        bindings: vec![serde_json::json!({
            "name": "AMBIENTE", "type": "plain_text", "text": "producao"
        })],
        assets_binding: Some("ASSETS".to_string()),
    };
    let body = build_worker_put_body(&script, "jwt-de-mentira", "----BoundaryTeste");
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("\"name\":\"ASSETS\""), "corpo: {text}");
    assert!(text.contains("\"type\":\"assets\""), "corpo: {text}");
    // Os bindings declarados continuam lá, ao lado do de assets.
    assert!(text.contains("\"name\":\"AMBIENTE\""), "corpo: {text}");

    // O nome vem da declaração, não de convenção: outro site, outro nome.
    let script = WorkerScript {
        assets_binding: Some("FICHEIROS".to_string()),
        ..script
    };
    let body = build_worker_put_body(&script, "jwt-de-mentira", "----BoundaryTeste");
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("\"name\":\"FICHEIROS\""), "corpo: {text}");
    assert!(text.contains("\"type\":\"assets\""), "corpo: {text}");
}

#[test]
fn test_worker_put_body_without_assets_binding_adds_none() {
    // Site sem assets.binding não ganha binding de assets — nem
    // vazio, nem por convenção.
    let script = WorkerScript {
        module_name: "worker.js".to_string(),
        source: "export default {}".to_string(),
        compatibility_date: None,
        compatibility_flags: vec![],
        run_worker_first: None,
        bindings: vec![serde_json::json!({
            "name": "AMBIENTE", "type": "plain_text", "text": "producao"
        })],
        assets_binding: None,
    };
    let body = build_worker_put_body(&script, "jwt", "----B");
    let text = String::from_utf8_lossy(&body);
    assert!(!text.contains("\"type\":\"assets\""), "corpo: {text}");
    assert!(text.contains("\"name\":\"AMBIENTE\""), "corpo: {text}");
}

#[test]
fn test_collect_site_assets_includes_headers_and_redirects() {
    // _headers/_redirects aplicam-se por constarem do manifesto de
    // assets carregado (§20.1.6): a coleta que alimenta o manifesto
    // tem de os incluir como qualquer outro ficheiro da árvore.
    let tmp = tempdir().unwrap();
    fs::write(tmp.path().join("_headers"), "/*\n  X-Teste: 1\n").unwrap();
    fs::write(tmp.path().join("_redirects"), "/velho /novo 301\n").unwrap();
    fs::write(tmp.path().join("index.html"), "<html></html>").unwrap();
    let assets = collect_site_assets(tmp.path()).expect("coleta válida");
    let paths: Vec<&str> = assets.iter().map(|a| a.relative_path.as_str()).collect();
    assert!(paths.contains(&"_headers"), "assets: {paths:?}");
    assert!(paths.contains(&"_redirects"), "assets: {paths:?}");
    assert!(paths.contains(&"index.html"), "assets: {paths:?}");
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
        assets_binding: None,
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

// ---------- Ticket #84: download do bundle em streaming ----------
// O caminho antigo (`read_to_vec()` do ureq) aborta corpos acima de
// 10 MiB — o bundle real da Banca tem ~47 MiB (tulipa-infra#274).
// Contrato do §22 de docs/cd-orchestrator.md: streaming pra ficheiro
// temporário, digest calculado sobre o stream, sem teto implícito.
//
// Mutação dirigida (ph7), 3/3 mortos:
// - download de volta ao `read_to_vec()`: o teste >10 MiB falha com
//   o erro literal de produção ("larger than request limit:
//   10485760");
// - `check_bundle_digest` sempre Ok: os três testes de mismatch
//   (bytes, ficheiro e verify) falham;
// - stream sem alimentar o hasher: os testes de download e de
//   ponta a ponta por ficheiro falham na conferência do digest.

use std::io::{Read, Write};
use std::net::TcpListener;

/// Serve UMA resposta HTTP fixa (status + corpo) em 127.0.0.1 e
/// devolve a URL. Hermético: nenhuma rede externa.
fn serve_once(status: u16, body: Vec<u8>) -> String {
    // O download de teste é local: fora do proxy da VM, se houver.
    // SAFETY: processo de teste, escrita única e idempotente antes
    // de qualquer download; nenhum outro fio lê estas variáveis com
    // expectativa de valor diferente.
    unsafe {
        std::env::set_var("NO_PROXY", "127.0.0.1,localhost");
        std::env::set_var("no_proxy", "127.0.0.1,localhost");
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok(mut s) = listener.accept().map(|(s, _)| s) {
            // Lê o pedido até ao fim dos cabeçalhos.
            let mut req = Vec::new();
            let mut buf = [0u8; 4096];
            while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                match s.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => req.extend_from_slice(&buf[..n]),
                }
            }
            let reason = if status == 200 { "OK" } else { "Erro" };
            let head = format!(
                "HTTP/1.1 {} {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                status,
                reason,
                body.len()
            );
            let _ = s.write_all(head.as_bytes());
            let _ = s.write_all(&body);
            let _ = s.flush();
        }
    });
    format!("http://{}/site.tar.gz", addr)
}

/// Bytes pseudo-aleatórios determinísticos (LCG): incompressíveis,
/// pra um tar.gz de teste passar dos 10 MiB no fio e em disco.
fn lcg_bytes(n: usize) -> Vec<u8> {
    let mut state: u64 = 0x853c_49e6_748f_ea9b;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        out.push((state >> 33) as u8);
    }
    out
}

const DEZ_MIB: usize = 10 * 1024 * 1024;

#[test]
fn test_download_bundle_streams_body_larger_than_10_mib() {
    let body = lcg_bytes(DEZ_MIB + 1024 * 1024);
    let expected = format!("sha256:{}", sha256_hex(&body));
    let url = serve_once(200, body.clone());

    let tmp = tempdir().unwrap();
    let dest = tmp.path().join("bundle.download");
    let digest = download_bundle(&url, &dest).expect("bundle >10 MiB deve baixar em streaming");
    assert_eq!(digest, expected, "digest calculado sobre o stream");
    assert_eq!(
        fs::metadata(&dest).unwrap().len() as usize,
        body.len(),
        "ficheiro temporário carrega o corpo inteiro"
    );
}

#[test]
fn test_download_bundle_http_error_is_named() {
    let url = serve_once(500, b"falha interna".to_vec());
    let tmp = tempdir().unwrap();
    let dest = tmp.path().join("bundle.download");
    let err = download_bundle(&url, &dest).expect_err("HTTP 500 deve recusar o download");
    assert!(
        err.contains("ERR_SITE_BUNDLE_UNREACHABLE"),
        "erro nomeado: {err}"
    );
}

#[test]
fn test_dispatch_site_bundle_file_end_to_end_over_10_mib() {
    // Bundle real (tar.gz) com um ficheiro incompressível dentro:
    // o .tar.gz em si passa dos 10 MiB, como o da Banca (~47 MiB).
    let big = lcg_bytes(DEZ_MIB + 512 * 1024);
    let bundle = build_bundle(&[
        ("site/index.html", b"<html>banca</html>"),
        ("site/big.bin", &big),
        ("src/worker.js", b"export default { fetch() {} }"),
        ("wrangler.jsonc", WRANGLER.as_bytes()),
    ]);
    assert!(
        bundle.len() > DEZ_MIB,
        "o bundle de teste tem de passar dos 10 MiB: {}",
        bundle.len()
    );
    let digest = format!("sha256:{}", sha256_hex(&bundle));
    let manifest = parse_ci_ready_manifest(&manifest_json(&digest)).unwrap();

    let url = serve_once(200, bundle);
    let tmp = tempdir().unwrap();
    let downloaded = tmp.path().join("bundle.download");
    let got = download_bundle(&url, &downloaded).expect("download em streaming");
    assert_eq!(got, digest);

    let staging = tmp.path().join("staging");
    let report = dispatch_site_bundle_file(&downloaded, &manifest, &staging, &|layout| {
        let big_path = layout.assets_dir.join("big.bin");
        assert_eq!(
            fs::metadata(&big_path).unwrap().len() as usize,
            big.len(),
            "o ficheiro grande sobrevive à extração"
        );
        let cfg = CloudflarePagesConfig {
            account_id: String::new(),
            api_token: String::new(),
            simulated: true,
        };
        let worker = layout.worker.as_ref().expect("bundle com Worker");
        kombinat::cd::pages::publish_worker_site(
            "banca",
            &layout.assets_dir,
            &worker.to_script(),
            &cfg,
        )
        .map_err(|e| e.to_string())
    })
    .expect("delivery a partir do ficheiro deve concluir");
    assert_eq!(report.project_name, "banca");
}

#[test]
fn test_dispatch_site_bundle_file_digest_mismatch_publishes_nothing() {
    let bundle = build_bundle(&[("site/index.html", b"<html>x</html>")]);
    let tmp = tempdir().unwrap();
    let path = tmp.path().join("bundle.tar.gz");
    fs::write(&path, &bundle).unwrap();
    let manifest =
        parse_ci_ready_manifest(&manifest_json(&format!("sha256:{}", "0".repeat(64)))).unwrap();
    let staging = tmp.path().join("staging");
    let called = RefCell::new(false);
    let err = dispatch_site_bundle_file(&path, &manifest, &staging, &|_layout| {
        *called.borrow_mut() = true;
        unreachable!("digest divergente não pode chegar ao publicador")
    })
    .expect_err("digest divergente deve recusar");
    assert!(err.contains("ERR_SITE_BUNDLE_DIGEST_MISMATCH"), "{err}");
    assert!(!*called.borrow());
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
        assets_binding: None,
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
