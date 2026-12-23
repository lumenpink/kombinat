use std::fs;
use std::path::Path;

// Contrato: docs/ci-e-espelho-github.md
// O GitHub e o executor unico da CI: checks + publicacao do kn nas
// releases do proprio repo. O .forgejo/workflows/ foi removido
// (kombinat#72) e a publicacao nasce desacoplada (decisao 2026-12-21):
// imagem de build e destinos derivados do contexto do repo ou de
// variaveis do repo, nenhum endereco da infra da dona hardcoded.

#[test]
fn test_github_workflow_is_the_only_workflow() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));

    assert!(
        manifest_dir.join(".github/workflows/ci.yml").is_file(),
        ".github/workflows/ci.yml deve existir (workflow unico de CI)"
    );
    assert!(
        !manifest_dir.join(".forgejo/workflows/ci.yml").exists(),
        ".forgejo/workflows/ci.yml nao deve existir: a CI roda so no GitHub"
    );
}

#[test]
fn test_github_workflow_checks_and_publish_contract() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let content = fs::read_to_string(manifest_dir.join(".github/workflows/ci.yml"))
        .expect("ler .github/workflows/ci.yml");

    assert!(
        content.contains("runs-on: ubuntu-latest"),
        "workflow do GitHub deve usar 'runs-on: ubuntu-latest'"
    );
    assert!(
        content.contains("github.server_url == 'https://github.com'"),
        "jobs devem ter guarda de server_url pra serem no-op se a Forgejo ler o arquivo"
    );

    // Checks canonicos, no workflow unico.
    for cmd in [
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test --all-targets",
        "cccp check --strict",
    ] {
        assert!(
            content.contains(cmd),
            "workflow deve conter o comando de check '{cmd}'"
        );
    }

    // Publish do kn desacoplado: build musl estatico, releases do
    // proprio repo (canal nightly + versionada), imagem de build por
    // variavel ou derivada do dono do repo, so a partir da main.
    for needle in [
        "publish-kn:",
        "cargo zigbuild",
        "x86_64-unknown-linux-musl",
        "gh release",
        "nightly",
        "kn-linux-amd64",
        "contents: write",
        "refs/heads/main",
        "vars.KN_BUILD_IMAGE",
        "github.repository_owner",
        "secrets.GITHUB_TOKEN",
    ] {
        assert!(content.contains(needle), "workflow deve conter '{needle}'");
    }

    // Nenhum endereco da infra dela, nenhum nome literal da fabrica,
    // nenhum segredo alem do GITHUB_TOKEN, nenhum caminho de
    // publicacao antigo (Generic Packages da Gambi, publish da forja).
    // O par no_proxy/NO_PROXY no mesmo env tambem e proibido: o
    // compilador de workflows do GitHub rejeita o arquivo inteiro.
    for forbidden in [
        "gambi.2lp.in",
        "crates.2lp.in",
        "lumenpink",
        "GAMBI",
        "cccp package upload",
        "publish-nightly",
        "NO_PROXY",
    ] {
        assert!(
            !content.contains(forbidden),
            "workflow do GitHub nao deve conter '{forbidden}'"
        );
    }
    assert_eq!(
        content.matches("secrets.").count(),
        content.matches("secrets.GITHUB_TOKEN").count(),
        "o unico segredo referenciado deve ser o GITHUB_TOKEN do run"
    );
}

/// Contrato do passo `Publish versioned release`: apenas SemVer limpo (`X.Y.Z`)
/// com tag ancorada `v<X.Y.Z>` ja existente no espelho `origin` gera release
/// via `--verify-tag`. Mutacao dirigida 3/3 morta: reintroducao de `DATE_STAMP`,
/// remocao de `--verify-tag` e remocao da guarda `git ls-remote`.
#[test]
fn test_publish_versioned_release_uses_anchored_clean_tag() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let content = fs::read_to_string(manifest_dir.join(".github/workflows/ci.yml"))
        .expect("ler .github/workflows/ci.yml");

    let step_marker = "- name: \"Publish versioned release\"";
    let step_start = content
        .find(step_marker)
        .expect("workflow deve conter o passo 'Publish versioned release'");
    let step_block = &content[step_start..];

    // Regra permanente (2026-12-23): tag e sempre de release limpa;
    // versao -dev nao gera tag nunca; release versionada ancora em v<X.Y.Z>.
    for forbidden in [
        "DATE_STAMP",
        "GIT_SHA",
        "cut -d'+'",
        "--target",
        "+${DATE_STAMP}",
    ] {
        assert!(
            !step_block.contains(forbidden),
            "passo 'Publish versioned release' nao deve conter '{forbidden}'"
        );
    }

    for required in [
        "head -n 1 VERSION",
        "^[0-9]+\\.[0-9]+\\.[0-9]+$",
        "TAG=\"v${VER}\"",
        "git ls-remote --exit-code --tags origin \"refs/tags/${TAG}\"",
        "gh release create \"$TAG\" kn",
        "--verify-tag",
    ] {
        assert!(
            step_block.contains(required),
            "passo 'Publish versioned release' deve conter '{required}'"
        );
    }
}
