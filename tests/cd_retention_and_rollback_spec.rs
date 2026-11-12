use kombinat::cd::dispatch::{BancaRetentionPolicy, apply_retention_policy};
use kombinat::cd::ssh_deploy::{DeployOutcome, execute_mock_deploy};

#[test]
fn test_banca_retention_policy_stable() {
    let policy = BancaRetentionPolicy::default(); // max_stable = 5, max_nightly = 10
    let versions = vec![
        "1.0.0".to_string(),
        "1.1.0".to_string(),
        "1.2.0".to_string(),
        "1.3.0".to_string(),
        "1.4.0".to_string(),
        "1.5.0".to_string(),
        "1.6.0".to_string(),
    ];

    let (retained, purged) = apply_retention_policy(&versions, "stable", &policy);

    assert_eq!(retained.len(), 5);
    assert_eq!(purged.len(), 2);
    assert_eq!(purged, vec!["1.0.0", "1.1.0"]);
    assert_eq!(retained, vec!["1.2.0", "1.3.0", "1.4.0", "1.5.0", "1.6.0"]);
}

#[test]
fn test_banca_retention_policy_nightly() {
    let policy = BancaRetentionPolicy::default();
    let mut versions = Vec::new();
    for i in 1..=15 {
        versions.push(format!("0.1.0-dev.{}", i));
    }

    let (retained, purged) = apply_retention_policy(&versions, "nightly", &policy);

    assert_eq!(retained.len(), 10);
    assert_eq!(purged.len(), 5);
    assert_eq!(purged[0], "0.1.0-dev.1");
    assert_eq!(retained.last().unwrap(), "0.1.0-dev.15");
}

#[test]
fn test_deploy_health_check_success() {
    let outcome = execute_mock_deploy("gambi", "v1.2.0", |_url| true);
    assert_eq!(outcome, DeployOutcome::Success);
}

#[test]
fn test_deploy_health_check_failure_triggers_rollback() {
    let outcome = execute_mock_deploy("gambi", "v1.2.0", |_url| false);
    match outcome {
        DeployOutcome::RolledBack { reason } => {
            assert!(reason.contains("Health probe failed for gambi"));
        }
        DeployOutcome::Success => panic!("Deveria ter sofrido rollback"),
    }
}
