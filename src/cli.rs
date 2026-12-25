//! Interface de Linha de Comando (CLI) Operacional do Kombinat / kn

use clap::{Args, Parser, Subcommand};
use std::process::ExitCode;

#[derive(Parser, Debug)]
#[command(
    name = "kn",
    author = "Lumen Pink",
    version,
    about = "Kombinat (kn) — Agente Autônomo de Entrega Contínua (CD), Despacho R2 e Deploy SSH"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Exibe status de stacks, saúde e artefatos de staging pendentes
    Status(StatusArgs),

    /// Dispara reconciliação imediata contra o Gossnab
    Sync(SyncArgs),

    /// Executa deploy de stack conteinerizada via SSH nos servidores
    Deploy(DeployArgs),

    /// Reverte uma stack conteinerizada para a versão/tag estável anterior
    Rollback(RollbackArgs),

    /// Operações de publicação de artefatos, APKs, sites e pacotes
    Publish(PublishArgs),

    /// Executa ou inspeciona entregas declaradas no .gost/delivery.toml (local ou remoto via Gambi)
    Delivery(DeliveryArgs),

    /// Curadoria da Banca de uma publicação (receita declarada da Banca + PR na forja; ticket #78)
    Curate(CurateArgs),

    /// Propaga bumps em cascata de versões taggeadas (Cargo, GOST/perfis com assemble e gost-ci)
    Cascade(CascadeArgs),

    /// Busca artefatos compilados nas releases públicas do GitHub e redistribui pros destinos do delivery.toml (Banca/Pratilera)
    Redistribute(RedistributeArgs),
}

#[derive(Args, Debug, Clone)]
pub struct RedistributeArgs {
    /// Repo no GitHub, na forma <dono>/<nome> (ex: lumenpink/lacraia)
    #[arg(long)]
    pub repo: String,

    /// Canal da release: dev (prerelease rolante) ou stable (release da tag)
    #[arg(long, default_value = "dev")]
    pub channel: String,

    /// Versão da release estável (obrigatória no canal stable)
    #[arg(long)]
    pub version: Option<String>,

    /// Diretório do projeto (onde vive .gost/delivery.toml)
    #[arg(long, default_value = ".")]
    pub dir: std::path::PathBuf,

    /// Caminho do livro-razão de entregas (padrão: <dir>/.kombinat-delivered.json)
    #[arg(long)]
    pub ledger: Option<std::path::PathBuf>,

    /// Diretório do repositório da Pratilera (sobrescreve o padrão)
    #[arg(long)]
    pub pratilera_dir: Option<std::path::PathBuf>,
}

#[derive(Args, Debug, Clone)]
pub struct CascadeArgs {
    /// Tipo de cascata: cargo, gost ou ci-image
    #[arg(short, long)]
    pub kind: String,

    /// Nome do pacote/repositório fonte (ex: urupema, gost, gost-profile-kollontai, cccp)
    #[arg(short, long)]
    pub package: String,

    /// Versão taggeada estável (versões -dev/nightly são ignoradas)
    #[arg(short, long)]
    pub version: String,

    /// URL base da forja Gambi
    #[arg(long, env = "GAMBI_URL", default_value = "https://gambi.2lp.in")]
    pub forge: String,

    /// Organização/proprietário na forja
    #[arg(long, env = "GAMBI_OWNER", default_value = "lumen")]
    pub owner: String,

    /// Apenas simula e lista repositórios impactados sem commitar/dar push
    #[arg(long, default_value_t = false)]
    pub dry_run: bool,
}

#[derive(Args, Debug, Clone)]
pub struct DeliveryArgs {
    /// Diretório raiz do repositório local (ignorado quando --app é informado)
    #[arg(default_value = ".")]
    pub dir: std::path::PathBuf,

    /// Nome do aplicativo/repositório na Gambi (busca .gost/delivery.toml e pacotes via API)
    #[arg(short, long)]
    pub app: Option<String>,

    /// URL base da forja Gambi
    #[arg(long, env = "GAMBI_URL", default_value = "https://gambi.2lp.in")]
    pub forge: String,

    /// Organização/proprietário na forja
    #[arg(long, env = "GAMBI_OWNER", default_value = "lumen")]
    pub owner: String,

    /// URL base do Gossnab (senão: GOSSNAB_URL/GOSSNAB_SERVER ou https://gossnab.2lp.in)
    #[arg(long = "gossnab-url", env = "GOSSNAB_URL")]
    pub gossnab_url: Option<String>,

    /// Canal de release (stable ou nightly/dev)
    #[arg(short, long, default_value = "stable")]
    pub channel: String,

    /// Versão SemVer explícita (opcional)
    #[arg(short, long)]
    pub version: Option<String>,

    /// Apenas valida e exibe as entregas ativas sem executar despacho
    #[arg(long, default_value_t = false)]
    pub dry_run: bool,
}

#[derive(Args, Debug, Clone)]
pub struct CurateArgs {
    /// Nome do aplicativo/repositório na Gambi cuja publicação se cura
    #[arg(long)]
    pub app: String,

    /// Canal da publicação (stable ou nightly/dev)
    #[arg(long, default_value = "dev")]
    pub channel: String,

    /// Versão da publicação
    #[arg(long)]
    pub version: String,

    /// URL base da forja Gambi
    #[arg(long, env = "GAMBI_URL", default_value = "https://gambi.2lp.in")]
    pub forge: String,

    /// Organização/proprietário na forja
    #[arg(long, env = "GAMBI_OWNER", default_value = "lumen")]
    pub owner: String,

    /// Diretório base do livro-razão da curadoria
    #[arg(long, default_value = ".")]
    pub dir: std::path::PathBuf,
}

#[derive(Args, Debug, Clone)]
pub struct PublishArgs {
    #[command(subcommand)]
    pub command: PublishCommands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum PublishCommands {
    /// Assina e publica APK na Pratilera com política de retenção
    Apk(PublishApkArgs),

    /// Publica binário na Banca (Cloudflare R2) e atualiza banca.json
    Banca(PublishBancaArgs),

    /// Publica artefato genérico no Cloudflare R2
    Artifact(PublishArtifactArgs),

    /// Publica site estático no Cloudflare Pages
    Site(PublishSiteArgs),

    /// Publica a crate dev no registro Cargo da Gambi, sob despacho do Gossnab (só o SHA aprovado)
    Crate(PublishCrateArgs),

    /// Remove uma entrada órfã do índice da Pratilera (kombinat#69)
    RemovePratilera(RemovePratileraArgs),
}

#[derive(Args, Debug, Clone)]
pub struct RemovePratileraArgs {
    /// Nome do pacote (packageName) a remover do índice
    #[arg(long)]
    pub package: String,
}

#[derive(Args, Debug, Clone)]
pub struct PublishCrateArgs {
    /// Repo na forja, na forma <dono>/<nome>
    #[arg(long)]
    pub repo: String,

    /// SHA exato aprovado pelos checks e indicado no despacho do Gossnab
    #[arg(long)]
    pub sha: String,

    /// URL base da forja Gambi (clone do repo)
    #[arg(long, env = "GAMBI_URL", default_value = "https://gambi.2lp.in")]
    pub forge: String,

    /// URL base do Gossnab (conferência do despacho); padrão: resolução padrão do cliente
    #[arg(long)]
    pub gossnab_url: Option<String>,
}

#[derive(Args, Debug, Clone)]
pub struct PublishSiteArgs {
    /// Nome/slug do projeto no Cloudflare Pages
    pub app: String,

    /// Diretório contendo os assets estáticos compilados (ex: dist, site, book)
    pub dir: std::path::PathBuf,

    /// Branch de implantação
    #[arg(short, long, default_value = "main")]
    pub branch: String,
}

#[derive(Args, Debug, Clone)]
pub struct PublishArtifactArgs {
    /// Caminho do arquivo a ser publicado
    pub file: std::path::PathBuf,

    /// Nome do aplicativo/projeto
    #[arg(short, long)]
    pub app: String,

    /// Versão SemVer do artefato
    #[arg(short, long)]
    pub version: String,

    /// Canal de publicação (stable ou nightly/dev)
    #[arg(short, long, default_value = "stable")]
    pub channel: String,

    /// Prefixo de destino no bucket R2 (padrão: artifacts)
    #[arg(long, default_value = "artifacts")]
    pub target_prefix: String,

    /// Força sobrescrita mesmo em canal estável
    #[arg(long, default_value_t = false)]
    pub force: bool,
}

#[derive(Args, Debug, Clone)]
pub struct PublishBancaArgs {
    /// Caminho do arquivo binário compilado
    pub file: std::path::PathBuf,

    /// Nome do aplicativo/pacote
    #[arg(short, long)]
    pub app: String,

    /// Versão SemVer do binário
    #[arg(short, long)]
    pub version: String,

    /// Canal de publicação (stable ou nightly/dev)
    #[arg(short, long, default_value = "stable")]
    pub channel: String,

    /// Plataforma alvo
    #[arg(short, long, default_value = "x86_64-unknown-linux-gnu")]
    pub platform: String,

    /// Executa purga do pacote na Gambi após espelhamento
    #[arg(long, default_value_t = true)]
    pub purge_gambi: bool,

    /// URL base da forja Gambi (usada na purga do pacote de staging)
    #[arg(long, env = "GAMBI_URL", default_value = "https://gambi.2lp.in")]
    pub forge: String,

    /// Proprietário/organização na forja
    #[arg(long, env = "GAMBI_OWNER", default_value = "lumen")]
    pub owner: String,
}

#[derive(Args, Debug, Clone)]
pub struct PublishApkArgs {
    /// Caminho do arquivo APK (assinado ou não assinado)
    pub apk: std::path::PathBuf,

    /// Nome/identificador do aplicativo móvel
    #[arg(short, long)]
    pub app: String,

    /// Versão SemVer
    #[arg(short, long)]
    pub version: String,

    /// Canal de release (stable ou nightly/dev)
    #[arg(short, long, default_value = "stable")]
    pub channel: String,

    /// Diretório de destino do repositório da Pratilera
    #[arg(long)]
    pub repo_dir: Option<std::path::PathBuf>,

    /// Caminho para a keystore de assinatura
    #[arg(long)]
    pub keystore: Option<std::path::PathBuf>,

    /// Limite de versões retidas (descarte automático de antigas)
    #[arg(long, default_value_t = 5)]
    pub retention: usize,
}

#[derive(Args, Debug, Clone, Default)]
pub struct StatusArgs {
    /// Formata saída como JSON estruturado
    #[arg(long, default_value_t = false)]
    pub json: bool,

    /// URL base do Gossnab (senão: GOSSNAB_URL/GOSSNAB_SERVER ou https://gossnab.2lp.in)
    #[arg(long = "gossnab-url", env = "GOSSNAB_URL")]
    pub gossnab_url: Option<String>,
}

#[derive(Args, Debug, Clone, Default)]
pub struct SyncArgs {
    /// URL base do Gossnab (senão: GOSSNAB_URL/GOSSNAB_SERVER ou https://gossnab.2lp.in)
    #[arg(long = "gossnab-url", env = "GOSSNAB_URL")]
    pub gossnab_url: Option<String>,
}

/// Formata o relatório de status a partir dos artefatos pendentes **reais**
/// retornados pelo Gossnab — nenhuma contagem presumida (ticket #54).
pub fn format_status_report(
    artifacts: &[crate::contracts::gossnab::StagingArtifact],
    json: bool,
) -> String {
    if json {
        let items: Vec<String> = artifacts
            .iter()
            .map(|a| serde_json::to_string(a).unwrap_or_default())
            .collect();
        format!(
            "{{\"status\":\"ok\",\"pending_artifacts\":{},\"artifacts\":[{}]}}",
            artifacts.len(),
            items.join(",")
        )
    } else {
        let mut out = String::from("★ [KOMBINAT] Status (via Gossnab):");
        out.push_str(&format!("\n  Artefatos Pendentes: {}", artifacts.len()));
        for a in artifacts {
            out.push_str(&format!(
                "\n    • {} @ {} ({})",
                a.app, a.version, a.channel
            ));
        }
        out
    }
}

#[derive(Args, Debug, Clone)]
pub struct DeployArgs {
    /// Nome/slug da stack (ex: gambi, matraca, fuxico)
    pub stack: String,

    /// Servidor/nó alvo (ex: obione, obizero, obitwo)
    #[arg(short, long)]
    pub node: Option<String>,

    /// Tag da imagem para implantação
    #[arg(long, default_value = "latest")]
    pub tag: String,

    /// Tag anterior para restauração caso a probe falhe
    #[arg(long, default_value = "previous")]
    pub previous_tag: String,

    /// Canal de release (stable ou dev)
    #[arg(short, long)]
    pub channel: Option<String>,
}

#[derive(Args, Debug, Clone)]
pub struct RollbackArgs {
    /// Nome/slug da stack
    pub stack: String,

    /// Servidor/nó alvo
    #[arg(short, long)]
    pub node: Option<String>,

    /// Tag anterior para reversão explícita
    #[arg(short, long)]
    pub tag: Option<String>,
}

pub async fn run() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Status(args)) => {
            let url = crate::gossnab::resolve_gossnab_url(args.gossnab_url.as_deref());
            let client = crate::gossnab::GossnabClient::new(url);
            let artifacts = client.fetch_pending_artifacts().map_err(|e| {
                format!(
                    "Gossnab indisponível para status em '{}': {}",
                    client.base_url(),
                    e
                )
            })?;
            println!("{}", format_status_report(&artifacts, args.json));
        }
        Some(Commands::Sync(args)) => {
            let url = crate::gossnab::resolve_gossnab_url(args.gossnab_url.as_deref());
            let client = crate::gossnab::GossnabClient::new(url);
            let report = client.trigger_reconcile().map_err(|e| {
                format!(
                    "Gossnab indisponível para sync em '{}': {}",
                    client.base_url(),
                    e
                )
            })?;
            let artifacts = client.fetch_pending_artifacts().map_err(|e| {
                format!(
                    "Gossnab indisponível para sync em '{}': {}",
                    client.base_url(),
                    e
                )
            })?;
            println!("★ [KOMBINAT] Reconciliação com o Gossnab executada:");
            println!("  Pacotes varridos: {}", report.packages_scanned);
            println!("  Despachos enfileirados: {}", report.dispatches_enqueued);
            for err in &report.errors {
                println!("  ⚠ Erro de reconciliação: {}", err);
            }
            println!("  Artefatos Pendentes: {}", artifacts.len());
            println!("✓ Sincronia concluída.");
        }
        Some(Commands::Deploy(args)) => {
            let target_node = args.node.unwrap_or_else(|| "obione".to_string());
            println!(
                "★ [KOMBINAT] Disparando deploy de '{}' em {} (tag: {}, canal: {})...",
                args.stack,
                target_node,
                args.tag,
                args.channel.as_deref().unwrap_or("stable")
            );
            let config = crate::cd::ssh_deploy::SshDeployConfig::from_env(&target_node);
            let outcome = crate::cd::ssh_deploy::execute_stack_deploy(
                &args.stack,
                &args.tag,
                &args.previous_tag,
                &config,
                |url| crate::cd::ssh_deploy::check_stack_health(&config, &args.stack, url),
            )?;
            match outcome {
                crate::cd::ssh_deploy::DeployOutcome::Success => {
                    println!("✓ Deploy de '{}' concluído com sucesso.", args.stack);
                }
                crate::cd::ssh_deploy::DeployOutcome::RolledBack { reason } => {
                    println!(
                        "⚠ Probe de saúde falhou ({}). Rollback executado com sucesso.",
                        reason
                    );
                }
            }
        }
        Some(Commands::Rollback(args)) => {
            let prev_tag = args.tag.unwrap_or_else(|| "previous".to_string());
            let node = args.node.unwrap_or_else(|| "obione".to_string());
            println!(
                "★ [KOMBINAT] Revertendo stack '{}' no nó {} para '{}'...",
                args.stack, node, prev_tag
            );
            let config = crate::cd::ssh_deploy::SshDeployConfig::from_env(&node);
            crate::cd::ssh_deploy::execute_stack_rollback(&args.stack, &prev_tag, &config)?;
            println!("✓ Reversão concluída.");
        }
        Some(Commands::Publish(PublishArgs {
            command: PublishCommands::Apk(args),
        })) => {
            println!(
                "★ [KOMBINAT] Processando publicação de APK '{}-{}'...",
                args.app, args.version
            );
            let keystore_path = args
                .keystore
                .unwrap_or_else(|| std::path::PathBuf::from("/etc/gossnab/keys/release.keystore"));
            let sig_config = crate::cd::pratilera::ApkSignatureConfig {
                keystore_path,
                key_alias: "production".to_string(),
                keystore_password: None,
                simulated: false,
            };

            let signed = crate::cd::pratilera::sign_apk(&args.apk, &sig_config)?;
            println!("  [1/3] Assinatura v2/v3 concluída: {:?}", signed);

            let repo_dir = args
                .repo_dir
                .unwrap_or_else(|| std::path::PathBuf::from("/var/www/pratilera/repo"));
            let pratilera_config = crate::cd::pratilera::PratileraConfig {
                repo_dir: repo_dir.clone(),
                retention_limit: args.retention,
            };

            let report = crate::cd::pratilera::publish_apk(
                &signed,
                &args.app,
                &args.version,
                &args.channel,
                &pratilera_config,
            )?;
            println!(
                "  [2/3] Upload e indexação concluídos: {:?}",
                report.destination
            );

            let purged = crate::cd::pratilera::apply_pratilera_retention(
                &repo_dir,
                &args.app,
                args.retention,
            )?;
            println!(
                "  [3/3] Retenção aplicada ({} versões legadas expurgadas).",
                purged.len()
            );
            println!("✓ Publicação na Pratilera finalizada.");
        }
        Some(Commands::Publish(PublishArgs {
            command: PublishCommands::RemovePratilera(args),
        })) => {
            println!(
                "★ [KOMBINAT] Removendo '{}' do índice da Pratilera...",
                args.package
            );
            let r2_cfg = crate::cd::banca::BancaConfig::from_env();
            let sig_cfg = crate::cd::pratilera::ApkSignatureConfig::default();
            crate::cd::pratilera::remove_package_from_pratilera_index(
                &args.package,
                &r2_cfg,
                &sig_cfg,
            )?;
            println!(
                "✓ '{}' fora do índice: pratilera/index-v1.{{json,jar}} regravados no R2.",
                args.package
            );
        }
        Some(Commands::Publish(PublishArgs {
            command: PublishCommands::Banca(args),
        })) => {
            println!(
                "★ [KOMBINAT] Publicando binário '{}-{}' na Banca (R2)...",
                args.app, args.version
            );
            let filename = args
                .file
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let key = crate::cd::banca::build_banca_object_key(&args.app, &args.channel, &filename);
            println!("  [1/4] Destino R2: {}", key);

            let cfg = crate::cd::banca::BancaConfig::from_env();
            let mut store = crate::cd::banca::R2BancaStore::new(&cfg);
            let gambi_token = std::env::var("GAMBI_2LP_IN_TOKEN")
                .or_else(|_| std::env::var("GAMBI_TOKEN"))
                .or_else(|_| std::env::var("FORGEJO_TOKEN"))
                .unwrap_or_default();
            let purge_forge = args.forge.clone();
            let purge_owner = args.owner.clone();
            let purge_app = args.app.clone();
            let purge_version = args.version.clone();
            let purge_filename = filename.clone();
            let purge_fn = move || -> Result<bool, Box<dyn std::error::Error>> {
                if gambi_token.is_empty() {
                    return Ok(false);
                }
                crate::cd::banca::purge_gambi_staging(
                    &purge_forge,
                    &purge_owner,
                    &purge_app,
                    &purge_version,
                    &purge_filename,
                    &gambi_token,
                )
            };
            let purge_ref: Option<&dyn Fn() -> Result<bool, Box<dyn std::error::Error>>> =
                if args.purge_gambi {
                    Some(&purge_fn)
                } else {
                    None
                };

            // Cada linha de etapa só é impressa pelo callback BancaStep,
            // disparado depois que a operação correspondente termina (#54).
            let report = crate::cd::banca::publish_binary_to_banca(
                &mut store,
                &args.file,
                &args.app,
                &args.version,
                &args.channel,
                &args.platform,
                &cfg,
                purge_ref,
                &mut |step| match step {
                    crate::cd::banca::BancaStep::Uploaded { sha256, .. } => {
                        println!(
                            "  [2/4] Upload do objeto e integridade SHA-256 {}: OK",
                            sha256
                        );
                    }
                    crate::cd::banca::BancaStep::ManifestSynced { purged_objects } => {
                        println!(
                            "  [3/4] Sincronização do catálogo 'banca.json' e retenção estrita ({} objeto(s) excedente(s) removido(s)): OK",
                            purged_objects
                        );
                    }
                    crate::cd::banca::BancaStep::GambiPurged => {
                        println!("  [4/4] Purga do pacote efêmero na Gambi: OK");
                    }
                    crate::cd::banca::BancaStep::GambiPurgeSkipped => {
                        println!(
                            "  [4/4] Purga do pacote efêmero na Gambi pulada: token da Gambi ausente"
                        );
                    }
                },
            )?;
            println!(
                "✓ Publicação na Banca concluída: {} ({} bytes, SHA-256 {}).",
                report.object_key, report.size_bytes, report.sha256
            );
        }
        Some(Commands::Publish(PublishArgs {
            command: PublishCommands::Artifact(args),
        })) => {
            println!(
                "★ [KOMBINAT] Publicando artefato genérico '{}-{}' no R2...",
                args.app, args.version
            );
            let config = crate::cd::artifacts::ArtifactConfig {
                target_prefix: args.target_prefix,
                public_base_url: "https://artifacts.2lp.in".to_string(),
                force: args.force,
            };
            let report = crate::cd::artifacts::publish_artifact(
                &args.file,
                &args.app,
                &args.version,
                &args.channel,
                &config,
            )?;
            println!("  [1/3] Chave do objeto: {}", report.object_key);
            println!("  [2/3] Integridade SHA-256: {}", report.sha256);
            println!("  [3/3] URL canônica: {}", report.public_url);
            println!("✓ Publicação de artefato finalizada com sucesso.");
        }
        Some(Commands::Publish(PublishArgs {
            command: PublishCommands::Site(args),
        })) => {
            println!(
                "★ [KOMBINAT] Despachando site estático '{}' para Cloudflare Pages...",
                args.app
            );
            let config = crate::cd::pages::CloudflarePagesConfig::from_env();
            let report =
                crate::cd::pages::publish_pages_site(&args.app, &args.dir, &args.branch, &config)?;
            println!(
                "  [1/2] Total de assets despachados: {} ({} bytes)",
                report.files_count, report.total_bytes
            );
            println!("  [2/2] Implantação ativa: {}", report.url);
            println!("✓ Publicação de site no Cloudflare Pages concluída.");
        }
        Some(Commands::Publish(PublishArgs {
            command: PublishCommands::Crate(args),
        })) => {
            println!(
                "★ [KOMBINAT] Publicando crate dev de '{}' @ {} no registro Cargo da Gambi (sob despacho do Gossnab)...",
                args.repo, args.sha
            );
            let (owner, name) = crate::cd::crate_publish::parse_repo_full_name(&args.repo)
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;

            // 1/3 — a guarda: sem despacho vivo do Gossnab, sem publish.
            // Conferência autenticada (ticket #73): cliente do Gossnab
            // com o token de serviço, como nas demais chamadas.
            let gossnab_url = crate::gossnab::resolve_gossnab_url(args.gossnab_url.as_deref());
            let gossnab_client = crate::gossnab::GossnabClient::new(gossnab_url)
                .with_token(std::env::var("GOSSNAB_TOKEN").ok());
            let dispatches = gossnab_client
                .fetch_publish_dispatches(&name)
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            println!(
                "  [1/3] Despacho publish-dev conferido no Gossnab ({} registro(s) do repo)",
                dispatches.len()
            );

            let gambi_token = std::env::var("GAMBI_2LP_IN_TOKEN")
                .or_else(|_| std::env::var("GAMBI_TOKEN"))
                .or_else(|_| std::env::var("FORGEJO_TOKEN"))
                .unwrap_or_default();
            let clone_url =
                crate::cd::crate_publish::build_clone_url(&args.forge, &owner, &name, &gambi_token);
            let work_root = std::env::temp_dir().join("kombinat-crate-publish");
            let req = crate::cd::crate_publish::CratePublishRequest {
                repo_full_name: args.repo.clone(),
                sha: args.sha.clone(),
                clone_url,
                work_root,
            };
            let report = crate::cd::crate_publish::publish_dev_crate(
                &req,
                &dispatches,
                &crate::cd::crate_publish::cargo_publish_runner,
            )
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            println!(
                "  [2/3] Checkout exato do SHA {} e cargo publish --no-verify executados",
                report.sha
            );
            println!(
                "  [3/3] Pacote {} {} publicado no registro Cargo da Gambi (gambi)",
                report.package, report.version
            );
            println!(
                "✓ Publish da dev concluído: {} @ {} → {} {} (registro gambi).",
                report.repo_full_name, report.sha, report.package, report.version
            );
        }
        Some(Commands::Delivery(args)) => {
            let gambi_token = std::env::var("GAMBI_2LP_IN_TOKEN")
                .or_else(|_| std::env::var("FORGEJO_TOKEN"))
                .unwrap_or_default();
            let config = if let Some(ref app_name) = args.app {
                crate::cd::delivery::DeliveryConfig::load_from_gambi(
                    &args.forge,
                    &args.owner,
                    app_name,
                    if gambi_token.is_empty() {
                        None
                    } else {
                        Some(gambi_token.as_str())
                    },
                )?
            } else {
                crate::cd::delivery::DeliveryConfig::load_from_repo_dir(&args.dir)?
            };
            let active = config.active_deliveries_summary();
            println!(
                "★ [KOMBINAT] Processando delivery.toml para '{}' (canal: {}, modo: {})...",
                config.project_name,
                args.channel,
                if args.app.is_some() {
                    "remoto/gambi"
                } else {
                    "local"
                }
            );
            println!("  Frentes ativas detectadas ({}):", active.len());
            for f in &active {
                println!("    • {}", f);
            }

            if args.dry_run {
                println!("✓ [DRY-RUN] Validação do delivery.toml concluída.");
                return Ok(ExitCode::SUCCESS);
            }

            // Valores reais da execução para o evento de deployment (#53):
            // só viram `true`/nó listado o que a frente correspondente
            // de fato executou nesta corrida.
            let mut staging_purged = false;
            let mut nodes_updated: Vec<String> = Vec::new();
            // A curadoria da Banca (#78) encadeia ao fim da delivery
            // que publicou binário ou APK pro catálogo.
            let mut published_for_catalog = false;

            if let Some(ref b) = config.binaries
                && let Some(ref app_name) = args.app
            {
                let version = args.version.as_deref().unwrap_or("nightly");
                let r2_cfg = crate::cd::banca::BancaConfig::from_env();
                let max_allowed = if args.channel == "stable" {
                    b.max_stable
                } else {
                    b.max_nightly
                };
                match crate::cd::banca::deliver_binaries_from_gambi(
                    &args.forge,
                    &args.owner,
                    app_name,
                    version,
                    &args.channel,
                    b.purge_gambi,
                    max_allowed,
                    &gambi_token,
                    &r2_cfg,
                ) {
                    Ok(count) => {
                        if count > 0 {
                            published_for_catalog = true;
                        }
                        if b.purge_gambi {
                            staging_purged = true;
                        }
                        println!(
                            "  ✓ Banca R2: {} binário(s) de '{}' @ '{}' publicados e downloads/catalog.json atualizado.",
                            count, app_name, version
                        );
                    }
                    Err(e) => {
                        return Err(format!(
                            "Falha na entrega [binaries] para '{}' no R2: {}",
                            app_name, e
                        )
                        .into());
                    }
                }
            }

            if let Some(ref m) = config.mobile
                && let Some(ref app_name) = args.app
            {
                let version = args.version.as_deref().unwrap_or("nightly");
                let r2_cfg = crate::cd::banca::BancaConfig::from_env();
                let sig_cfg = crate::cd::pratilera::ApkSignatureConfig::default();
                match crate::cd::pratilera::deliver_mobile_from_gambi(
                    &args.forge,
                    &args.owner,
                    app_name,
                    version,
                    &m.app_id,
                    &gambi_token,
                    &r2_cfg,
                    &sig_cfg,
                ) {
                    Ok(apk_file) => {
                        published_for_catalog = true;
                        println!(
                            "  ✓ Pratilera R2: APK assinado '{}' de '{}' @ '{}' publicado e pratilera/index-v1.{{json,jar}} atualizado.",
                            apk_file, app_name, version
                        );
                    }
                    Err(e) => {
                        return Err(format!(
                            "Falha na entrega [mobile] para '{}' na Pratilera: {}",
                            app_name, e
                        )
                        .into());
                    }
                }
            }

            let mut pending_staging_purge: Option<(
                crate::cd::staging::StagingPackageDownloader,
                String,
            )> = None;

            if let Some(ref s) = config.sites {
                let pages_cfg = crate::cd::pages::CloudflarePagesConfig::from_env();
                if let (Some(manifest_url), Some(app_name)) = (&s.manifest_url, &args.app) {
                    // Frente de sites do manifesto ci_ready (ticket
                    // #77): guarda de despacho cd no Gossnab antes
                    // de qualquer byte — sem despacho correspondente
                    // ao SHA do manifesto, sem delivery.
                    let gossnab_url =
                        crate::gossnab::resolve_gossnab_url(args.gossnab_url.as_deref());
                    let gossnab_client = crate::gossnab::GossnabClient::new(gossnab_url)
                        .with_token(std::env::var("GOSSNAB_TOKEN").ok());
                    let manifest_body =
                        crate::cd::site_bundle::fetch_ci_ready_manifest(manifest_url)
                            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                    let manifest = crate::cd::site_bundle::parse_ci_ready_manifest(&manifest_body)
                        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                    let dispatches = gossnab_client
                        .fetch_cd_dispatches(app_name)
                        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                    if !crate::cd::site_bundle::cd_dispatch_authorizes(
                        &dispatches,
                        app_name,
                        &manifest.sha,
                    ) {
                        return Err(format!(
                            "ERR_SITE_DELIVERY_NO_DISPATCH: nenhum despacho cd vivo do Gossnab para {} @ {} — sem despacho, sem delivery",
                            app_name, manifest.sha
                        )
                        .into());
                    }
                    // Download em streaming pra ficheiro temporário
                    // (§22): bundle real passa dos 10 MiB do limite
                    // implícito do cliente HTTP — nada de bundle
                    // inteiro em RAM.
                    let tmp = tempfile::tempdir()?;
                    let bundle_file = tmp.path().join("bundle.download");
                    crate::cd::site_bundle::download_bundle(&manifest.site.location, &bundle_file)
                        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                    let site_name = s.name.clone();
                    let rep = crate::cd::site_bundle::dispatch_site_bundle_file(
                        &bundle_file,
                        &manifest,
                        tmp.path(),
                        &|layout| match &layout.worker {
                            Some(worker) => crate::cd::pages::publish_worker_site(
                                &site_name,
                                &layout.assets_dir,
                                &worker.to_script(),
                                &pages_cfg,
                            )
                            .map_err(|e| e.to_string()),
                            None => crate::cd::pages::publish_pages_site(
                                &site_name,
                                &layout.assets_dir,
                                "main",
                                &pages_cfg,
                            )
                            .map_err(|e| e.to_string()),
                        },
                    )
                    .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                    println!(
                        "  ✓ Site '{}' publicado do manifesto ci_ready @ {} ({} arquivos): {}",
                        s.name,
                        &manifest.sha[..12],
                        rep.files_count,
                        rep.url
                    );
                } else if let Some(ref app_name) = args.app {
                    let version = args.version.as_deref().unwrap_or("nightly");
                    let bundle_name = format!(
                        "{}.tar.gz",
                        s.dir
                            .trim_matches('/')
                            .split('/')
                            .next_back()
                            .unwrap_or("site")
                    );
                    let downloader = crate::cd::staging::StagingPackageDownloader::new(
                        &args.forge,
                        &gambi_token,
                        &args.owner,
                        app_name,
                        version,
                    );
                    let tmp = tempfile::tempdir()?;
                    let rep = crate::cd::staging::dispatch_staged_site(
                        &downloader,
                        &bundle_name,
                        tmp.path(),
                        &s.name,
                        "main",
                        &pages_cfg,
                    )
                    .map_err(|e| {
                        format!(
                            "Site '{}' indisponível no pacote '{}': {}",
                            s.name, bundle_name, e
                        )
                    })?;
                    println!(
                        "  ✓ Site '{}' publicado via Generic Packages ({} arquivos): {}",
                        s.name, rep.files_count, rep.url
                    );
                    pending_staging_purge = Some((downloader, bundle_name));
                } else {
                    let site_dir = args.dir.join(&s.dir);
                    if site_dir.exists() {
                        let rep = crate::cd::pages::publish_pages_site(
                            &s.name, &site_dir, "main", &pages_cfg,
                        )?;
                        println!("  ✓ Site publicado com sucesso: {}", rep.url);
                    } else {
                        return Err(
                            format!("Diretório de site '{:?}' não encontrado.", site_dir).into(),
                        );
                    }
                }
            }

            if let Some(ref sv) = config.services {
                let ssh_cfg = crate::cd::ssh_deploy::SshDeployConfig::from_env(&sv.node);
                let tag = args.version.clone().unwrap_or_else(|| "latest".to_string());
                let outcome = crate::cd::ssh_deploy::execute_stack_deploy(
                    &sv.stack,
                    &tag,
                    &sv.previous_tag,
                    &ssh_cfg,
                    |_url| {
                        crate::cd::ssh_deploy::check_stack_health(&ssh_cfg, &sv.stack, &sv.healthz)
                    },
                )?;
                match outcome {
                    crate::cd::ssh_deploy::DeployOutcome::Success => {
                        nodes_updated.push(sv.node.clone());
                        println!("  ✓ Stack '{}' implantada em {}", sv.stack, sv.node);
                    }
                    crate::cd::ssh_deploy::DeployOutcome::RolledBack { reason } => {
                        return Err(format!(
                            "Stack '{}' falhou e foi revertida: {}",
                            sv.stack, reason
                        )
                        .into());
                    }
                }
            }

            if let Some((dl, fname)) = pending_staging_purge {
                crate::cd::staging::purge_staged_artifact(&dl, &fname);
                staging_purged = true;
            }

            // Curadoria da Banca encadeada (ticket #78): a delivery
            // que publicou pro catálogo corre a receita declarada da
            // Banca e integra por PR na forja. Falha é erro visível
            // e saída não-zero — nunca curadoria falhada em silêncio.
            if published_for_catalog && let Some(ref app_name) = args.app {
                let version = args.version.as_deref().unwrap_or("nightly");
                let ledger_path = std::env::var("KOMBINAT_CURATION_LEDGER")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|_| args.dir.join(".kombinat-curation.json"));
                let mut ledger = crate::cd::curation::CurationLedger::load(&ledger_path)
                    .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                let assets = crate::cd::curation::collect_curation_assets(
                    &args.forge,
                    &args.owner,
                    app_name,
                    version,
                    &gambi_token,
                )
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                let req = crate::cd::curation::CurationRequest {
                    app: app_name.clone(),
                    channel: args.channel.clone(),
                    version: version.to_string(),
                    commit: String::new(),
                    assets,
                };
                let forge_url = args.forge.clone();
                let owner = args.owner.clone();
                let token = gambi_token.clone();
                let outcome = crate::cd::curation::run_curation(&req, &mut ledger, &|r| {
                    crate::cd::curation::execute_curation_on_forge(&forge_url, &owner, &token, r)
                })
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                match outcome {
                    crate::cd::curation::CurationOutcome::Integrated { pr } => println!(
                        "  ✓ Curadoria da Banca: catálogo de '{}' @ '{}' integrado pelo PR #{}.",
                        app_name, version, pr
                    ),
                    crate::cd::curation::CurationOutcome::NoChanges => println!(
                        "  ✓ Curadoria da Banca: '{}' @ '{}' sem diff de catálogo — nada a integrar.",
                        app_name, version
                    ),
                    crate::cd::curation::CurationOutcome::PrOpened { pr } => println!(
                        "  ⚠ Curadoria da Banca: PR #{} aberto na forja aguardando verde/merge — estado visível, sem merge no escuro.",
                        pr
                    ),
                    crate::cd::curation::CurationOutcome::Skipped => println!(
                        "  ✓ Curadoria da Banca: '{}' @ '{}' já curada (livro-razão) — skip idempotente.",
                        app_name, version
                    ),
                }
            }

            // Fim da entrega remota: notifica o Gossnab no contrato
            // canônico (#53). Sem esse evento, o artefato fica pendente
            // em pending-cd na SSOT dele para sempre. Falha aqui é erro
            // visível e saída não-zero — a entrega já feita não é
            // revertida, mas também não é fingida como registrada.
            if let Some(ref app_name) = args.app {
                let version = args.version.as_deref().unwrap_or("nightly");
                let gossnab_url = crate::gossnab::resolve_gossnab_url(args.gossnab_url.as_deref());
                let client = crate::gossnab::GossnabClient::new(gossnab_url)
                    .with_token(std::env::var("GOSSNAB_TOKEN").ok());
                match crate::cd::dispatch::notify_delivery_completed(
                    &client,
                    app_name,
                    version,
                    &args.channel,
                    staging_purged,
                    nodes_updated,
                ) {
                    Ok(events) => {
                        for event in &events {
                            println!(
                                "  ✓ Gossnab notificado: deployment de '{}' @ '{}' registrado (artefato {} fora de pending-cd).",
                                event.app, event.version, event.artifact_id
                            );
                        }
                    }
                    Err(e) => {
                        println!(
                            "  ✗ Falha ao notificar o Gossnab sobre a entrega de '{}' @ '{}': {}",
                            app_name, version, e
                        );
                        return Err(format!(
                            "Entrega de '{}' concluída, mas o Gossnab não foi notificado: {}",
                            app_name, e
                        )
                        .into());
                    }
                }
            }

            println!("✓ Orquestração de entrega concluída.");
        }
        Some(Commands::Curate(args)) => {
            let gambi_token = std::env::var("GAMBI_2LP_IN_TOKEN")
                .or_else(|_| std::env::var("GAMBI_TOKEN"))
                .or_else(|_| std::env::var("FORGEJO_TOKEN"))
                .unwrap_or_default();
            let ledger_path = std::env::var("KOMBINAT_CURATION_LEDGER")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|_| args.dir.join(".kombinat-curation.json"));
            let mut ledger = crate::cd::curation::CurationLedger::load(&ledger_path)
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            let assets = crate::cd::curation::collect_curation_assets(
                &args.forge,
                &args.owner,
                &args.app,
                &args.version,
                &gambi_token,
            )
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            let req = crate::cd::curation::CurationRequest {
                app: args.app.clone(),
                channel: args.channel.clone(),
                version: args.version.clone(),
                commit: String::new(),
                assets,
            };
            let outcome = crate::cd::curation::run_curation(&req, &mut ledger, &|r| {
                crate::cd::curation::execute_curation_on_forge(
                    &args.forge,
                    &args.owner,
                    &gambi_token,
                    r,
                )
            })
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            println!(
                "★ [KOMBINAT] Curadoria de '{}' @ '{}' ({}): {:?}",
                args.app, args.version, args.channel, outcome
            );
            return Ok(ExitCode::SUCCESS);
        }

        Some(Commands::Cascade(args)) => {
            let gambi_token = std::env::var("GAMBI_2LP_IN_TOKEN")
                .or_else(|_| std::env::var("FORGEJO_TOKEN"))
                .unwrap_or_default();
            let kind = crate::cd::cascade::CascadeKind::parse(&args.kind)?;
            crate::cd::cascade::execute_cascade(
                kind,
                &args.package,
                &args.version,
                &args.forge,
                &args.owner,
                &gambi_token,
                args.dry_run,
            )?;
        }
        Some(Commands::Redistribute(args)) => {
            println!(
                "★ [KOMBINAT] Redistribuindo artefatos da release ({}) de '{}' pros destinos de casa...",
                args.channel, args.repo
            );
            let (gh_owner, gh_repo) = crate::cd::crate_publish::parse_repo_full_name(&args.repo)
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            let config = crate::cd::delivery::DeliveryConfig::load_from_repo_dir(&args.dir)?;

            let releases = crate::cd::github_artifacts::fetch_releases(&gh_owner, &gh_repo)
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            let release = crate::cd::github_artifacts::select_release(
                &releases,
                &args.channel,
                args.version.as_deref(),
            )
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?
            .clone();
            println!(
                "  [1/3] Release selecionada: {} ({} artefato(s))",
                release.tag_name,
                release.assets.len()
            );

            let ledger_path = args
                .ledger
                .clone()
                .unwrap_or_else(|| args.dir.join(".kombinat-delivered.json"));
            let mut ledger = crate::cd::github_artifacts::DeliveredLedger::load(&ledger_path)
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;

            let scratch =
                tempfile::tempdir().map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            let banca_cfg = crate::cd::banca::BancaConfig::from_env();
            let mut r2_store = crate::cd::banca::R2BancaStore::new(&banca_cfg);
            let mut sink = crate::cd::github_artifacts::BancaSink {
                store: &mut r2_store,
                cfg: &banca_cfg,
            };
            let pratilera_cfg = config.mobile.as_ref().map(|m| {
                let mut c = crate::cd::pratilera::PratileraConfig {
                    retention_limit: m.retention_limit,
                    ..Default::default()
                };
                if let Some(d) = &args.pratilera_dir {
                    c.repo_dir = d.clone();
                }
                c
            });

            let report = crate::cd::github_artifacts::redistribute(
                &config,
                &release,
                &args.channel,
                args.version.as_deref(),
                &mut ledger,
                &crate::cd::github_artifacts::download_asset,
                if config.binaries.is_some() {
                    Some(&mut sink)
                } else {
                    None
                },
                pratilera_cfg.as_ref(),
                scratch.path(),
            )
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            ledger
                .save(&ledger_path)
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            println!(
                "  [2/3] Entregues agora: {}; já entregues antes: {}",
                report.delivered.len(),
                report.skipped_already_delivered.len()
            );
            for name in &report.delivered {
                println!("    ✓ {}", name);
            }
            for name in &report.skipped_already_delivered {
                println!(
                    "    ↷ {} (versão + SHA já constam do livro de entregas)",
                    name
                );
            }
            println!(
                "  [3/3] Livro de entregas atualizado em {}",
                ledger_path.display()
            );
            println!(
                "✓ Redistribuição concluída: release {} de {}.",
                report.release_tag, args.repo
            );
        }
        None => {
            use clap::CommandFactory;
            let _ = Cli::command().print_help();
            println!();
        }
    }

    Ok(ExitCode::SUCCESS)
}
