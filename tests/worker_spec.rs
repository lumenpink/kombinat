use kombinat::worker::{
    WorkspaceMode, apply_c_abi_update, apply_cargo_dependency_update, audit_workspace,
};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_audit_workspace_dirty_or_missing_triggers_ephemeral() {
    let tmp = tempdir().unwrap();
    let repo_dir = tmp.path().join("repo");

    // 1. Diretório inexistente -> Clone efêmero
    let mode = audit_workspace(&repo_dir);
    assert!(matches!(mode, WorkspaceMode::EphemeralClone(_)));

    // 2. Diretório com git mas com arquivos não-commitados (dirty) -> Clone efêmero
    fs::create_dir_all(&repo_dir).unwrap();
    std::process::Command::new("git")
        .arg("init")
        .current_dir(&repo_dir)
        .output()
        .unwrap();

    fs::write(repo_dir.join("dirty.txt"), "uncommitted work").unwrap();

    let mode_dirty = audit_workspace(&repo_dir);
    assert!(matches!(mode_dirty, WorkspaceMode::EphemeralClone(_)));
}

#[test]
fn test_apply_cargo_dependency_update() {
    let raw_cargo = r#"[package]
name = "joaju"
version = "0.1.0"

[dependencies]
joaju-pedigree = { version = "0.2.0", registry = "gambi" }
serde = "1.0"
"#;

    let updated =
        apply_cargo_dependency_update(raw_cargo, "joaju-pedigree", "0.2.1-dev.1").unwrap();
    assert!(
        updated.contains(r#"joaju-pedigree = { version = "0.2.1-dev.1", registry = "gambi" }"#)
    );
    assert!(updated.contains(r#"serde = "1.0""#));
}

#[test]
fn test_apply_c_abi_static_update() {
    let raw_build_rs = r#"
fn main() {
    let required_version = "0.0.1";
    println!("cargo:rerun-if-changed=build.rs");
}
"#;

    let updated = apply_c_abi_update(raw_build_rs, "required_version", "0.0.2").unwrap();
    assert!(updated.contains(r#"let required_version = "0.0.2";"#));
}
