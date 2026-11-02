use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionType {
    Update,
    Pinned(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub listen: String,
    pub forge_url: String,
    pub token_env: String,
    pub workspace_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownstreamConfig {
    pub repo: String,
    pub target_file: String,
    pub update_type: String,
    #[serde(default)]
    pub constant: Option<String>,
    #[serde(default)]
    pub pin: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageConfig {
    pub canonical_repo: String,
    #[serde(rename = "type")]
    pub package_type: String,
    #[serde(default)]
    pub downstreams: Vec<DownstreamConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KombinatConfig {
    pub service: ServiceConfig,
    #[serde(default)]
    pub packages: HashMap<String, PackageConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownstreamAction {
    pub repo: String,
    pub target_file: String,
    pub update_type: String,
    pub new_version: String,
    pub action_type: ActionType,
    pub constant: Option<String>,
}

impl KombinatConfig {
    pub fn from_toml(raw: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(raw)
    }

    pub fn resolve_downstreams(&self, pkg: &str, new_version: &str) -> Vec<DownstreamAction> {
        let Some(package_cfg) = self.packages.get(pkg) else {
            return vec![];
        };

        package_cfg
            .downstreams
            .iter()
            .map(|d| {
                let action_type = match &d.pin {
                    Some(pinned_version) => ActionType::Pinned(pinned_version.clone()),
                    None => ActionType::Update,
                };

                DownstreamAction {
                    repo: d.repo.clone(),
                    target_file: d.target_file.clone(),
                    update_type: d.update_type.clone(),
                    new_version: new_version.to_string(),
                    action_type,
                    constant: d.constant.clone(),
                }
            })
            .collect()
    }
}
