//! Ticket #53 — `notify_deployment` no contrato canônico do Gossnab e chamado
//! ao fim da entrega. O cliente não pode ter struct divergente, a rota é
//! `/api/v1/events/deployment`, e falha ao notificar nunca é silêncio.

use kombinat::cd::dispatch::notify_delivery_completed;
use kombinat::contracts::gossnab::{DeploymentEvent, StagingArtifact};
use kombinat::gossnab::GossnabClient;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

// ---------- servidor HTTP fake do Gossnab ----------

#[derive(Debug, Clone)]
struct RecordedRequest {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl RecordedRequest {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

type Handler = Arc<dyn Fn(&str, &str, &[(String, String)], &[u8]) -> (u16, Vec<u8>) + Send + Sync>;

struct FakeServer {
    base_url: String,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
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
                                                    content_length = v.trim().parse().unwrap_or(0);
                                                }
                                            }
                                            if buf.len() - (pos + 4) >= content_length {
                                                break;
                                            }
                                        }
                                    } else {
                                        let body_have = buf
                                            .windows(4)
                                            .position(|w| w == b"\r\n\r\n")
                                            .map_or(buf.len(), |p| buf.len() - (p + 4));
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
                        let head = parts.next().unwrap_or("").to_string();
                        let body = parts.next().unwrap_or("").as_bytes().to_vec();
                        let first = head.lines().next().unwrap_or("").to_string();
                        let mut it = first.split_whitespace();
                        let method = it.next().unwrap_or("").to_string();
                        let path = it.next().unwrap_or("").to_string();
                        let headers: Vec<(String, String)> = head
                            .lines()
                            .skip(1)
                            .filter_map(|line| {
                                line.split_once(':')
                                    .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
                            })
                            .collect();
                        reqs.lock().unwrap().push(RecordedRequest {
                            method: method.clone(),
                            path: path.clone(),
                            headers: headers.clone(),
                            body: body.clone(),
                        });
                        let (status, resp_body) = handler(&method, &path, &headers, &body);
                        let reason = if status == 200 { "OK" } else { "Error" };
                        let resp = format!(
                            "HTTP/1.1 {} {}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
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

    fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().unwrap().clone()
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

// ---------- fixtures ----------

fn sample_event() -> DeploymentEvent {
    DeploymentEvent {
        artifact_id: Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap(),
        app: "lauda".to_string(),
        version: "1.4.0".to_string(),
        channel: "stable".to_string(),
        status: "success".to_string(),
        staging_purged: true,
        nodes_updated: vec!["obizero".to_string()],
    }
}

fn sample_artifact() -> StagingArtifact {
    StagingArtifact {
        id: Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap(),
        app: "lauda".to_string(),
        version: "1.4.0".to_string(),
        channel: "stable".to_string(),
        commit_sha: "a1b2c3d4e5f67890abcdef1234567890abcdef12".to_string(),
        file_name: "lauda-x86_64-linux.tar.gz".to_string(),
        sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
        staging_download_url:
            "https://gambi.2lp.in/api/packages/lumen/generic/lauda/1.4.0/lauda.tar.gz".to_string(),
    }
}

// ---------- notify_deployment: rota, corpo e token ----------

#[test]
fn notify_posts_canonical_body_to_api_v1_route_with_bearer() {
    let server = FakeServer::start(Arc::new(|_, _, _, _| (200, b"OK".to_vec())));
    let client =
        GossnabClient::new(server.base_url.clone()).with_token(Some("goss_svc_teste".to_string()));
    let event = sample_event();

    client
        .notify_deployment(&event)
        .expect("notify deve aceitar 200");

    let reqs = server.requests();
    assert_eq!(reqs.len(), 1, "exatamente um POST esperado");
    let req = &reqs[0];
    assert_eq!(req.method, "POST");
    assert_eq!(req.path, "/api/v1/events/deployment");
    let expected_auth = format!("Bearer {}", "goss_svc_teste");
    assert_eq!(
        req.header("authorization"),
        Some(expected_auth.as_str()),
        "token de escrita do Kombinat vai no header Authorization, esquema Bearer"
    );

    let sent: serde_json::Value = serde_json::from_slice(&req.body).expect("corpo deve ser JSON");
    let keys: Vec<&str> = sent
        .as_object()
        .expect("corpo deve ser objeto")
        .keys()
        .map(|k| k.as_str())
        .collect();
    assert_eq!(
        keys.len(),
        7,
        "o contrato tem exatamente 7 campos: {keys:?}"
    );
    assert!(
        !sent.as_object().unwrap().contains_key("target_hosts"),
        "campo fora do contrato não pode existir no corpo"
    );
    let roundtrip: DeploymentEvent =
        serde_json::from_slice(&req.body).expect("corpo desserializa na struct canônica estrita");
    assert_eq!(roundtrip, event, "o JSON emitido é o evento canônico");
}

#[test]
fn notify_without_token_sends_no_authorization_header() {
    let server = FakeServer::start(Arc::new(|_, _, _, _| (200, b"OK".to_vec())));
    let client = GossnabClient::new(server.base_url.clone());

    client
        .notify_deployment(&sample_event())
        .expect("notify deve aceitar 200");

    let reqs = server.requests();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].header("authorization"), None);
}

#[test]
fn notify_4xx_and_5xx_become_errors_naming_the_status() {
    for status in [400u16, 422, 500, 503] {
        let server = FakeServer::start(Arc::new(move |_, _, _, _| (status, b"erro".to_vec())));
        let client = GossnabClient::new(server.base_url.clone());
        let err = client
            .notify_deployment(&sample_event())
            .expect_err("status de erro não pode virar sucesso");
        assert!(
            err.contains(&status.to_string()),
            "o erro deve nomear o status {status}: {err}"
        );
    }
}

// ---------- notify_delivery_completed: a chamada real da entrega ----------

fn server_with_pending(pending: Vec<StagingArtifact>, post_status: u16) -> FakeServer {
    let pending_body = serde_json::to_vec(&pending).unwrap();
    FakeServer::start(Arc::new(move |method, path, _, _| {
        if method == "GET" && path == "/api/v1/artifacts/pending-cd" {
            (200, pending_body.clone())
        } else if method == "POST" && path == "/api/v1/events/deployment" {
            (post_status, b"OK".to_vec())
        } else {
            (404, b"not found".to_vec())
        }
    }))
}

#[test]
fn delivery_completion_notifies_once_with_real_values() {
    let mut other = sample_artifact();
    other.id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440001").unwrap();
    other.app = "outro-app".to_string();
    let server = server_with_pending(vec![sample_artifact(), other], 200);
    let client =
        GossnabClient::new(server.base_url.clone()).with_token(Some("goss_svc_teste".to_string()));

    let events = notify_delivery_completed(
        &client,
        "lauda",
        "1.4.0",
        "stable",
        true,
        vec!["obizero".to_string()],
    )
    .expect("entrega concluída deve notificar");

    assert_eq!(events.len(), 1, "um evento por artefato casado");
    assert_eq!(events[0], sample_event());
    let all_requests = server.requests();
    let posts: Vec<&RecordedRequest> = all_requests.iter().filter(|r| r.method == "POST").collect();
    assert_eq!(posts.len(), 1, "a entrega chama o POST exatamente uma vez");
    assert_eq!(posts[0].path, "/api/v1/events/deployment");
}

#[test]
fn delivery_completion_without_matching_artifact_is_a_visible_error() {
    let server = server_with_pending(vec![], 200);
    let client = GossnabClient::new(server.base_url.clone());

    let err = notify_delivery_completed(&client, "lauda", "1.4.0", "stable", false, vec![])
        .expect_err("sem artefato pendente casando, nada de sucesso fingido");
    assert!(
        err.contains("lauda") && err.contains("1.4.0"),
        "o erro deve identificar app e versão: {err}"
    );
    assert!(
        server.requests().iter().all(|r| r.method != "POST"),
        "nenhum POST pode sair sem artefato casado"
    );
}

#[test]
fn delivery_completion_propagates_notify_failure() {
    let server = server_with_pending(vec![sample_artifact()], 500);
    let client = GossnabClient::new(server.base_url.clone());

    let err = notify_delivery_completed(&client, "lauda", "1.4.0", "stable", true, vec![])
        .expect_err("falha do POST tem de se propagar como erro visível");
    assert!(err.contains("500"), "o erro deve nomear o status: {err}");
}

// ---------- fase 7: mutantes e fronteiras do diff ----------

#[test]
fn matching_requires_app_version_and_channel_together() {
    let mut wrong_version = sample_artifact();
    wrong_version.id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440002").unwrap();
    wrong_version.version = "9.9.9".to_string();
    let mut wrong_channel = sample_artifact();
    wrong_channel.id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440003").unwrap();
    wrong_channel.channel = "nightly".to_string();
    let server = server_with_pending(vec![wrong_version, wrong_channel], 200);
    let client = GossnabClient::new(server.base_url.clone());

    let err = notify_delivery_completed(&client, "lauda", "1.4.0", "stable", false, vec![])
        .expect_err("casamento parcial (só app, ou app+versão) não pode notificar");
    assert!(err.contains("lauda"));
    assert!(
        server.requests().iter().all(|r| r.method != "POST"),
        "nenhum POST pode sair sem o casamento completo"
    );
}

#[test]
fn two_matching_artifacts_produce_two_events() {
    let mut second = sample_artifact();
    second.id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440004").unwrap();
    second.file_name = "lauda-aarch64-linux.tar.gz".to_string();
    let server = server_with_pending(vec![sample_artifact(), second], 200);
    let client = GossnabClient::new(server.base_url.clone());

    let events = notify_delivery_completed(&client, "lauda", "1.4.0", "stable", false, vec![])
        .expect("dois artefatos casados devem notificar");
    assert_eq!(events.len(), 2, "um evento por artefato casado");
    assert!(
        events
            .iter()
            .all(|e| !e.staging_purged && e.nodes_updated.is_empty()),
        "staging_purged e nodes_updated passam como vieram, sem invenção"
    );
    let posts = server
        .requests()
        .into_iter()
        .filter(|r| r.method == "POST")
        .count();
    assert_eq!(posts, 2);
}

#[test]
fn failure_on_second_notify_still_surfaces_as_error() {
    use std::sync::atomic::AtomicUsize;
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_handler = Arc::clone(&counter);
    let pending_body = serde_json::to_vec(&{
        let mut second = sample_artifact();
        second.id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440005").unwrap();
        vec![sample_artifact(), second]
    })
    .unwrap();
    let server = FakeServer::start(Arc::new(move |method, path, _, _| {
        if method == "GET" {
            (200, pending_body.clone())
        } else if path == "/api/v1/events/deployment" {
            let n = counter_handler.fetch_add(1, Ordering::SeqCst);
            if n == 0 {
                (200, b"OK".to_vec())
            } else {
                (500, b"erro".to_vec())
            }
        } else {
            (404, b"not found".to_vec())
        }
    }));
    let client = GossnabClient::new(server.base_url.clone());

    let err = notify_delivery_completed(&client, "lauda", "1.4.0", "stable", true, vec![])
        .expect_err("falha no segundo POST não pode ser engolida");
    assert!(err.contains("500"), "o erro deve nomear o status: {err}");
}

#[test]
fn empty_token_is_treated_as_absent() {
    let server = FakeServer::start(Arc::new(|_, _, _, _| (200, b"OK".to_vec())));
    let client = GossnabClient::new(server.base_url.clone()).with_token(Some("   ".to_string()));

    client
        .notify_deployment(&sample_event())
        .expect("notify deve aceitar 200");
    let reqs = server.requests();
    assert_eq!(reqs.len(), 1);
    assert_eq!(
        reqs[0].header("authorization"),
        None,
        "token vazio não pode virar header Authorization"
    );
}

#[test]
fn base_url_trailing_slash_still_hits_exact_route() {
    let server = FakeServer::start(Arc::new(|_, _, _, _| (200, b"OK".to_vec())));
    let client = GossnabClient::new(format!("{}/", server.base_url));

    client
        .notify_deployment(&sample_event())
        .expect("notify deve aceitar 200");
    let reqs = server.requests();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].path, "/api/v1/events/deployment");
}

// ---------- regressões de fonte ----------

#[test]
fn source_has_no_divergent_event_struct_and_cli_calls_notify() {
    let gossnab_src = include_str!("../src/gossnab.rs");
    assert!(
        !gossnab_src.contains("target_hosts"),
        "a struct divergente (target_hosts) não pode voltar a src/gossnab.rs"
    );
    assert!(
        gossnab_src.contains("/api/v1/events/deployment"),
        "a rota do notify tem de ter o prefixo /api/v1"
    );
    let cli_src = include_str!("../src/cli.rs");
    assert!(
        cli_src.contains("notify_delivery_completed"),
        "o fluxo do kn delivery tem de chamar a notificação ao fim da entrega"
    );
}
