use kombinat::cd::pages::{
    collect_site_assets, publish_pages_site, CloudflarePagesConfig,
};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_collect_site_assets_recursively() {
    let dir = tempdir().unwrap();
    let site_root = dir.path().join("dist");
    fs::create_dir_all(site_root.join("assets")).unwrap();

    fs::write(site_root.join("index.html"), b"<!doctype html><html></html>").unwrap();
    fs::write(site_root.join("assets/style.css"), b"body { color: red; }").unwrap();

    let assets = collect_site_assets(&site_root).expect("must scan assets");
    assert_eq!(assets.len(), 2);

    assert!(assets.iter().any(|a| a.relative_path == "index.html"));
    assert!(assets.iter().any(|a| a.relative_path == "assets/style.css"));
}

#[test]
fn test_publish_pages_site_simulation_report() {
    let dir = tempdir().unwrap();
    let site_root = dir.path().join("book");
    fs::create_dir_all(&site_root).unwrap();
    fs::write(site_root.join("index.html"), b"<h1>GOST Docs</h1>").unwrap();

    let config = CloudflarePagesConfig {
        account_id: "mock_account_123".to_string(),
        api_token: "mock_token_abc".to_string(),
        simulated: true,
    };

    let report = publish_pages_site("gost-manual", &site_root, "main", &config)
        .expect("publishing must succeed in simulated mode");

    assert_eq!(report.project_name, "gost-manual");
    assert_eq!(report.files_count, 1);
    assert!(report.url.contains("gost-manual.pages.dev"));
}
