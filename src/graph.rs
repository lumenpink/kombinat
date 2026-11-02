use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionType {
    Update,
    Pinned(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KombinatConfig {}

impl KombinatConfig {
    pub fn from_toml(_raw: &str) -> Result<Self, String> {
        Err("not implemented".to_string())
    }

    pub fn resolve_downstreams(&self, _pkg: &str, _version: &str) -> Vec<DownstreamAction> {
        vec![]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownstreamAction {
    pub repo: String,
    pub target_file: String,
    pub action_type: ActionType,
    pub constant: Option<String>,
}
