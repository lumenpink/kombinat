use clap::Parser;
use kombinat::cli::{Cli, Commands};

#[test]
fn test_cli_rejects_daemon_and_serve_commands() {
    let parse_daemon = Cli::try_parse_from(["kn", "daemon"]);
    assert!(
        parse_daemon.is_err(),
        "Subcomando 'daemon' deve ser rejeitado"
    );

    let parse_serve = Cli::try_parse_from(["kn", "serve"]);
    assert!(
        parse_serve.is_err(),
        "Subcomando 'serve' deve ser rejeitado"
    );
}

#[test]
fn test_cli_delivery_remote_parsing_and_dispatch_removed() {
    assert!(
        Cli::try_parse_from(["kn", "dispatch", "lauda", "1.4.0"]).is_err(),
        "Subcomando legado 'dispatch' deve ser rejeitado"
    );

    let parsed = Cli::try_parse_from([
        "kn",
        "delivery",
        "--app",
        "lauda",
        "--version",
        "1.4.0",
        "--channel",
        "stable",
    ])
    .expect("parse delivery");

    match parsed.command {
        Some(Commands::Delivery(args)) => {
            assert_eq!(args.app.as_deref(), Some("lauda"));
            assert_eq!(args.version.as_deref(), Some("1.4.0"));
            assert_eq!(args.channel, "stable");
        }
        _ => panic!("Esperado subcomando Delivery"),
    }
}

#[test]
fn test_mutation_cli_rejects_legacy_port_and_host_flags() {
    let parse_port = Cli::try_parse_from(["kn", "--port", "4040"]);
    assert!(parse_port.is_err(), "Flag --port global deve ser rejeitada");

    let parse_host = Cli::try_parse_from(["kn", "--host", "127.0.0.1"]);
    assert!(parse_host.is_err(), "Flag --host global deve ser rejeitada");
}

#[test]
fn test_mutation_rollback_and_status_variants() {
    let parsed_rollback = Cli::try_parse_from([
        "kn", "rollback", "gambi", "--tag", "v2.0.0", "--node", "obizero",
    ])
    .expect("parse rollback");

    match parsed_rollback.command {
        Some(Commands::Rollback(args)) => {
            assert_eq!(args.stack, "gambi");
            assert_eq!(args.tag.as_deref(), Some("v2.0.0"));
            assert_eq!(args.node.as_deref(), Some("obizero"));
        }
        _ => panic!("Esperado subcomando Rollback"),
    }

    let parsed_status = Cli::try_parse_from(["kn", "status", "--json"]).expect("parse status");
    match parsed_status.command {
        Some(Commands::Status(args)) => {
            assert!(args.json);
        }
        _ => panic!("Esperado subcomando Status"),
    }
}

#[test]
fn test_docker_and_compose_manifests_are_purged() {
    assert!(
        !std::path::Path::new("Dockerfile").exists(),
        "Dockerfile deve ser purgado do Kombinat"
    );
    assert!(
        !std::path::Path::new("compose.yaml").exists(),
        "compose.yaml deve ser purgado do Kombinat"
    );
}

#[test]
fn test_mutation_readme_purged_container_instructions() {
    let readme = std::fs::read_to_string("README.md").expect("README deve existir");
    assert!(
        !readme.contains("## 🐳 Conteinerização"),
        "README não deve conter seção legada de conteinerização autônoma"
    );
    assert!(
        !readme.contains("O Kombinat executa em container isolado na rede privada"),
        "README não deve instruir execução própria em contêiner autônomo"
    );
    assert!(
        readme.contains("## ⚙️ Arquitetura CLI & Execução"),
        "README deve documentar arquitetura CLI sob demanda"
    );
}
