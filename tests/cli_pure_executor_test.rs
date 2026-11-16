use clap::Parser;
use kombinat::cli::{Cli, Commands};

#[test]
fn test_cli_rejects_daemon_and_serve_commands() {
    let parse_daemon = Cli::try_parse_from(["kn", "daemon"]);
    assert!(parse_daemon.is_err(), "Subcomando 'daemon' deve ser rejeitado");

    let parse_serve = Cli::try_parse_from(["kn", "serve"]);
    assert!(parse_serve.is_err(), "Subcomando 'serve' deve ser rejeitado");
}

#[test]
fn test_cli_dispatch_and_deploy_parsing() {
    let parsed = Cli::try_parse_from([
        "kn",
        "dispatch",
        "lauda",
        "1.4.0",
        "--channel",
        "stable",
    ])
    .expect("parse dispatch");

    match parsed.command {
        Some(Commands::Dispatch(args)) => {
            assert_eq!(args.app, "lauda");
            assert_eq!(args.version, "1.4.0");
            assert_eq!(args.channel.as_deref(), Some("stable"));
        }
        _ => panic!("Esperado subcomando Dispatch"),
    }
}
