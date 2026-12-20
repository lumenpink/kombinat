//! Contrato do preparo e dos gates de assinatura da delivery da
//! Pratilera (ticket #75, desenho de 2026-12-20): a CI (GitHub) constrói
//! os APKs sem a assinatura da fábrica; quem assina é o Kombinat, na
//! delivery, com a keystore que já mora no servidor — com gates de
//! assinante e de versão canônica antes de qualquer publicação.

use kombinat::cd::pratilera::{
    ApkSignatureConfig, ApkSigner, ApkVersionInfo, FACTORY_SIGNER_SHA256, build_pratilera_index_v1,
    canonical_version_of, classify_signer_from_certs, derive_version_code, gate_apk_version,
    inspect_apk_signer, prepare_apk_for_delivery,
};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::{TempDir, tempdir};

fn sig_cfg(tmp: &TempDir) -> ApkSignatureConfig {
    let ks = tmp.path().join("in_twolp_release.keystore");
    fs::write(&ks, b"keystore-de-teste").unwrap();
    ApkSignatureConfig {
        keystore_path: ks,
        key_alias: "in_twolp".to_string(),
        keystore_password: Some("teste".to_string()),
        simulated: true,
    }
}

fn fixture_apk(dir: &Path, name: &str, extra: &[u8]) -> PathBuf {
    let p = dir.join(name);
    let mut bytes = b"PK\x03\x04".to_vec();
    bytes.extend_from_slice(extra);
    fs::write(&p, bytes).unwrap();
    p
}

const CERTS_FABRICA: &str = "Signer #1 certificate DN: CN=in.twolp, O=2lp, C=BR\n\
Signer #1 certificate SHA-256 digest: 7beec8b0a6c7946b04d538543d495a8210ad6cfc1859f42e7180bcfbd38fe582\n\
Signer #1 certificate SHA-1 digest: 00112233445566778899aabbccddeeff00112233";

const CERTS_DEBUG: &str = "Signer #1 certificate DN: CN=Android Debug, O=Android, C=US\n\
Signer #1 certificate SHA-256 digest: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

const CERTS_TERCEIRO: &str = "Signer #1 certificate DN: CN=Loja Alheia, O=Terceiros, C=US\n\
Signer #1 certificate SHA-256 digest: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

#[test]
fn classifica_assinante_da_fabrica_pelo_digest() {
    assert_eq!(
        classify_signer_from_certs(CERTS_FABRICA, true),
        ApkSigner::Factory
    );
}

#[test]
fn classifica_assinatura_debug_como_descartavel() {
    assert_eq!(
        classify_signer_from_certs(CERTS_DEBUG, true),
        ApkSigner::Disposable
    );
}

#[test]
fn classifica_terceiro_como_desconhecido() {
    match classify_signer_from_certs(CERTS_TERCEIRO, true) {
        ApkSigner::Unknown(desc) => assert!(
            desc.contains("Loja Alheia"),
            "com DN presente, a descrição é o DN do assinante: {desc}"
        ),
        outro => panic!("esperado Unknown, veio {outro:?}"),
    }
}

#[test]
fn classifica_desconhecido_sem_dn_usa_o_digest() {
    let so_digest = "Signer #1 certificate SHA-256 digest: cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    match classify_signer_from_certs(so_digest, true) {
        ApkSigner::Unknown(desc) => assert!(
            desc.starts_with("cccc"),
            "sem DN, a descrição é o digest do certificado: {desc}"
        ),
        outro => panic!("esperado Unknown, veio {outro:?}"),
    }
}

#[test]
fn classifica_desconhecido_sem_dn_nem_digest_explica() {
    match classify_signer_from_certs("Verifies\n", true) {
        ApkSigner::Unknown(desc) => assert!(
            desc.contains("sem DN/digest"),
            "sem DN nem digest, a descrição explica a ausência: {desc}"
        ),
        outro => panic!("esperado Unknown, veio {outro:?}"),
    }
}

#[test]
fn classifica_apk_sem_assinatura_como_descartavel() {
    let saida = "DOES NOT VERIFY\nERROR: Missing META-INF/MANIFEST.MF";
    assert_eq!(
        classify_signer_from_certs(saida, false),
        ApkSigner::Disposable
    );
}

#[test]
fn versao_canonica_remove_o_sufixo_nightly_da_ci() {
    assert_eq!(
        canonical_version_of("0.3.0-dev.107+20261206.bb6dd59-dev.20261214.1df334a"),
        "0.3.0-dev.107+20261206.bb6dd59"
    );
    // Estável: a versão do pacote já é a canônica.
    assert_eq!(canonical_version_of("1.2.3"), "1.2.3");
    // Pacote dev sem o sufixo da CI: nada a remover (o `-dev.211` é o
    // contador, não o sufixo nightly).
    assert_eq!(
        canonical_version_of("0.6.0-dev.211+20261125.b2df7ca"),
        "0.6.0-dev.211+20261125.b2df7ca"
    );
}

#[test]
fn derivacao_canonica_de_version_code() {
    assert_eq!(derive_version_code("0.3.0-dev.107+20261206.bb6dd59"), 107);
    assert_eq!(derive_version_code("1.2.3"), 10203);
}

#[test]
fn gate_de_versao_aceita_a_canonica_e_recusa_divergencia() {
    let entrega = "0.3.0-dev.107+20261206.bb6dd59-dev.20261214.1df334a";
    let ok = ApkVersionInfo {
        version_name: "0.3.0-dev.107+20261206.bb6dd59".to_string(),
        version_code: 107,
    };
    assert!(gate_apk_version(&ok, entrega).is_ok());

    let nome_divergente = ApkVersionInfo {
        version_name: "0.3.0-dev.106+20261206.bb6dd59".to_string(),
        version_code: 107,
    };
    let err = gate_apk_version(&nome_divergente, entrega).unwrap_err();
    assert!(
        err.to_string().contains("ERR_APK_VERSION_MISMATCH"),
        "erro deve nomear a divergência de versionName: {err}"
    );

    let codigo_divergente = ApkVersionInfo {
        version_name: "0.3.0-dev.107+20261206.bb6dd59".to_string(),
        version_code: 999,
    };
    let err = gate_apk_version(&codigo_divergente, entrega).unwrap_err();
    assert!(
        err.to_string().contains("ERR_APK_VERSION_CODE_MISMATCH"),
        "erro deve nomear a divergência de versionCode: {err}"
    );
}

#[test]
fn preparo_assina_apk_sem_assinatura_e_ele_passa_na_inspecao() {
    let tmp = tempdir().unwrap();
    let cfg = sig_cfg(&tmp);
    let apk = fixture_apk(tmp.path(), "mocambo.apk", b"conteudo-do-apk");

    let (final_path, _info) = prepare_apk_for_delivery(
        &apk,
        "0.3.0-dev.107+20261206.bb6dd59-dev.20261214.1df334a",
        &cfg,
    )
    .expect("APK descartável deve ser assinado pela delivery");

    assert_ne!(final_path, apk, "o preparo produz o APK assinado ao lado");
    assert_eq!(
        inspect_apk_signer(&final_path, &cfg).unwrap(),
        ApkSigner::Factory,
        "depois do preparo, o assinante tem que ser o da fábrica"
    );
}

#[test]
fn preparo_preserva_apk_que_ja_tem_a_assinatura_da_fabrica() {
    let tmp = tempdir().unwrap();
    let cfg = sig_cfg(&tmp);
    // A marca hermética da assinatura simulada do próprio Kombinat é o
    // que a inspeção simulada reconhece como assinatura da fábrica.
    let apk = fixture_apk(
        tmp.path(),
        "lauda.apk",
        b"conteudo\n--- SIGNED-BY-KOMBINAT-V3 ---",
    );
    let bytes_antes = fs::read(&apk).unwrap();

    let (final_path, _info) =
        prepare_apk_for_delivery(&apk, "0.6.0-dev.211+20261125.b2df7ca", &cfg)
            .expect("APK da fábrica passa sem re-assinar");

    assert_eq!(final_path, apk, "idempotente: o mesmo arquivo é devolvido");
    assert_eq!(
        fs::read(&final_path).unwrap(),
        bytes_antes,
        "bytes intocados: nenhuma re-assinatura por cima"
    );
}

#[test]
fn preparo_recusa_apk_de_assinante_desconhecido() {
    let tmp = tempdir().unwrap();
    let cfg = sig_cfg(&tmp);
    let apk = fixture_apk(
        tmp.path(),
        "suspeito.apk",
        b"conteudo\n--- SIGNED-BY-TERCEIRO ---",
    );

    let err = prepare_apk_for_delivery(&apk, "1.0.0", &cfg)
        .expect_err("assinante desconhecido nunca é publicado nem re-assinado");
    assert!(
        err.to_string().contains("ERR_APK_SIGNER_REFUSED"),
        "a recusa deve ser ruidosa e nomeada: {err}"
    );
}

#[test]
fn constante_do_assinante_da_fabrica_e_a_mesma_do_indice() {
    assert_eq!(
        FACTORY_SIGNER_SHA256,
        "7beec8b0a6c7946b04d538543d495a8210ad6cfc1859f42e7180bcfbd38fe582"
    );
    let index = build_pratilera_index_v1(
        "in.twolp.mocambo",
        "mocambo",
        "0.3.0-dev.107+20261206.bb6dd59",
        "mocambo.apk",
        "deadbeef",
        123,
        107,
        26,
        34,
        None,
    );
    assert_eq!(
        index["packages"]["in.twolp.mocambo"][0]["signer"], FACTORY_SIGNER_SHA256,
        "índice e gates leem o assinante da mesma constante"
    );
}
