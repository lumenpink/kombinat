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
}
