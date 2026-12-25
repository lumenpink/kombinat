//! Contrato do kombinat#97: pré-voo da curadoria nomeia o
//! pré-requisito que falta — nunca mais um ENOENT opaco.
//!
//! A curadoria executa `python3 scripts/banca_pipeline.py` no
//! checkout da Banca. Em produção (contêiner do gossnabd sem
//! python3), o spawn morria com "No such file or directory" e a
//! entrega fechava com ERR_CURATION_RECIPE_FAILED — a entrega
//! pousava, a curadoria nunca fechava limpa, e o erro não dizia o
//! quê faltava (entregas do lacraia 2026-12-24 e do lauda
//! 2026-12-25).

use kombinat::cd::curation::{CurationRequest, curation_prereq_error, run_banca_pipeline_recipe};
use std::fs;
use tempfile::tempdir;

fn req() -> CurationRequest {
    CurationRequest {
        app: "lacraia".to_string(),
        channel: "dev".to_string(),
        version: "0.2.0-dev.432".to_string(),
        commit: "65bdb381e8129297fd337e305ae7d37a25b78b45".to_string(),
        assets: vec![],
    }
}

#[test]
fn prereq_completo_nao_bloqueia() {
    assert_eq!(curation_prereq_error(true, true), None);
}

#[test]
fn sem_a_receita_no_checkout_erro_nomeia_a_receita() {
    let err = curation_prereq_error(false, true).expect("deve bloquear");
    assert!(err.starts_with("ERR_CURATION_PREREQ_MISSING"), "{err}");
    assert!(err.contains("banca_pipeline.py"), "{err}");
}

#[test]
fn sem_python3_erro_nomeia_o_python() {
    let err = curation_prereq_error(true, false).expect("deve bloquear");
    assert!(err.starts_with("ERR_CURATION_PREREQ_MISSING"), "{err}");
    assert!(err.contains("python3"), "{err}");
}

#[test]
fn receita_roda_prevoo_antes_do_spawn() {
    // Checkout sem a receita: o erro é o pré-voo nomeado, não o
    // ENOENT do spawn — determinístico em qualquer máquina.
    let dir = tempdir().unwrap();
    let err = run_banca_pipeline_recipe(dir.path(), &req()).unwrap_err();
    assert!(err.starts_with("ERR_CURATION_PREREQ_MISSING"), "{err}");
    assert!(err.contains("banca_pipeline.py"), "{err}");
}

#[test]
fn receita_presente_nao_e_bloqueada_pelo_prevoo_da_receita() {
    // Com a receita presente (script que sai 0), o pré-voo passa e a
    // receita roda — se o python3 desta máquina faltar, o erro
    // nomeia o python, nunca a receita.
    let dir = tempdir().unwrap();
    let scripts = dir.path().join("scripts");
    fs::create_dir_all(&scripts).unwrap();
    fs::write(
        scripts.join("banca_pipeline.py"),
        "import sys\nsys.exit(0)\n",
    )
    .unwrap();
    match run_banca_pipeline_recipe(dir.path(), &req()) {
        Ok(()) => {}
        Err(e) => {
            assert!(e.contains("python3"), "{e}");
            assert!(!e.contains("banca_pipeline.py —"), "{e}");
        }
    }
}
