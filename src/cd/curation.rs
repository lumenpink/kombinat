//! Curadoria da Banca pós-Forgejo Actions (Ticket #78, contrato
//! em `docs/cd-orchestrator.md` §21).
//!
//! O Kombinat encadeia a curadoria ao fim da delivery que
//! publicou binário/APK de um app: monta o payload da publicação,
//! corre a receita declarada da própria Banca
//! (`scripts/banca_pipeline.py`) num checkout de `lumen/banca` e
//! integra o resultado por branch + PR + merge via API — nunca
//! push direto na main. Idempotência por livro-razão
//! (app, canal, versão); falha é erro nomeado `ERR_CURATION_*`,
//! nunca silêncio.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cd::cascade::{BumpForge, BumpOutcome, await_ci_and_merge};

/// Um asset da publicação, como a receita da Banca o consome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurationAsset {
    pub filename: String,
    pub sha256: String,
    pub size: Option<u64>,
}

/// Pedido de curadoria de uma publicação (app, canal, versão).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurationRequest {
    pub app: String,
    pub channel: String,
    pub version: String,
    pub commit: String,
    pub assets: Vec<CurationAsset>,
}

/// Chave de idempotência da curadoria.
pub fn curation_key(req: &CurationRequest) -> String {
    format!("{}|{}|{}", req.app, req.channel, req.version)
}

/// Monta o payload JSON da receita `banca_pipeline.py` a partir do
/// pedido. As URLs seguem o layout público do bucket de downloads
/// (`downloads/<app>/<canal>/<ficheiro>`), o mesmo que a auditoria
/// da receita confere por HEAD.
pub fn build_pipeline_payload(req: &CurationRequest) -> serde_json::Value {
    let assets: Vec<serde_json::Value> = req
        .assets
        .iter()
        .map(|a| {
            let mut node = serde_json::json!({
                "filename": a.filename,
                "sha256": a.sha256,
                "url": format!(
                    "https://bucket.2lp.in/downloads/{}/{}/{}",
                    req.app, req.channel, a.filename
                )
            });
            if let Some(size) = a.size {
                node["size"] = serde_json::json!(size);
            }
            node
        })
        .collect();
    serde_json::json!({
        "app": req.app,
        "channel": req.channel,
        "version": req.version,
        "commit": req.commit,
        "repo_slug": format!("lumen/{}", req.app),
        "assets": assets
    })
}

/// Livro-razão da curadoria: conjunto persistido de chaves já
/// integradas. Registo só depois da integração confirmada (ou da
/// declaração de nada a integrar) — falha não se regista, para a
/// curadoria seguir tentável.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CurationLedger {
    path: PathBuf,
    keys: BTreeSet<String>,
}

impl CurationLedger {
    pub fn load(path: &Path) -> Result<Self, String> {
        let keys = if path.exists() {
            let text = fs::read_to_string(path)
                .map_err(|e| format!("Falha ao ler o livro da curadoria {:?}: {}", path, e))?;
            serde_json::from_str::<Vec<String>>(&text)
                .map_err(|e| format!("Livro da curadoria {:?} ilegível: {}", path, e))?
                .into_iter()
                .collect()
        } else {
            BTreeSet::new()
        };
        Ok(Self {
            path: path.to_path_buf(),
            keys,
        })
    }

    pub fn contains(&self, key: &str) -> bool {
        self.keys.contains(key)
    }

    pub fn record(&mut self, key: &str) -> Result<(), String> {
        self.keys.insert(key.to_string());
        let items: Vec<&String> = self.keys.iter().collect();
        let text = serde_json::to_string_pretty(&items)
            .map_err(|e| format!("Falha ao serializar o livro da curadoria: {}", e))?;
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Falha ao criar {:?}: {}", parent, e))?;
        }
        fs::write(&self.path, text).map_err(|e| {
            format!(
                "Falha ao gravar o livro da curadoria {:?}: {}",
                self.path, e
            )
        })
    }
}

/// Resultado de uma curadoria executada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurationOutcome {
    /// PR mergeado na forja com o verde lido no run.
    Integrated { pr: u64 },
    /// Receita não produziu diff: nada a integrar.
    NoChanges,
    /// PR aberto, CI ainda pendente no orçamento de espera: estado
    /// visível na forja, nunca merge no escuro.
    PrOpened { pr: u64 },
    /// Chave já estava no livro-razão: nada foi executado.
    Skipped,
}

/// Corre a curadoria sob o livro-razão: skip se a chave já lá
/// está; regista a chave em `Integrated`/`NoChanges`; propaga o
/// erro nomeado sem registar em qualquer outra saída.
pub fn run_curation(
    req: &CurationRequest,
    ledger: &mut CurationLedger,
    executor: &dyn Fn(&CurationRequest) -> Result<CurationOutcome, String>,
) -> Result<CurationOutcome, String> {
    let key = curation_key(req);
    if ledger.contains(&key) {
        return Ok(CurationOutcome::Skipped);
    }
    let outcome = executor(req)?;
    match outcome {
        CurationOutcome::Integrated { .. } | CurationOutcome::NoChanges => {
            ledger.record(&key)?;
            Ok(outcome)
        }
        other => Ok(other),
    }
}

fn sanitize_branch_part(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

/// Nome da branch de curadoria na Banca.
pub fn curation_branch_name(req: &CurationRequest) -> String {
    format!(
        "curadoria/{}-{}",
        sanitize_branch_part(&req.app),
        sanitize_branch_part(&req.version)
    )
}

fn git(args: &[&str], dir: &Path) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("Falha ao executar git {:?}: {}", args, e))?;
    if !out.status.success() {
        return Err(format!(
            "ERR_CURATION_GIT: git {:?} falhou: {}",
            args,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Integra a curadoria na forja: clona o repo da Banca, corre a
/// receita no checkout, e o diff vira branch + PR + merge com o
/// verde lido no run (porta `BumpForge` da cascata). Sem diff,
/// `NoChanges`. CI vermelha é erro nomeado; CI pendente além do
/// orçamento devolve `PrOpened` com o PR visível na forja.
pub fn integrate_curation<F>(
    forge: &dyn BumpForge,
    clone_url: &str,
    req: &CurationRequest,
    recipe: F,
    max_attempts: usize,
    sleeper: &dyn Fn(),
) -> Result<CurationOutcome, String>
where
    F: FnOnce(&Path, &CurationRequest) -> Result<(), String>,
{
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let repo_dir = tmp.path().join("banca");
    git(
        &[
            "clone",
            "--depth",
            "1",
            clone_url,
            &repo_dir.to_string_lossy(),
        ],
        tmp.path(),
    )?;

    let branch = curation_branch_name(req);
    git(&["checkout", "-b", &branch], &repo_dir)?;

    recipe(&repo_dir, req)?;

    let dirty = git(&["status", "--porcelain"], &repo_dir)?;
    if dirty.trim().is_empty() {
        return Ok(CurationOutcome::NoChanges);
    }

    git(&["config", "user.name", "Kombinat Bot"], &repo_dir)?;
    git(&["config", "user.email", "kombinat@2lp.in"], &repo_dir)?;
    git(&["add", "-A"], &repo_dir)?;
    let commit_msg = format!(
        "chore(curadoria): catálogo de {} {} ({}) — curadoria do Kombinat (kombinat#78)",
        req.app, req.version, req.channel
    );
    git(&["commit", "-m", &commit_msg], &repo_dir)?;
    git(&["push", "origin", &branch], &repo_dir)?;

    let body = "Curadoria automática do Kombinat (kombinat#78): a receita declarada da Banca (`scripts/banca_pipeline.py`) atualizou os JSONs do catálogo a partir da publicação despachada. O merge é executado pela forja, via API, somente com o verde lido no run — sem push direto na main.";
    let pr = forge.create_or_find_pr("banca", &branch, &commit_msg, body)?;
    match await_ci_and_merge(forge, "banca", &pr, max_attempts, sleeper)? {
        BumpOutcome::Merged { pr } => Ok(CurationOutcome::Integrated { pr }),
        BumpOutcome::NoChanges => Ok(CurationOutcome::NoChanges),
        BumpOutcome::DryRun => Ok(CurationOutcome::PrOpened { pr: pr.number }),
        BumpOutcome::Red { pr, status } => Err(format!(
            "ERR_CURATION_CI_RED: CI do PR #{} da curadoria de {} {} vermelha ({}); PR fica aberto e visível na forja",
            pr,
            req.app,
            req.version,
            crate::cd::cascade::describe_status(&status)
        )),
        BumpOutcome::Pending { pr } => Ok(CurationOutcome::PrOpened { pr }),
    }
}

/// Receita de produção: corre o `banca_pipeline.py` da própria
/// Banca no checkout, com o payload montado do pedido. O ficheiro
/// do payload vive fora do checkout — nunca entra no commit.
/// Pré-voo da receita da curadoria (kombinat#97): dado o estado dos
/// dois pré-requisitos, devolve o erro nomeado do que falta — ou
/// `None` com tudo presente.
///
/// Antes disto, a ausência (python3 fora do PATH no contêiner do
/// gossnabd) só aparecia como o ENOENT opaco do spawn, embrulhado
/// em `ERR_CURATION_RECIPE_FAILED` — a entrega pousava e a
/// curadoria nunca fechava limpa, sem dizer o que faltava.
pub fn curation_prereq_error(script_present: bool, python_present: bool) -> Option<String> {
    if !script_present {
        return Some(
            "ERR_CURATION_PREREQ_MISSING: receita da curadoria ausente no checkout (scripts/banca_pipeline.py)"
                .to_string(),
        );
    }
    if !python_present {
        return Some(
            "ERR_CURATION_PREREQ_MISSING: python3 não encontrado no PATH (a receita da curadoria é python)"
                .to_string(),
        );
    }
    None
}

/// `python3` resolvível no PATH desta máquina?
fn python3_on_path() -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join("python3").is_file()))
        .unwrap_or(false)
}

/// Monta o comando da receita da Banca (kombinat#105).
///
/// O `PYTHONPATH` aponta pra raiz do checkout: correndo
/// `python3 scripts/banca_pipeline.py`, o `sys.path[0]` do Python
/// é o diretório do script (`scripts/`), e os imports absolutos
/// `scripts.*` da receita só resolvem com a raiz no caminho de
/// busca — sem isto a receita morre com
/// `ModuleNotFoundError: No module named 'scripts'` (prova 3 do
/// tulipa-infra#471).
pub fn banca_pipeline_command(checkout: &Path, payload_path: &Path) -> Command {
    let mut cmd = Command::new("python3");
    cmd.args([
        "scripts/banca_pipeline.py",
        "--payload-file",
        &payload_path.to_string_lossy(),
        "--catalog",
        "site/downloads/catalog.json",
    ])
    .current_dir(checkout)
    .env("PYTHONPATH", checkout.as_os_str());
    cmd
}

pub fn run_banca_pipeline_recipe(checkout: &Path, req: &CurationRequest) -> Result<(), String> {
    if let Some(err) = curation_prereq_error(
        checkout.join("scripts/banca_pipeline.py").is_file(),
        python3_on_path(),
    ) {
        return Err(err);
    }
    let payload = build_pipeline_payload(req);
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let payload_path = tmp.path().join("payload.json");
    fs::write(
        &payload_path,
        serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("Falha ao gravar o payload da curadoria: {}", e))?;

    let out = banca_pipeline_command(checkout, &payload_path)
        .output()
        .map_err(|e| {
            format!(
                "ERR_CURATION_RECIPE_FAILED: falha ao executar a receita: {}",
                e
            )
        })?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tail: String = stderr
            .lines()
            .rev()
            .take(5)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join(" | ");
        return Err(format!(
            "ERR_CURATION_RECIPE_FAILED: banca_pipeline.py saiu com {}: {}",
            out.status, tail
        ));
    }
    Ok(())
}

/// Enumera os assets de uma publicação a partir dos pacotes da
/// Gambi (ficheiros do pacote do app/versão, com sha256 dos
/// bytes), no mesmo filtro da frente `[binaries]` — a curadoria
/// cobre os ficheiros que alimentam o catálogo de downloads.
pub fn collect_curation_assets(
    forge_url: &str,
    owner: &str,
    app: &str,
    version: &str,
    token: &str,
) -> Result<Vec<CurationAsset>, String> {
    let files = crate::cd::banca::list_gambi_package_files(forge_url, owner, app, version, token)
        .map_err(|e| format!("ERR_CURATION_ASSETS: {}", e))?;
    let downloader =
        crate::cd::staging::StagingPackageDownloader::new(forge_url, token, owner, app, version);
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let mut assets = Vec::new();
    for filename in files {
        if filename == "site.tar.gz" || filename == "book.tar.gz" || filename == "dist.tar.gz" {
            continue;
        }
        let path = downloader.download_to_dir(&filename, tmp.path())?;
        let bytes = fs::read(&path).map_err(|e| format!("Falha ao ler {:?}: {}", path, e))?;
        assets.push(CurationAsset {
            filename,
            sha256: crate::cd::r2::sha256_hex(&bytes),
            size: Some(bytes.len() as u64),
        });
    }
    Ok(assets)
}

/// Executor de produção da curadoria: integra na forja com a
/// receita real da Banca. A URL de clone autenticada e a porta da
/// forja são as da cascata.
pub fn execute_curation_on_forge(
    forge_url: &str,
    owner: &str,
    token: &str,
    req: &CurationRequest,
) -> Result<CurationOutcome, String> {
    let clone_url = crate::cd::crate_publish::build_clone_url(forge_url, owner, "banca", token);
    let forge = crate::cd::cascade::ForgejoBumpForge::new(forge_url, owner, token);
    let attempts: usize = std::env::var("KOMBINAT_CURATION_CI_ATTEMPTS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let interval_secs: u64 = std::env::var("KOMBINAT_CURATION_CI_INTERVAL_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    let sleeper = move || {
        std::thread::sleep(std::time::Duration::from_secs(interval_secs));
    };
    integrate_curation(
        &forge,
        &clone_url,
        req,
        run_banca_pipeline_recipe,
        attempts,
        &sleeper,
    )
}
