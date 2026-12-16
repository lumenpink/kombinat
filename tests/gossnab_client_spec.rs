use kombinat::gossnab::{DeploymentEvent, GossnabClient};

#[test]
fn test_gossnab_client_api_contract() {
    let client = GossnabClient::new("https://gossnab.2lp.in/api/v1");
    assert_eq!(client.base_url(), "https://gossnab.2lp.in/api/v1");

    // Test Staging Purge URL for Gambi package registry
    let purge_url = GossnabClient::gambi_package_url(
        "https://gambi.2lp.in",
        "lumen",
        "joaju",
        "0.3.0",
        "joaju-x86_64.tar.gz",
    );
    assert_eq!(
        purge_url,
        "https://gambi.2lp.in/api/packages/lumen/generic/joaju/0.3.0/joaju-x86_64.tar.gz"
    );

    // Test Deployment Event serialization (contrato canônico, ticket #53:
    // a struct é a de contracts::gossnab, reexportada pelo cliente)
    let event = DeploymentEvent {
        artifact_id: uuid::Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap(),
        app: "lauda-server".to_string(),
        version: "1.2.0".to_string(),
        channel: "stable".to_string(),
        status: "success".to_string(),
        staging_purged: true,
        nodes_updated: vec!["obizero".to_string(), "obione".to_string()],
    };
    let json = serde_json::to_string(&event).unwrap();
    assert!(json.contains("lauda-server"));
    assert!(json.contains("obizero"));
    assert!(
        !json.contains("target_hosts"),
        "campo fora do contrato não pode aparecer no JSON"
    );

    // Mutation Test: trailing slashes are normalized
    let slash_client = GossnabClient::new("https://gossnab.2lp.in/api/v1///");
    assert_eq!(slash_client.base_url(), "https://gossnab.2lp.in/api/v1");
}
