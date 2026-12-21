use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
struct RawProjectSection {
    pub name: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
struct RawRetentionConfig {
    pub stable: Option<usize>,
    pub nightly: Option<usize>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
struct RawBinariesSection {
    pub name: Option<String>,
    pub target: Option<String>,
    pub platforms: Option<Vec<String>>,
    pub purge_gambi: Option<bool>,
    pub retention: Option<RawRetentionConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
struct RawArtifactsSection {
    pub target: Option<String>,
    pub prefix: Option<String>,
    pub patterns: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
struct RawMobileSection {
    pub name: Option<String>,
    pub app_id: Option<String>,
    pub target: Option<String>,
    pub retention: Option<usize>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
struct RawSitesSection {
    pub name: Option<String>,
    pub domain: Option<String>,
    pub dir: Option<String>,
    pub target: Option<String>,
    pub manifest_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
struct RawServicesSection {
    pub stack: Option<String>,
    pub node: Option<String>,
    pub domain: Option<String>,
    pub healthz: Option<String>,
    pub previous_tag: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
struct RawDeliveryToml {
    pub project: Option<RawProjectSection>,
    pub binaries: Option<RawBinariesSection>,
    pub artifacts: Option<RawArtifactsSection>,
    pub mobile: Option<RawMobileSection>,
    pub sites: Option<RawSitesSection>,
    pub services: Option<RawServicesSection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BinariesDelivery {
    pub name: String,
    pub target: String,
    pub platforms: Vec<String>,
    pub purge_gambi: bool,
    pub max_stable: usize,
    pub max_nightly: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsDelivery {
    pub target: String,
    pub prefix: String,
    pub patterns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileDelivery {
    pub name: String,
    pub app_id: String,
    pub target: String,
    pub retention_limit: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SitesDelivery {
    pub name: String,
    pub domain: Option<String>,
    pub dir: String,
    pub target: String,
    /// URL padronizada do manifesto `ci_ready` (ticket #77):
    /// presente, a frente de sites entrega pelo manifesto; ausente,
    /// segue no bundle do registo genérico da Gambi.
    pub manifest_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServicesDelivery {
    pub stack: String,
    pub node: String,
    pub domain: Option<String>,
    pub healthz: String,
    pub previous_tag: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryConfig {
    pub project_name: String,
    pub binaries: Option<BinariesDelivery>,
    pub artifacts: Option<ArtifactsDelivery>,
    pub mobile: Option<MobileDelivery>,
    pub sites: Option<SitesDelivery>,
    pub services: Option<ServicesDelivery>,
}

impl DeliveryConfig {
    pub fn from_toml(
        content: &str,
        fallback_name: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let raw: RawDeliveryToml = toml::from_str(content)?;

        let project_name = raw
            .project
            .and_then(|p| p.name)
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| fallback_name.to_string());

        let binaries = raw.binaries.map(|b| BinariesDelivery {
            name: b.name.unwrap_or_else(|| project_name.clone()),
            target: b.target.unwrap_or_else(|| "banca".to_string()),
            platforms: b.platforms.unwrap_or_default(),
            purge_gambi: b.purge_gambi.unwrap_or(false),
            max_stable: b.retention.as_ref().and_then(|r| r.stable).unwrap_or(5),
            max_nightly: b.retention.as_ref().and_then(|r| r.nightly).unwrap_or(10),
        });

        let artifacts = raw.artifacts.map(|a| ArtifactsDelivery {
            target: a.target.unwrap_or_else(|| "cloudflare-r2".to_string()),
            prefix: a
                .prefix
                .unwrap_or_else(|| format!("releases/{}", project_name)),
            patterns: a.patterns.unwrap_or_else(|| vec!["*.tar.gz".to_string()]),
        });

        let mobile = raw.mobile.map(|m| MobileDelivery {
            name: m.name.unwrap_or_else(|| project_name.clone()),
            app_id: m
                .app_id
                .unwrap_or_else(|| format!("org.pink.{}", project_name)),
            target: m.target.unwrap_or_else(|| "pratilera".to_string()),
            retention_limit: m.retention.unwrap_or(5),
        });

        let sites = raw.sites.map(|s| SitesDelivery {
            name: s.name.unwrap_or_else(|| project_name.clone()),
            domain: s.domain,
            dir: s.dir.unwrap_or_else(|| "site".to_string()),
            target: s.target.unwrap_or_else(|| "cloudflare-pages".to_string()),
            manifest_url: s.manifest_url.filter(|u| !u.trim().is_empty()),
        });

        let services = raw.services.map(|s| ServicesDelivery {
            stack: s.stack.unwrap_or_else(|| project_name.clone()),
            node: s.node.unwrap_or_else(|| "obione".to_string()),
            domain: s.domain,
            healthz: s
                .healthz
                .unwrap_or_else(|| "http://127.0.0.1:8080/healthz".to_string()),
            previous_tag: s.previous_tag.unwrap_or_else(|| "previous".to_string()),
        });

        Ok(Self {
            project_name,
            binaries,
            artifacts,
            mobile,
            sites,
            services,
        })
    }

    pub fn load_from_repo_dir(repo_dir: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let gost_delivery = repo_dir.join(".gost").join("delivery.toml");
        let root_delivery = repo_dir.join("delivery.toml");

        let file_path = if gost_delivery.exists() {
            gost_delivery
        } else if root_delivery.exists() {
            root_delivery
        } else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Nenhum delivery.toml encontrado em {:?} (.gost/delivery.toml ou delivery.toml)", repo_dir),
            )
            .into());
        };

        let content = fs::read_to_string(&file_path)?;
        let dir_name = repo_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("app");

        Self::from_toml(&content, dir_name)
    }

    /// Busca `.gost/delivery.toml` (ou fallback `delivery.toml`) diretamente via API REST da Gambi,
    /// sem exigir clone local nem mount de diretório de código-fonte.
    pub fn load_from_gambi(
        forge_url: &str,
        owner: &str,
        app: &str,
        token: Option<&str>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let base = forge_url.trim_end_matches('/');
        let candidates = [
            format!(
                "{}/api/v1/repos/{}/{}/raw/.gost/delivery.toml",
                base, owner, app
            ),
            format!("{}/api/v1/repos/{}/{}/raw/delivery.toml", base, owner, app),
        ];

        let mut last_err = String::new();
        for url in &candidates {
            let mut req = ureq::get(url);
            if let Some(tok) = token.filter(|t| !t.trim().is_empty()) {
                req = req.header("Authorization", &format!("token {}", tok));
            }
            match req.call() {
                Ok(mut resp) if resp.status().as_u16() == 200 => {
                    let body = resp.body_mut().read_to_string()?;
                    return Self::from_toml(&body, app);
                }
                Ok(resp) => {
                    last_err = format!("HTTP {} em {}", resp.status(), url);
                }
                Err(e) => {
                    last_err = format!("{} ({})", e, url);
                }
            }
        }

        Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "Não foi possível obter .gost/delivery.toml de {}/{} na forja '{}': {}",
                owner, app, base, last_err
            ),
        )
        .into())
    }

    /// Retorna um resumo legível das frentes ativas
    pub fn active_deliveries_summary(&self) -> Vec<String> {
        let mut list = Vec::new();
        if let Some(ref b) = self.binaries {
            list.push(format!(
                "binaries (target: {}, platforms: {})",
                b.target,
                b.platforms.len()
            ));
        }
        if let Some(ref a) = self.artifacts {
            list.push(format!(
                "artifacts (target: {}, prefix: {})",
                a.target, a.prefix
            ));
        }
        if let Some(ref m) = self.mobile {
            list.push(format!(
                "mobile (target: {}, app_id: {})",
                m.target, m.app_id
            ));
        }
        if let Some(ref s) = self.sites {
            list.push(format!(
                "sites (target: {}, dir: {}, domain: {:?})",
                s.target, s.dir, s.domain
            ));
        }
        if let Some(ref sv) = self.services {
            list.push(format!("services (stack: {}, node: {})", sv.stack, sv.node));
        }
        list
    }
}
