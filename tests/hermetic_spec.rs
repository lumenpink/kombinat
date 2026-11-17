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
        !Path::new("docs/specs").exists(),
        "docs/specs não deve existir no repositório"
    );
}

#[test]
fn test_cd_orchestrator_doc_contains_purged_section() {
    let doc = std::fs::read_to_string("docs/cd-orchestrator.md").unwrap();
    assert!(doc.contains("Purga de Módulos Arcaicos e Confinamento Hermético"));
    assert!(doc.contains("gossnab cascade"));
}
