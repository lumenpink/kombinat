use flate2::read::GzDecoder;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use tar::Archive;

/// Downloader de pacotes de staging no Generic Package Registry da forja (Gambi/Forgejo)
#[derive(Debug, Clone)]
pub struct StagingPackageDownloader {
    forge_url: String,
    token: String,
    owner: String,
    app: String,
    version: String,
}

impl StagingPackageDownloader {
    pub fn new(
        forge_url: impl Into<String>,
        token: impl Into<String>,
        owner: impl Into<String>,
        app: impl Into<String>,
        version: impl Into<String>,
    ) -> Self {
        Self {
            forge_url: forge_url.into().trim_end_matches('/').to_string(),
            token: token.into(),
            owner: owner.into(),
            app: app.into(),
            version: version.into(),
        }
    }

    /// Retorna a URL canônica para download do pacote no Generic Package Registry
    pub fn download_url(&self, filename: &str) -> String {
        format!(
            "{}/api/packages/{}/generic/{}/{}/{}",
            self.forge_url, self.owner, self.app, self.version, filename
        )
    }

    /// Baixa o pacote da forja e salva no diretório de destino indicado
    pub fn download_to_dir(&self, filename: &str, target_dir: &Path) -> Result<PathBuf, String> {
        fs::create_dir_all(target_dir).map_err(|e| {
            format!(
                "Falha ao criar diretório temporário para staging {:?}: {}",
                target_dir, e
            )
        })?;

        let dest_file = target_dir.join(filename);
        let url = self.download_url(filename);

        let mut resp = ureq::get(&url)
            .header("Authorization", &format!("token {}", self.token))
            .call()
            .map_err(|e| format!("Falha na requisição HTTP GET para '{}': {}", url, e))?;

        if resp.status().as_u16() != 200 {
            return Err(format!(
                "Forja retornou HTTP {} ao baixar pacote '{}'",
                resp.status(),
                url
            ));
        }

        let mut reader = resp.body_mut().as_reader();
        let mut out = File::create(&dest_file)
            .map_err(|e| format!("Falha ao criar arquivo de destino {:?}: {}", dest_file, e))?;

        io::copy(&mut reader, &mut out).map_err(|e| {
            format!(
                "Falha ao gravar conteúdo do pacote em {:?}: {}",
                dest_file, e
            )
        })?;

        Ok(dest_file)
    }
}

/// Desempacota com segurança um arquivo tarball compactado com gzip (*.tar.gz)
pub fn unpack_site_tarball(tarball_path: &Path, dest_dir: &Path) -> Result<usize, String> {
    if !tarball_path.exists() {
        return Err(format!(
            "Arquivo tarball não encontrado: {:?}",
            tarball_path
        ));
    }

    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Falha ao criar diretório de destino {:?}: {}", dest_dir, e))?;

    let file = File::open(tarball_path)
        .map_err(|e| format!("Falha ao abrir arquivo tarball {:?}: {}", tarball_path, e))?;

    let gz = GzDecoder::new(file);
    let mut archive = Archive::new(gz);

    let mut count = 0;
    for entry in archive
        .entries()
        .map_err(|e| format!("Falha ao ler entradas do tarball: {}", e))?
    {
        let mut entry = entry.map_err(|e| format!("Entrada corrompida no tarball: {}", e))?;
        entry
            .unpack_in(dest_dir)
            .map_err(|e| format!("Falha ao extrair arquivo em {:?}: {}", dest_dir, e))?;
        count += 1;
    }

    Ok(count)
}

/// Orquestra o ciclo de ingestão de staging, desempacotamento e publicação no Cloudflare Pages
/// sem purgar o tarball da forja imediatamente, preservando a idempotência em caso de falha em frentes posteriores.
pub fn dispatch_staged_site(
    downloader: &StagingPackageDownloader,
    filename: &str,
    staging_tmp_dir: &Path,
    project_name: &str,
    branch: &str,
    pages_cfg: &crate::cd::pages::CloudflarePagesConfig,
) -> Result<crate::cd::pages::PagesDeploymentReport, String> {
    // 1. Baixar tarball de staging
    let tarball_path = downloader.download_to_dir(filename, staging_tmp_dir)?;

    // 2. Desempacotar em subpasta temporária
    let unpacked_dir = staging_tmp_dir.join("unpacked_site");
    unpack_site_tarball(&tarball_path, &unpacked_dir)?;

    // 3. Publicar no Cloudflare Pages
    let report =
        crate::cd::pages::publish_pages_site(project_name, &unpacked_dir, branch, pages_cfg)
            .map_err(|e| e.to_string())?;

    // 4. Limpeza de arquivos temporários locais
    let _ = fs::remove_dir_all(staging_tmp_dir);

    Ok(report)
}

/// Purga o artefato efêmero de staging da forja após todas as frentes do delivery concluírem com sucesso.
pub fn purge_staged_artifact(downloader: &StagingPackageDownloader, filename: &str) {
    let _ = crate::gossnab::GossnabClient::purge_gambi_staging_package(
        &downloader.forge_url,
        &downloader.token,
        &downloader.owner,
        &downloader.app,
        &downloader.version,
        filename,
    );
}
