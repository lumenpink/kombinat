use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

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
}

pub fn app_router() -> Router {
    let state = AppState::default();
    Router::new()
        .route("/health", get(health_handler))
        .route("/api/cascade/dispatch", post(dispatch_handler))
        .with_state(state)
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

    Ok(Json(json!({
        "status": "queued",
        "package": payload.package,
        "version": payload.version
    })))
}
