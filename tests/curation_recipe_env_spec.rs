//! Spec do ticket #105: o ambiente do comando da receita da Banca.
//!
//! A prova 3 do tulipa-infra#471 mostrou a receita morrendo com
//! `ModuleNotFoundError: No module named 'scripts'`: correndo
//! `python3 scripts/banca_pipeline.py`, o `sys.path[0]` é o
//! diretório do script, não a raiz do checkout — os imports
//! absolutos `scripts.*` da receita só resolvem com a raiz do
//! checkout no `PYTHONPATH`. Este contrato prende o comando que o
//! runner monta: programa, argumentos, cwd e PYTHONPATH.

use kombinat::cd::curation::banca_pipeline_command;
use std::path::Path;

#[test]
fn comando_da_receita_exporta_pythonpath_do_checkout() {
    let checkout = Path::new("/srv/banca-checkout");
    let payload = Path::new("/tmp/payload.json");
    let cmd = banca_pipeline_command(checkout, payload);
    let envs: Vec<(String, Option<String>)> = cmd
        .get_envs()
        .map(|(k, v)| {
            (
                k.to_string_lossy().into_owned(),
                v.map(|s| s.to_string_lossy().into_owned()),
            )
        })
        .collect();
    assert!(
        envs.iter()
            .any(|(k, v)| k == "PYTHONPATH" && v.as_deref() == Some("/srv/banca-checkout")),
        "o spawn da receita deve exportar PYTHONPATH=<checkout> (achado: {envs:?})"
    );
}

#[test]
fn comando_da_receita_roda_no_checkout_com_os_argumentos_da_receita() {
    let checkout = Path::new("/srv/banca-checkout");
    let payload = Path::new("/tmp/payload.json");
    let cmd = banca_pipeline_command(checkout, payload);
    assert_eq!(cmd.get_current_dir(), Some(checkout));
    assert_eq!(cmd.get_program().to_string_lossy(), "python3");
    let args: Vec<String> = cmd
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        args,
        vec![
            "scripts/banca_pipeline.py",
            "--payload-file",
            "/tmp/payload.json",
            "--catalog",
            "site/downloads/catalog.json",
        ],
        "os argumentos da receita não mudam — só o ambiente"
    );
}
