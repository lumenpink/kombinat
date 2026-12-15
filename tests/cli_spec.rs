use clap::Parser;
use kombinat::cli::{Cli, Commands};

#[test]
fn test_cli_parsing_deploy() {
    let cli = Cli::try_parse_from(["kn", "deploy", "gambi", "--node", "obione"]).unwrap();
    match cli.command {
        Some(Commands::Deploy(args)) => {
            assert_eq!(args.stack, "gambi");
            assert_eq!(args.node.as_deref(), Some("obione"));
        }
        _ => panic!("Esperado comando Deploy"),
    }
}

#[test]
fn test_cli_parsing_delivery_remote_and_rejects_legacy_dispatch() {
    assert!(
        Cli::try_parse_from(["kn", "dispatch", "cccp", "3.2.0"]).is_err(),
        "Subcomando legado 'dispatch' deve ter sido removido"
    );

    let cli = Cli::try_parse_from([
        "kn",
        "delivery",
        "--app",
        "cccp",
        "--version",
        "3.2.0",
        "--channel",
        "stable",
    ])
    .unwrap();
    match cli.command {
        Some(Commands::Delivery(args)) => {
            assert_eq!(args.app.as_deref(), Some("cccp"));
            assert_eq!(args.version.as_deref(), Some("3.2.0"));
            assert_eq!(args.channel, "stable");
        }
        _ => panic!("Esperado comando Delivery"),
    }
}

#[test]
fn test_cli_parsing_status_and_sync() {
    let cli = Cli::try_parse_from(["kn", "status", "--json"]).unwrap();
    match cli.command {
        Some(Commands::Status(args)) => {
            assert!(args.json);
        }
        _ => panic!("Esperado comando Status"),
    }

    let cli_sync = Cli::try_parse_from(["kn", "sync"]).unwrap();
    assert!(matches!(cli_sync.command, Some(Commands::Sync(_))));
}

#[test]
fn test_cli_parsing_rollback() {
    let cli = Cli::try_parse_from(["kn", "rollback", "gambi", "--tag", "v1.2.0"]).unwrap();
    match cli.command {
        Some(Commands::Rollback(args)) => {
            assert_eq!(args.stack, "gambi");
            assert_eq!(args.tag.as_deref(), Some("v1.2.0"));
        }
        _ => panic!("Esperado comando Rollback"),
    }
}
