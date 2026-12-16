use std::fs;
use std::path::Path;

#[test]
fn test_github_workflow_mirrors_canonical_checks_only() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let github_yml = manifest_dir.join(".github/workflows/ci.yml");

    assert!(
        github_yml.is_file(),
        ".github/workflows/ci.yml deve existir (espelho de checks pro GitHub Actions)"
    );

    let content = fs::read_to_string(&github_yml).expect("ler .github/workflows/ci.yml");

    assert!(
        content.contains("runs-on: ubuntu-latest"),
        "workflow do GitHub deve usar 'runs-on: ubuntu-latest'"
    );
    assert!(
        content.contains("github.server_url == 'https://github.com'"),
        "job deve ter guarda de server_url pra ser no-op se a Forgejo ler o arquivo"
    );

    // Equivalencia com o job de checks do workflow canonico da Gambi.
    let canonical = fs::read_to_string(manifest_dir.join(".forgejo/workflows/ci.yml"))
        .expect("ler .forgejo/workflows/ci.yml");
    for cmd in [
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test --all-targets",
        "cccp check --strict",
    ] {
        assert!(
            canonical.contains(cmd),
            "workflow canonico deve conter '{cmd}'"
        );
        assert!(
            content.contains(cmd),
            "workflow do GitHub deve espelhar o comando '{cmd}' do canonico"
        );
    }

    // Sem segredos, sem publish/CD, sem host interno: publicar e so na Gambi.
    // O par no_proxy/NO_PROXY no mesmo env tambem e proibido aqui: o
    // compilador de workflows do GitHub rejeita o arquivo inteiro com ele.
    for forbidden in [
        "secrets.",
        "publish-nightly",
        "cccp package upload",
        "cargo zigbuild",
        "gambi.2lp.in",
        "GAMBI_2LP_IN_TOKEN",
        "NO_PROXY",
    ] {
        assert!(
            !content.contains(forbidden),
            "workflow do GitHub nao deve conter '{forbidden}'"
        );
    }
}

#[test]
fn test_canonical_publish_image_comes_from_ghcr() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let canonical = fs::read_to_string(manifest_dir.join(".forgejo/workflows/ci.yml"))
        .expect("ler .forgejo/workflows/ci.yml");

    assert!(
        canonical.contains("image: ghcr.io/lumenpink/gost-ci-cross:latest"),
        "job publish-nightly do canonico deve usar a imagem hermetica pelo GHCR, mesma tag"
    );
    assert!(
        !canonical.contains("gambi.2lp.in/lumen/gost-ci-cross"),
        "canonico nao deve mais referenciar a imagem gost-ci pelo registro interno"
    );
    // O publish continua existindo e exclusivo do canonico.
    assert!(
        canonical.contains("publish-nightly"),
        "workflow canonico deve manter o job publish-nightly"
    );
    assert!(
        canonical.contains("cccp package upload"),
        "workflow canonico deve manter o upload de pacotes do publish-nightly"
    );
}
