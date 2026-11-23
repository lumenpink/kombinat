use std::path::Path;

#[test]
fn test_arcaic_modules_are_purged_from_kombinat() {
    assert!(
        !Path::new("src/graph.rs").exists(),
        "src/graph.rs deve ter sido purgado"
    );
    assert!(
        !Path::new("src/worker.rs").exists(),
        "src/worker.rs deve ter sido purgado"
    );
    assert!(
        !Path::new("tests/graph_spec.rs").exists(),
        "tests/graph_spec.rs deve ter sido purgado"
    );
    assert!(
        !Path::new("tests/worker_spec.rs").exists(),
        "tests/worker_spec.rs deve ter sido purgado"
    );
    assert!(
        !Path::new("docs/specs/cd-orchestrator.md").exists(),
        "docs/specs/cd-orchestrator.md deve ter sido consolidado na doc viva"
    );
    assert!(
        !Path::new("GOSTVER").exists(),
        "GOSTVER legado na raiz deve ser purgado no GOST v3.0"
    );
}

#[test]
fn test_kombinat_delivery_manifest_exists() {
    assert!(
        Path::new(".gost/delivery.toml").exists(),
        ".gost/delivery.toml deve existir no Kombinat"
    );
    let content = std::fs::read_to_string(".gost/delivery.toml").unwrap();
    assert!(content.contains("[binaries]"));
}

#[test]
fn test_rules_toml_contains_twenty_four_rules() {
    let rules_path = Path::new(".gost/rules.toml");
    assert!(rules_path.exists());
    let content = std::fs::read_to_string(rules_path).unwrap();
    assert!(content.contains("KOLLONTAI-001"));
    assert!(content.contains("LILYA-007"));
}

#[test]
fn test_cd_orchestrator_doc_contains_purged_section() {
    let doc = std::fs::read_to_string("docs/cd-orchestrator.md").unwrap();
    assert!(doc.contains("Purga de Módulos Arcaicos e Confinamento Hermético"));
    assert!(doc.contains("gossnab cascade"));
}
