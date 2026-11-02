use kombinat::graph::{ActionType, KombinatConfig};

const TEST_CONFIG: &str = r#"
[service]
listen = "127.0.0.1:4040"
forge_url = "https://gambi.2lp.in"
token_env = "GAMBI_2LP_IN_TOKEN"
workspace_dir = "/tmp/kombinat"

[packages."joaju-pedigree"]
canonical_repo = "https://gambi.2lp.in/lumen/joaju-pedigree"
type = "cargo"
downstreams = [
  { repo = "https://gambi.2lp.in/lumen/joaju", target_file = "Cargo.toml", update_type = "cargo_dependency" }
]

[packages."joaju-pdf"]
canonical_repo = "https://gambi.2lp.in/lumen/joaju-pdf"
type = "generic_staticlib"
downstreams = [
  { repo = "https://gambi.2lp.in/lumen/joaju", target_file = "build.rs", update_type = "c_abi_static", constant = "JOAJU_PDF_REQUIRED_VERSION" },
  { repo = "https://gambi.2lp.in/lumen/pinned-app", target_file = "Cargo.toml", update_type = "cargo_dependency", pin = "0.0.1" }
]
"#;

#[test]
fn test_parse_kombinat_config() {
    let config = KombinatConfig::from_toml(TEST_CONFIG).expect("Config toml must parse");
    assert_eq!(config.service.listen, "127.0.0.1:4040");
    assert_eq!(config.packages.len(), 2);
}

#[test]
fn test_resolve_downstreams_and_pinning() {
    let config = KombinatConfig::from_toml(TEST_CONFIG).unwrap();

    // 1. Resolução para joaju-pedigree -> deve ter 1 ação ativa
    let actions = config.resolve_downstreams("joaju-pedigree", "0.2.0-dev.88");
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].repo, "https://gambi.2lp.in/lumen/joaju");
    assert_eq!(actions[0].target_file, "Cargo.toml");
    assert_eq!(actions[0].action_type, ActionType::Update);

    // 2. Resolução para joaju-pdf -> deve ter 1 ação ativa e 1 pinada (Skipped)
    let pdf_actions = config.resolve_downstreams("joaju-pdf", "0.0.3");
    assert_eq!(pdf_actions.len(), 2);

    let active = pdf_actions
        .iter()
        .find(|a| a.repo == "https://gambi.2lp.in/lumen/joaju")
        .unwrap();
    assert_eq!(active.action_type, ActionType::Update);
    assert_eq!(
        active.constant.as_deref(),
        Some("JOAJU_PDF_REQUIRED_VERSION")
    );

    let pinned = pdf_actions
        .iter()
        .find(|a| a.repo == "https://gambi.2lp.in/lumen/pinned-app")
        .unwrap();
    assert_eq!(
        pinned.action_type,
        ActionType::Pinned("0.0.1".to_string())
    );
}

#[test]
fn test_resolve_unknown_package() {
    let config = KombinatConfig::from_toml(TEST_CONFIG).unwrap();
    let actions = config.resolve_downstreams("nonexistent-pkg", "1.0.0");
    assert!(actions.is_empty());
}
