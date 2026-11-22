use clap::Parser;
use kombinat::cd::cascade::{
    extract_active_run_ids, extract_workspace_members, is_tagged_stable_version,
    trigger_gost_ci_rebuild, update_cargo_toml_dependency, update_gostver_for_release,
};
use kombinat::cli::{Cli, Commands};

#[test]
fn test_is_tagged_stable_version_rejects_dev_and_accepts_semver_tags() {
    assert!(is_tagged_stable_version("1.2.3"));
    assert!(is_tagged_stable_version("v0.1.4"));
    assert!(is_tagged_stable_version("3.0.0"));

    // Versões dev/nightly/prerelease devem ser rejeitadas
    assert!(!is_tagged_stable_version("0.1.0-dev.42+20261121.abc1234"));
    assert!(!is_tagged_stable_version("0.2.0-dev.1"));
    assert!(!is_tagged_stable_version("nightly"));
    assert!(!is_tagged_stable_version("latest"));
    assert!(!is_tagged_stable_version("1.0.0-rc.1"));
    assert!(!is_tagged_stable_version("1.0.0+build.9"));
}

#[test]
fn test_update_cargo_toml_dependency_preserves_pin_and_prevents_noop_loop() {
    let input = r#"[dependencies]
urupema = { version = "0.1.2", registry = "gambi" }
joaju-table = { version = "=0.2.0", registry = "gambi" }
serde = "1.0"
"#;

    let updated =
        update_cargo_toml_dependency(input, "urupema", "v0.1.3").expect("deve atualizar urupema");
    assert!(updated.contains(r#"urupema = { version = "0.1.3", registry = "gambi" }"#));
    assert!(updated.contains(r#"joaju-table = { version = "=0.2.0", registry = "gambi" }"#));

    // Preserva pinagem '=' inclusive em versões -dev (removendo build metadata +...)
    let pinned = update_cargo_toml_dependency(&updated, "joaju-table", "0.2.1-dev.57+20261121.abc")
        .expect("deve atualizar joaju-table preservando = em versao dev");
    assert!(pinned.contains(r#"joaju-table = { version = "=0.2.1-dev.57", registry = "gambi" }"#));

    // Anti-loop: se já está na mesma versão, retorna None
    assert!(update_cargo_toml_dependency(&pinned, "joaju-table", "0.2.1-dev.57").is_none());
}

#[test]
fn test_update_gostver_for_gost_and_profile_triggers_assemble() {
    let gv = "GOST_VERSION=\"2.0.0\"\nGOST_PROFILE_URL=\"https://kollontai.2lp.in/profile.md\"\n";

    let (updated, assemble) = update_gostver_for_release(gv, "gost", "v3.0.0");
    assert!(assemble);
    assert!(updated.unwrap().contains("GOST_VERSION=\"3.0.0\""));

    let (same, same_assemble) = update_gostver_for_release(gv, "gost", "2.0.0");
    assert!(same.is_none());
    assert!(!same_assemble);

    // Perfil correspondente deve acionar assemble mesmo sem GOST_PROFILE_VERSION
    let (_, prof_assemble) = update_gostver_for_release(gv, "gost-profile-kollontai", "2.1.0");
    assert!(prof_assemble);

    // Perfil não relacionado não deve acionar assemble
    let (_, unrelated_assemble) = update_gostver_for_release(gv, "gost-profile-lilya", "2.1.0");
    assert!(!unrelated_assemble);
}

#[test]
fn test_extract_workspace_members_reads_multi_crate_repos() {
    let ws = "[workspace]\nmembers = [\"crates/mandu-core\", \"crates/mandu-tui\"]\n";
    let members = extract_workspace_members(ws);
    assert_eq!(members, vec!["crates/mandu-core", "crates/mandu-tui"]);
}

#[test]
fn test_cli_parsing_cascade_command() {
    let cli = Cli::try_parse_from([
        "kn",
        "cascade",
        "--kind",
        "cargo",
        "--package",
        "urupema",
        "--version",
        "0.1.3",
        "--dry-run",
    ])
    .unwrap();
    match cli.command {
        Some(Commands::Cascade(args)) => {
            assert_eq!(args.kind, "cargo");
            assert_eq!(args.package, "urupema");
            assert_eq!(args.version, "0.1.3");
            assert!(args.dry_run);
        }
        _ => panic!("Esperado comando Cascade"),
    }
}

#[test]
fn test_extract_active_run_ids_filters_running_and_waiting() {
    let payload = serde_json::json!({
        "workflow_runs": [
            { "id": 2404, "status": "waiting" },
            { "id": 2403, "status": "running" },
            { "id": 2402, "status": "success" },
            { "id": 2401, "status": "cancelled" },
            { "id": 2400, "status": "failure" }
        ]
    });
    let ids = extract_active_run_ids(&payload);
    assert_eq!(ids, vec![2404, 2403]);
}

#[test]
fn test_trigger_gost_ci_cancels_active_runs_before_dispatch() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let requests = Arc::new(Mutex::new(Vec::<String>::new()));
    let reqs_clone = Arc::clone(&requests);

    let handle = thread::spawn(move || {
        for _ in 0..4 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req_text = String::from_utf8_lossy(&buf[..n]).to_string();
            let first_line = req_text.lines().next().unwrap_or("").to_string();
            reqs_clone.lock().unwrap().push(first_line.clone());

            if first_line.starts_with("GET ") {
                let body = r#"{"workflow_runs":[{"id":2404,"status":"waiting"},{"id":2403,"status":"running"},{"id":2402,"status":"success"}]}"#;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
            } else {
                let resp =
                    "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                let _ = stream.write_all(resp.as_bytes());
            }
        }
    });

    let base_url = format!("http://{}", addr);
    trigger_gost_ci_rebuild(&base_url, "lumen", "tok", false).expect("rebuild deve concluir");
    handle.join().unwrap();

    let recorded = requests.lock().unwrap();
    assert_eq!(recorded.len(), 4);
    assert!(recorded[0].starts_with("GET /api/v1/repos/lumen/gost-ci/actions/runs?limit=5"));
    assert!(recorded[1].starts_with("POST /api/v1/repos/lumen/gost-ci/actions/runs/2404/cancel"));
    assert!(recorded[2].starts_with("POST /api/v1/repos/lumen/gost-ci/actions/runs/2403/cancel"));
    assert!(recorded[3].starts_with(
        "POST /api/v1/repos/lumen/gost-ci/actions/workflows/build-images.yml/dispatches"
    ));
}
