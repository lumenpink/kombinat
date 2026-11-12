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

#[derive(Clone, Default)]
pub struct AppState {
    pub processed_events: Arc<Mutex<HashSet<(String, String)>>>,
    pub config: Option<KombinatConfig>,
}

pub fn app_router() -> Router {
    let config = std::fs::read_to_string("config/kombinat.toml")
        .or_else(|_| std::fs::read_to_string("kombinat.toml"))
        .ok()
        .and_then(|raw| KombinatConfig::from_toml(&raw).ok());

    let state = AppState {
        processed_events: Arc::new(Mutex::new(HashSet::new())),
        config,
    };

    Router::new()
        .route("/health", get(health_handler))
        .route("/api/cascade/dispatch", post(dispatch_handler))
        .with_state(state)
}

pub async fn run_daemon() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let app = app_router();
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
