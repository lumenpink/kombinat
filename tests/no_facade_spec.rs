//! Ticket #54 — regressão anti-fachada: `kn status`/`kn sync` reais contra o
//! Gossnab e `kn publish banca` executando o fluxo real da Banca.
//! Nenhuma linha de OK pode existir sem a operação correspondente.

use kombinat::cd::banca::{
    BancaConfig, BancaStep, BancaStore, publish_binary_to_banca,
};
use kombinat::gossnab::{GossnabClient, resolve_gossnab_url_with};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

// ---------- servidor HTTP fake (Gossnab e S3) ----------

type Handler = Arc<dyn Fn(&str, &str, &[u8]) -> (u16, Vec<u8>) + Send + Sync>;

struct FakeServer {
    base_url: String,
    requests: Arc<Mutex<Vec<(String, String)>>>,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl FakeServer {
    fn start(handler: Handler) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake server");
        listener.set_nonblocking(true).expect("nonblocking");
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let reqs = Arc::clone(&requests);
        let stop_flag = Arc::clone(&stop);
        let handle = std::thread::spawn(move || {
            while !stop_flag.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        stream
                            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
                            .ok();
                        let mut buf = Vec::new();
                        let mut chunk = [0u8; 8192];
                        let mut content_length = 0usize;
                        let mut header_done = false;
                        loop {
                            match stream.read(&mut chunk) {
                                Ok(0) => break,
                                Ok(n) => {
                                    buf.extend_from_slice(&chunk[..n]);
                                    if !header_done {
                                        if let Some(pos) =
                                            buf.windows(4).position(|w| w == b"\r\n\r\n")
                                        {
                                            header_done = true;
                                            let head =
                                                String::from_utf8_lossy(&buf[..pos]).to_string();
                                            for line in head.lines() {
                                                let lower = line.to_ascii_lowercase();
                                                if let Some(v) =
                                                    lower.strip_prefix("content-length:")
                                                {
                                                    content_length =
                                                        v.trim().parse().unwrap_or(0);
                                                }
                                            }
                                            let body_have = buf.len() - (pos + 4);
                                            if body_have >= content_length {
                                                break;
                                            }
                                        }
                                    } else {
                                        let body_have =
                                            buf.windows(4).position(|w| w == b"\r\n\r\n").map_or(
                                                buf.len(),
                                                |p| buf.len() - (p + 4),
                                            );
                                        if body_have >= content_length {
                                            break;
                                        }
                                    }
                                }
                                Err(_) => break,
                            }
                        }
                        let text = String::from_utf8_lossy(&buf).to_string();
                        let mut parts = text.splitn(2, "\r\n\r\n");
                        let head = parts.next().unwrap_or("");
                        let body = parts.next().unwrap_or("").as_bytes().to_vec();
                        let first = head.lines().next().unwrap_or("");
                        let mut it = first.split_whitespace();
                        let method = it.next().unwrap_or("").to_string();
                        let path = it.next().unwrap_or("").to_string();
                        reqs.lock().unwrap().push((method.clone(), path.clone()));
                        let (status, resp_body) = handler(&method, &path, &body);
                        let reason = if status == 200 { "OK" } else { "Error" };
                        let resp = format!(
                            "HTTP/1.1 {} {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                            status,
                            reason,
                            resp_body.len()
                        );
                        let _ = stream.write_all(resp.as_bytes());
                        let _ = stream.write_all(&resp_body);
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
            requests,
            stop,
            handle: Some(handle),
        }
    }
}

impl Drop for FakeServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn artifact_json(app: &str, version: &str) -> String {
    format!(
        r#"{{"id":"550e8400-e29b-41d4-a716-446655440000","app":"{}","version":"{}","channel":"nightly","commit_sha":"head","file_name":"{}-{}.tar.gz","sha256":"","staging_download_url":"https://gambi.2lp.in/x"}}"#,
        app, version, app, version
    )
}

fn gossnab_fake() -> FakeServer {
    let body = format!(
        "[{},{}]",
        artifact_json("lacraia", "0.2.0-dev.362"),
        artifact_json("lauda", "1.4.0")
    );
    FakeServer::start(Arc::new(move |method, path, _body| {
        if method == "GET" && path.contains("/api/v1/artifacts/pending-cd") {
            (200, body.clone().into_bytes())
        } else if method == "POST" && path.contains("/api/v1/convergence/reconcile") {
            (
                200,
                br#"{"packages_scanned":7,"dispatches_enqueued":2,"errors":[]}"#.to_vec(),
            )
        } else {
            (404, Vec::new())
        }
    }))
}

// ---------- resolução de URL do Gossnab ----------

#[test]
fn test_resolve_gossnab_url_priority() {
    assert_eq!(
        resolve_gossnab_url_with(Some("http://a:1"), Some("http://b:2"), None),
        "http://a:1"
    );
    assert_eq!(
        resolve_gossnab_url_with(None, Some("http://b:2"), None),
        "http://b:2"
    );
    assert_eq!(
        resolve_gossnab_url_with(None, None, Some("http://c:3")),
        "http://c:3"
    );
    assert_eq!(
        resolve_gossnab_url_with(None, Some(""), None),
        "https://gossnab.2lp.in"
    );
    assert_eq!(
        resolve_gossnab_url_with(Some("http://a:1///"), None, None),
        "http://a:1"
    );
}

// ---------- status/sync contra Gossnab fake ----------

#[test]
fn test_status_reflects_injected_pending_artifacts() {
    let server = gossnab_fake();
    let client = GossnabClient::new(server.base_url.clone());
    let artifacts = client
        .fetch_pending_artifacts()
        .expect("fetch contra fake deve funcionar");
    assert_eq!(artifacts.len(), 2);
    assert_eq!(artifacts[0].app, "lacraia");
    assert_eq!(artifacts[1].app, "lauda");

    let text = kombinat::cli::format_status_report(&artifacts, false);
    assert!(text.contains("2"), "contagem real no texto: {}", text);
    assert!(text.contains("lacraia"), "lista real no texto: {}", text);
    assert!(text.contains("0.2.0-dev.362"), "versão real: {}", text);

    let json = kombinat::cli::format_status_report(&artifacts, true);
    assert!(json.contains("\"pending_artifacts\":2"), "json: {}", json);
    assert!(!json.contains("idle"), "json não pode ser o hardcoded: {}", json);
}

#[test]
fn test_sync_triggers_real_reconcile_and_reports_numbers() {
    let server = gossnab_fake();
    let client = GossnabClient::new(server.base_url.clone());
    let report = client
        .trigger_reconcile()
        .expect("reconcile contra fake deve funcionar");
    assert_eq!(report.packages_scanned, 7);
    assert_eq!(report.dispatches_enqueued, 2);
    assert!(report.errors.is_empty());
    let reqs = server.requests.lock().unwrap();
    assert!(
        reqs.iter()
            .any(|(m, p)| m == "POST" && p.contains("/api/v1/convergence/reconcile")),
        "sync deve disparar POST de reconciliação: {:?}",
        *reqs
    );
}

#[test]
fn test_gossnab_down_is_explicit_error_not_fake_success() {
    let client = GossnabClient::new("http://127.0.0.1:1");
    let err = client
        .fetch_pending_artifacts()
        .expect_err("sem servidor deve ser erro, nunca lista vazia fingida");
    assert!(
        err.contains("127.0.0.1:1"),
        "erro deve nomear a URL tentada: {}",
        err
    );
    assert!(client.trigger_reconcile().is_err());
}

// ---------- publish banca contra storage fake ----------

#[derive(Default)]
struct FakeStore {
    objects: HashMap<String, Vec<u8>>,
    fail_put_keys: Vec<String>,
    deleted: Vec<String>,
}

impl BancaStore for FakeStore {
    fn put_object(
        &mut self,
        key: &str,
        data: &[u8],
        _content_type: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.fail_put_keys.iter().any(|k| k == key) {
            return Err(format!("fake: PUT {} falhou", key).into());
        }
        self.objects.insert(key.to_string(), data.to_vec());
        Ok(())
    }
    fn get_object(
        &mut self,
        key: &str,
    ) -> Result<Option<Vec<u8>>, Box<dyn std::error::Error>> {
        Ok(self.objects.get(key).cloned())
    }
    fn delete_object(&mut self, key: &str) -> Result<bool, Box<dyn std::error::Error>> {
        self.deleted.push(key.to_string());
        Ok(self.objects.remove(key).is_some())
    }
}

fn write_tmp_binary() -> tempfile::NamedTempFile {
    use std::io::Write as _;
    let mut f = tempfile::Builder::new()
        .prefix("kn-bin-")
        .suffix("-x86_64-linux")
        .tempfile()
        .expect("tempfile");
    f.write_all(b"binario-de-teste-54").expect("write");
    f
}

#[test]
fn test_publish_banca_executes_upload_and_manifest_with_steps_after_ops() {
    let file = write_tmp_binary();
    let cfg = BancaConfig::default();
    let mut store = FakeStore::default();
    let mut steps: Vec<BancaStep> = Vec::new();
    let report = publish_binary_to_banca(
        &mut store,
        file.path(),
        "kn",
        "0.2.0",
        "stable",
        "x86_64-unknown-linux-gnu",
        &cfg,
        None,
        &mut |s| steps.push(s),
    )
    .expect("publish contra fake deve funcionar");

    // Upload de verdade: objeto presente no storage com o conteúdo do arquivo.
    let obj = store
        .objects
        .get(&report.object_key)
        .expect("objeto deve existir no storage após publish");
    assert_eq!(obj, b"binario-de-teste-54");
    assert_eq!(
        report.sha256,
        kombinat::cd::r2::sha256_hex(b"binario-de-teste-54")
    );

    // Manifesto de verdade: banca.json gravado contendo a entrada com o SHA.
    let manifest_bytes = store
        .objects
        .get("banca-artifacts/banca.json")
        .expect("manifesto deve ser gravado");
    let manifest: kombinat::cd::banca::BancaManifest =
        serde_json::from_slice(manifest_bytes).expect("manifesto válido");
    assert_eq!(manifest.entries.len(), 1);
    assert_eq!(manifest.entries[0].app, "kn");
    assert_eq!(manifest.entries[0].sha256, report.sha256);

    // Eventos só depois das operações, na ordem do fluxo.
    assert_eq!(steps.len(), 2);
    assert!(matches!(steps[0], BancaStep::Uploaded { .. }));
    assert!(matches!(steps[1], BancaStep::ManifestSynced { .. }));
}

#[test]
fn test_publish_banca_upload_failure_emits_no_ok_steps() {
    let file = write_tmp_binary();
    let filename = file
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();
    let object_key = kombinat::cd::banca::build_banca_object_key("kn", "stable", &filename);
    let cfg = BancaConfig::default();
    let mut store = FakeStore {
        fail_put_keys: vec![object_key],
        ..Default::default()
    };
    let mut steps: Vec<BancaStep> = Vec::new();
    let result = publish_binary_to_banca(
        &mut store,
        file.path(),
        "kn",
        "0.2.0",
        "stable",
        "x86_64-unknown-linux-gnu",
        &cfg,
        None,
        &mut |s| steps.push(s),
    );
    assert!(result.is_err(), "upload falhando deve propagar erro");
    assert!(
        steps.is_empty(),
        "nenhum evento de sucesso pode existir quando o upload falha: {:?}",
        steps
    );
    assert!(
        !store.objects.contains_key("banca-artifacts/banca.json"),
        "manifesto não pode ser gravado quando o upload falha"
    );
}

#[test]
fn test_publish_banca_retention_deletes_excess_objects() {
    let file = write_tmp_binary();
    let mut cfg = BancaConfig::default();
    cfg.max_stable = 2;
    let mut store = FakeStore::default();
    // Manifesto prévio com 2 versões estáveis do mesmo app/canal.
    let mut manifest = kombinat::cd::banca::BancaManifest::default();
    for v in ["0.1.0", "0.1.1"] {
        manifest.upsert_entry(kombinat::cd::banca::BancaEntry {
            app: "kn".to_string(),
            version: v.to_string(),
            channel: "stable".to_string(),
            platform: "x86_64-unknown-linux-gnu".to_string(),
            url: format!(
                "https://banca.2lp.in/banca-artifacts/kn/stable/kn-{}",
                v
            ),
            sha256: "x".to_string(),
            size_bytes: 1,
            published_at: "2026-12-01T00:00:00Z".to_string(),
        });
    }
    store.objects.insert(
        "banca-artifacts/banca.json".to_string(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    let report = publish_binary_to_banca(
        &mut store,
        file.path(),
        "kn",
        "0.2.0",
        "stable",
        "x86_64-unknown-linux-gnu",
        &cfg,
        None,
        &mut |_| {},
    )
    .expect("publish com retenção");
    assert_eq!(report.purged_keys.len(), 1, "excesso deve ser purgado");
    assert_eq!(store.deleted.len(), 1, "delete real deve ser chamado");
    let final_manifest: kombinat::cd::banca::BancaManifest =
        serde_json::from_slice(&store.objects["banca-artifacts/banca.json"]).unwrap();
    assert_eq!(final_manifest.entries.len(), 2);
}

// ---------- binário: comportamento de ponta a ponta ----------

fn kn_cmd() -> std::process::Command {
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_kn"));
    cmd.env_remove("GAMBI_2LP_IN_TOKEN")
        .env_remove("GAMBI_TOKEN")
        .env_remove("FORGEJO_TOKEN")
        .env_remove("R2_ACCESS_KEY_ID")
        .env_remove("R2_SECRET_ACCESS_KEY")
        .env_remove("R2_ENDPOINT")
        .env_remove("R2_ACCOUNT_ID");
    cmd
}

#[test]
fn test_binary_status_without_gossnab_exits_nonzero() {
    let out = kn_cmd()
        .args(["status"])
        .env("GOSSNAB_URL", "http://127.0.0.1:1")
        .output()
        .expect("spawn kn");
    assert!(
        !out.status.success(),
        "status sem Gossnab deve sair não-zero"
    );
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(all.contains("Gossnab"), "erro deve nomear o Gossnab: {}", all);
    assert!(
        !all.contains("\"pending_artifacts\":0"),
        "não pode imprimir o hardcoded antigo: {}",
        all
    );
}

#[test]
fn test_binary_status_with_fake_gossnab_lists_real_artifacts() {
    let server = gossnab_fake();
    let out = kn_cmd()
        .args(["status"])
        .env("GOSSNAB_URL", server.base_url.clone())
        .output()
        .expect("spawn kn");
    assert!(
        out.status.success(),
        "status contra fake deve ser 0: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(stdout.contains("lacraia"), "stdout real: {}", stdout);
    assert!(stdout.contains("lauda"), "stdout real: {}", stdout);
}

#[test]
fn test_binary_sync_without_gossnab_exits_nonzero() {
    let out = kn_cmd()
        .args(["sync"])
        .env("GOSSNAB_URL", "http://127.0.0.1:1")
        .output()
        .expect("spawn kn");
    assert!(!out.status.success(), "sync sem Gossnab deve sair não-zero");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        !stdout.contains("Sincronia concluída"),
        "sem servidor, nada de sincronia fingida: {}",
        stdout
    );
}

#[test]
fn test_binary_publish_banca_r2_down_no_ok_lines_nonzero() {
    let file = write_tmp_binary();
    let out = kn_cmd()
        .args([
            "publish",
            "banca",
            file.path().to_str().unwrap(),
            "--app",
            "kn",
            "--version",
            "0.2.0",
        ])
        .env("R2_ENDPOINT", "http://127.0.0.1:1")
        .env("R2_ACCESS_KEY_ID", "teste")
        .env("R2_SECRET_ACCESS_KEY", "teste")
        .output()
        .expect("spawn kn");
    assert!(
        !out.status.success(),
        "publish com R2 fora deve sair não-zero"
    );
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        !stdout.contains("Upload do objeto e integridade SHA-256: OK"),
        "sem upload, sem linha de OK: {}",
        stdout
    );
    assert!(
        !stdout.contains("Publicação na Banca concluída"),
        "sem fluxo, sem conclusão fingida: {}",
        stdout
    );
}

#[test]
fn test_binary_publish_banca_fake_s3_full_flow() {
    let objects = Arc::new(Mutex::new(HashMap::<String, Vec<u8>>::new()));
    let objs = Arc::clone(&objects);
    let server = FakeServer::start(Arc::new(move |method, path, body| {
        // path = /{bucket}/{key...}
        let key = path
            .splitn(3, '/')
            .nth(2)
            .unwrap_or("")
            .to_string();
        let mut map = objs.lock().unwrap();
        match method {
            "PUT" => {
                map.insert(key, body.to_vec());
                (200, Vec::new())
            }
            "GET" => match map.get(&key) {
                Some(bytes) => (200, bytes.clone()),
                None => (404, Vec::new()),
            },
            "DELETE" => {
                map.remove(&key);
                (200, Vec::new())
            }
            _ => (405, Vec::new()),
        }
    }));

    let file = write_tmp_binary();
    let out = kn_cmd()
        .args([
            "publish",
            "banca",
            file.path().to_str().unwrap(),
            "--app",
            "kn",
            "--version",
            "0.2.0",
        ])
        .env("R2_ENDPOINT", server.base_url.clone())
        .env("R2_ACCESS_KEY_ID", "teste")
        .env("R2_SECRET_ACCESS_KEY", "teste")
        .output()
        .expect("spawn kn");
    assert!(
        out.status.success(),
        "publish contra S3 fake deve ser 0: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(stdout.contains("[2/4]"), "etapa upload: {}", stdout);
    assert!(stdout.contains("[3/4]"), "etapa manifesto: {}", stdout);
    assert!(
        !stdout.contains("Purga do pacote efêmero na Gambi: OK"),
        "sem token, purga não pode ser OK: {}",
        stdout
    );
    assert!(
        stdout.contains("pulada"),
        "purga sem token deve ser reportada como pulada: {}",
        stdout
    );

    let reqs = server.requests.lock().unwrap();
    assert!(
        reqs.iter()
            .any(|(m, p)| m == "PUT" && p.contains("banca-artifacts/kn/stable/")),
        "PUT do objeto deve ter chegado ao fake: {:?}",
        *reqs
    );
    assert!(
        reqs.iter()
            .any(|(m, p)| m == "PUT" && p.contains("banca-artifacts/banca.json")),
        "PUT do manifesto deve ter chegado ao fake: {:?}",
        *reqs
    );
    let map = objects.lock().unwrap();
    assert!(
        map.keys().any(|k| k == "banca-artifacts/banca.json"),
        "manifesto persistido no fake: {:?}",
        map.keys().collect::<Vec<_>>()
    );
}
