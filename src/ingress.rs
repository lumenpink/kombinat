use axum::{
    Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    time::Duration,
};

use crate::graph::KombinatConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DispatchPayload {
    pub package: String,
    pub version: String,
    #[serde(default)]
    pub repo: Option<String>,
    #[serde(default)]
    pub artifact_type: Option<String>,
}

#[derive(Clone)]
pub struct AppState {
    pub processed_events: Arc<Mutex<HashSet<(String, String)>>>,
    pub config: Option<KombinatConfig>,
    pub gossnab_url: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            processed_events: Arc::new(Mutex::new(HashSet::new())),
            config: None,
            gossnab_url: std::env::var("GOSSNAB_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:8080".to_string()),
        }
    }
}

pub fn app_router() -> Router {
    let config = std::fs::read_to_string("config/kombinat.toml")
        .or_else(|_| std::fs::read_to_string("kombinat.toml"))
        .ok()
        .and_then(|raw| KombinatConfig::from_toml(&raw).ok());

    let state = AppState {
        processed_events: Arc::new(Mutex::new(HashSet::new())),
        config,
        gossnab_url: std::env::var("GOSSNAB_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8080".to_string()),
    };

    app_router_with_state(state)
}

pub fn app_router_with_state(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/api/cascade/dispatch", post(dispatch_handler))
        .route("/hooks/gambi", post(gambi_webhook_handler))
        .route("/hooks/gossnab", post(gossnab_webhook_handler))
        .route("/api/reconcile", post(reconcile_handler))
        .with_state(state)
}

pub async fn run_daemon() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let state = AppState::default();
    let state_clone = state.clone();

    // Spawn polling worker para garantia de consistência eventual
    tokio::spawn(async move {
        start_reconciliation_worker(state_clone, 300).await;
    });

    let app = app_router_with_state(state);
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], 4040));
    tracing::info!("Kombinat daemon listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_handler() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "kombinat"
    }))
}

async fn dispatch_handler(
    State(state): State<AppState>,
    Json(payload): Json<DispatchPayload>,
) -> Result<impl IntoResponse, StatusCode> {
    if payload.package.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    if Version::parse(&payload.version).is_err() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let key = (payload.package.clone(), payload.version.clone());
    let mut processed = state.processed_events.lock().unwrap();

    if processed.contains(&key) {
        return Ok(Json(json!({
            "status": "ignored",
            "reason": "already_processed",
            "package": payload.package,
            "version": payload.version
        })));
    }

    processed.insert(key);

    let downstreams_count = state
        .config
        .as_ref()
        .map(|c| {
            c.resolve_downstreams(&payload.package, &payload.version)
                .len()
        })
        .unwrap_or(0);

    Ok(Json(json!({
        "status": "queued",
        "package": payload.package,
        "version": payload.version,
        "downstreams_count": downstreams_count
    })))
}

async fn gambi_webhook_handler(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    tracing::info!("Webhook Gambi recebido: {:?}", payload);

    let pkg_name = payload["package"]["name"]
        .as_str()
        .or_else(|| payload["repository"]["name"].as_str())
        .unwrap_or("");
    let version = payload["package"]["version"].as_str().unwrap_or("");

    if !pkg_name.is_empty() && !version.is_empty() {
        let key = (pkg_name.to_string(), version.to_string());
        let mut processed = state.processed_events.lock().unwrap();
        if !processed.contains(&key) {
            processed.insert(key);
            tracing::info!(
                "Pacote {} v{} enfileirado para despacho via webhook Gambi",
                pkg_name,
                version
            );
        }
    }

    (StatusCode::ACCEPTED, Json(json!({"status": "accepted"})))
}

async fn gossnab_webhook_handler(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    tracing::info!("Webhook Gossnab recebido: {:?}", payload);

    let app = payload["app"].as_str().unwrap_or("");
    let version = payload["version"].as_str().unwrap_or("");

    if !app.is_empty() && !version.is_empty() {
        let key = (app.to_string(), version.to_string());
        let mut processed = state.processed_events.lock().unwrap();
        if !processed.contains(&key) {
            processed.insert(key);
            tracing::info!(
                "Artefato {} v{} enfileirado para CD via webhook Gossnab",
                app,
                version
            );
        }
    }

    (StatusCode::ACCEPTED, Json(json!({"status": "accepted"})))
}

async fn reconcile_handler(State(state): State<AppState>) -> impl IntoResponse {
    let client = crate::gossnab::GossnabClient::new(&state.gossnab_url);
    match client.fetch_pending_artifacts() {
        Ok(artifacts) => {
            let count = artifacts.len();
            let mut processed = state.processed_events.lock().unwrap();
            let mut newly_queued = 0;
            for a in artifacts {
                let key = (a.app.clone(), a.version.clone());
                if !processed.contains(&key) {
                    processed.insert(key);
                    newly_queued += 1;
                }
            }
            Json(json!({
                "status": "ok",
                "pending_found": count,
                "newly_queued": newly_queued
            }))
        }
        Err(e) => Json(json!({
            "status": "error",
            "message": e
        })),
    }
}

pub async fn start_reconciliation_worker(state: AppState, interval_secs: u64) {
    let mut interval = tokio::time::interval(Duration::from_secs(interval_secs));
    loop {
        interval.tick().await;
        tracing::debug!("Executando polling worker de reconciliação de CD...");
        let client = crate::gossnab::GossnabClient::new(&state.gossnab_url);
        if let Ok(artifacts) = client.fetch_pending_artifacts() {
            let mut processed = state.processed_events.lock().unwrap();
            for a in artifacts {
                let key = (a.app.clone(), a.version.clone());
                if !processed.contains(&key) {
                    processed.insert(key);
                    tracing::info!(
                        "[Polling] Resgatado artefato de staging pendente: {} v{}",
                        a.app,
                        a.version
                    );
                }
            }
        }
    }
}
