//! Contrato do kombinat#69: remoção de uma entrada do índice da
//! Pratilera (`index-v1.json`), pras entradas órfãs que a loja não
//! deve mais oferecer — caso selo: `in.twolp.lacraia` (vc 362), o id
//! antigo que ficou pra trás quando o app passou a publicar como
//! `in.twolp.lacraia.app` (vc 432). O kombinat#100 (órfã
//! `in.twolp.mocambo`, da troca Mocambo -> Cafofo) usa o mesmo
//! mecanismo.
//!
//! A remoção é read-modify-write sobre o JSON: cai a entrada de
//! `apps[]` e a chave de `packages{}`, todo o resto fica intacto, e
//! pacote ausente é erro nomeado — nunca um no-op silencioso.

use kombinat::cd::pratilera::remove_package_from_index;
use serde_json::json;

fn indice() -> serde_json::Value {
    json!({
        "repo": {
            "name": "A Pratilera (Banca 2lp)",
            "address": "https://pratilera.2lp.in",
            "timestamp": 111,
            "version": 20
        },
        "requests": { "install": [], "uninstall": [] },
        "apps": [
            { "packageName": "in.twolp.lacraia", "name": "La Craia (antigo)", "suggestedVersionCode": "362" },
            { "packageName": "in.twolp.lacraia.app", "name": "La Craia", "suggestedVersionCode": "432" },
            { "packageName": "in.twolp.lauda", "name": "Lauda", "suggestedVersionCode": "404" }
        ],
        "packages": {
            "in.twolp.lacraia": [ { "packageName": "in.twolp.lacraia", "versionCode": 362, "apkName": "lacraia.apk" } ],
            "in.twolp.lacraia.app": [ { "packageName": "in.twolp.lacraia.app", "versionCode": 432, "apkName": "lacraia-0.2.0-dev.432.apk" } ],
            "in.twolp.lauda": [ { "packageName": "in.twolp.lauda", "versionCode": 404, "apkName": "lauda-0.6.0-dev.404.apk" } ]
        }
    })
}

#[test]
fn remove_a_orfa_e_preserva_as_vizinhas() {
    let out = remove_package_from_index(&indice(), "in.twolp.lacraia").expect("remove");
    let apps = out["apps"].as_array().unwrap();
    let names: Vec<&str> = apps
        .iter()
        .map(|a| a["packageName"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["in.twolp.lacraia.app", "in.twolp.lauda"]);
    let packages = out["packages"].as_object().unwrap();
    assert!(!packages.contains_key("in.twolp.lacraia"));
    assert_eq!(packages["in.twolp.lacraia.app"][0]["versionCode"], 432);
    assert_eq!(packages["in.twolp.lauda"][0]["versionCode"], 404);
    // O carimbo do repo anda; o resto do repo fica.
    assert!(out["repo"]["timestamp"].as_i64().unwrap() > 111);
    assert_eq!(out["repo"]["name"], "A Pratilera (Banca 2lp)");
}

#[test]
fn pacote_ausente_e_erro_nomeado_nao_noop() {
    let err = remove_package_from_index(&indice(), "in.twolp.inexistente").unwrap_err();
    assert!(
        err.starts_with("ERR_PRATILERA_INDEX_ENTRY_NOT_FOUND"),
        "{err}"
    );
    assert!(err.contains("in.twolp.inexistente"), "{err}");
}

#[test]
fn remocao_so_da_chave_de_packages_tambem_conta() {
    // Remanescente parcial (só em packages{}): remover é o certo.
    let mut idx = indice();
    idx["apps"]
        .as_array_mut()
        .unwrap()
        .retain(|a| a["packageName"] != "in.twolp.lacraia");
    let out = remove_package_from_index(&idx, "in.twolp.lacraia").expect("remove");
    assert!(
        !out["packages"]
            .as_object()
            .unwrap()
            .contains_key("in.twolp.lacraia")
    );
}

#[test]
fn remocao_so_do_apps_tambem_conta() {
    let mut idx = indice();
    idx["packages"]
        .as_object_mut()
        .unwrap()
        .remove("in.twolp.lacraia");
    let out = remove_package_from_index(&idx, "in.twolp.lacraia").expect("remove");
    assert!(
        out["apps"]
            .as_array()
            .unwrap()
            .iter()
            .all(|a| a["packageName"] != "in.twolp.lacraia")
    );
}
