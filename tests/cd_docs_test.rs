use std::path::Path;

#[test]
fn test_living_documentation_cd_orchestrator() {
    let readme = std::fs::read_to_string("README.md").expect("README.md must exist");
    assert!(readme.contains("Continuous Deployment (CD)"));
    assert!(readme.contains("Despacho Externo de Artefatos"));
    assert!(readme.contains("Continuous Deployment de Stacks via SSH"));

    let cd_doc = std::fs::read_to_string("docs/cd-orchestrator.md")
        .expect("docs/cd-orchestrator.md must exist");
    assert!(cd_doc.contains("Banca (Cloudflare R2)"));
    assert!(cd_doc.contains("DELETE /api/packages"));
    assert!(cd_doc.contains("POST /api/v1/events/deployment"));

    assert!(
        !Path::new("docs/specs").exists(),
        "docs/specs directory must be purged"
    );
}
