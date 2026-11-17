use flate2::Compression;
use flate2::write::GzEncoder;
use kombinat::cd::staging::{StagingPackageDownloader, unpack_site_tarball};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_unpack_site_tarball_extracts_all_nested_files() {
    let tmp = tempdir().unwrap();
    let tar_path = tmp.path().join("site.tar.gz");
    let dest_dir = tmp.path().join("unpacked");

    // Cria um tarball gzip em memória para o teste
    let tar_file = fs::File::create(&tar_path).unwrap();
    let enc = GzEncoder::new(tar_file, Compression::default());
    let mut tar = tar::Builder::new(enc);

    let content_index = b"<!DOCTYPE html><html><body><h1>Travesti</h1></body></html>";
    let mut header = tar::Header::new_gnu();
    header.set_path("index.html").unwrap();
    header.set_size(content_index.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    tar.append(&header, &content_index[..]).unwrap();

    let content_css = b"body { background: #000; }";
    let mut header_css = tar::Header::new_gnu();
    header_css.set_path("assets/style.css").unwrap();
    header_css.set_size(content_css.len() as u64);
    header_css.set_mode(0o644);
    header_css.set_cksum();
    tar.append(&header_css, &content_css[..]).unwrap();

    let enc = tar.into_inner().unwrap();
    enc.finish().unwrap();

    // Desempacota usando a função da lib
    let extracted_count =
        unpack_site_tarball(&tar_path, &dest_dir).expect("Unpack deve ter sucesso");
    assert_eq!(extracted_count, 2);

    assert!(dest_dir.join("index.html").exists());
    assert!(dest_dir.join("assets/style.css").exists());
    assert_eq!(
        fs::read_to_string(dest_dir.join("index.html")).unwrap(),
        "<!DOCTYPE html><html><body><h1>Travesti</h1></body></html>"
    );
}

#[test]
fn test_unpack_site_tarball_fails_on_corrupt_file() {
    let tmp = tempdir().unwrap();
    let corrupt_path = tmp.path().join("corrupt.tar.gz");
    fs::write(&corrupt_path, b"not a valid gzip archive").unwrap();

    let dest_dir = tmp.path().join("unpacked");
    let res = unpack_site_tarball(&corrupt_path, &dest_dir);
    assert!(res.is_err());
}

#[test]
fn test_staging_downloader_url_format() {
    let dl = StagingPackageDownloader::new(
        "https://gambi.2lp.in",
        "secret-token",
        "lumen",
        "travesti",
        "1.0.0",
    );
    let url = dl.download_url("site.tar.gz");
    assert_eq!(
        url,
        "https://gambi.2lp.in/api/packages/lumen/generic/travesti/1.0.0/site.tar.gz"
    );
}

#[test]
fn test_mutation_unpack_missing_tarball_fails_fast() {
    let tmp = tempdir().unwrap();
    let missing_path = tmp.path().join("missing.tar.gz");
    let dest_dir = tmp.path().join("unpacked");
    let res = unpack_site_tarball(&missing_path, &dest_dir);
    assert!(res.is_err());
    assert!(res.unwrap_err().contains("não encontrado"));
}

#[test]
fn test_mutation_downloader_normalizes_forge_trailing_slashes() {
    let dl =
        StagingPackageDownloader::new("https://gambi.2lp.in///", "tok", "lumen", "joaju", "2.0.0");
    let url = dl.download_url("site.tar.gz");
    assert_eq!(
        url,
        "https://gambi.2lp.in/api/packages/lumen/generic/joaju/2.0.0/site.tar.gz"
    );
}

#[test]
fn test_dispatch_staged_site_network_error_on_offline_forge() {
    let tmp = tempdir().unwrap();
    let dl = StagingPackageDownloader::new(
        "http://127.0.0.1:49999",
        "tok",
        "lumen",
        "travesti",
        "1.0.0",
    );
    let pages_cfg = kombinat::cd::pages::CloudflarePagesConfig {
        account_id: "test-acc".to_string(),
        api_token: "test-token".to_string(),
        simulated: true,
    };
    let res = kombinat::cd::staging::dispatch_staged_site(
        &dl,
        "site.tar.gz",
        tmp.path(),
        "travesti",
        "main",
        &pages_cfg,
    );
    assert!(res.is_err());
}

#[test]
fn test_mutation_download_url_encodes_components_accurately() {
    let dl = StagingPackageDownloader::new(
        "https://forge.example.com",
        "tok",
        "myorg",
        "myapp",
        "3.2.1",
    );
    assert_eq!(
        dl.download_url("bundle.tar.gz"),
        "https://forge.example.com/api/packages/myorg/generic/myapp/3.2.1/bundle.tar.gz"
    );
}
