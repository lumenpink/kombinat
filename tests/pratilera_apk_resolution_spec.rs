//! Resolução do APK dentro do pacote genérico da Gambi (kombinat#98).
//!
//! A entrega mobile resolve o ficheiro APK **só a partir da listagem
//! real do pacote** — nunca fabrica o nome `{app}.apk`:
//! - o canônico `{app}.apk` listado vence, mesmo entre outros `.apk`;
//! - sem o canônico, o único `.apk` da listagem é o resolvido;
//! - vários `.apk` sem o canônico é ambiguidade nomeada;
//! - nenhum `.apk` é `ERR_PACKAGE_NO_APK` (janela de upload ou
//!   pacote incompleto) — o erro que, disfarçado de download 404,
//!   matou o dispatch disp-ebed87b0 do lauda em 2026-12-25.

use kombinat::cd::pratilera::resolve_apk_filename;

fn files(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

#[test]
fn canonico_vence_entre_varios_apks() {
    let listing = files(&[
        "SHA256SUMS",
        "lauda-0.6.0-linux-amd64.tar.gz",
        "lauda-latest.apk",
        "lauda-nightly.apk",
        "lauda.apk",
    ]);
    assert_eq!(
        resolve_apk_filename("lauda", &listing).unwrap(),
        "lauda.apk"
    );
}

#[test]
fn unico_apk_sem_canonico_eh_o_resolvido() {
    let listing = files(&["SHA256SUMS", "app-release.apk"]);
    assert_eq!(
        resolve_apk_filename("lauda", &listing).unwrap(),
        "app-release.apk"
    );
}

#[test]
fn nenhum_apk_eh_erro_nomeado_sem_fabricar_nome() {
    let listing = files(&["SHA256SUMS", "lauda-linux-amd64.tar.gz"]);
    let err = resolve_apk_filename("lauda", &listing).unwrap_err();
    assert!(
        err.contains("ERR_PACKAGE_NO_APK"),
        "erro deve ser o nomeado ERR_PACKAGE_NO_APK: {err}"
    );
}

#[test]
fn varios_apks_sem_canonico_eh_ambiguidade_nomeada() {
    let listing = files(&["a.apk", "b.apk"]);
    let err = resolve_apk_filename("lauda", &listing).unwrap_err();
    assert!(
        err.contains("ERR_PACKAGE_APK_AMBIGUOUS"),
        "erro deve ser o nomeado ERR_PACKAGE_APK_AMBIGUOUS: {err}"
    );
}

#[test]
fn listagem_vazia_eh_erro_nomeado() {
    let err = resolve_apk_filename("lauda", &[]).unwrap_err();
    assert!(err.contains("ERR_PACKAGE_NO_APK"), "erro: {err}");
}
