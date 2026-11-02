use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceMode {
    LocalReady,
    EphemeralClone(String),
}

pub fn audit_workspace(_path: &Path) -> WorkspaceMode {
    WorkspaceMode::LocalReady
}

pub fn apply_cargo_dependency_update(
    _raw: &str,
    _pkg: &str,
    _version: &str,
) -> Result<String, String> {
    Err("not implemented".to_string())
}

pub fn apply_c_abi_update(_raw: &str, _key: &str, _version: &str) -> Result<String, String> {
    Err("not implemented".to_string())
}
