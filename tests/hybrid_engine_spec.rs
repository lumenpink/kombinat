use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use kombinat::ingress::{AppState, app_router, app_router_with_state};
use serde_json::json;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

#[tokio::test]
async fn test_gambi_webhook_ingress() {
    let app = app_router();

    let payload = json!({
        "action": "created",
        "package": {
            "name": "cccp",
            "version": "3.2.0"
        },
        "repository": {
            "name": "cccp"
        }
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/hooks/gambi")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body_json["status"], "accepted");
}

#[tokio::test]
async fn test_gossnab_webhook_ingress() {
    let app = app_router();

    let payload = json!({
        "event": "staging_artifact_ready",
        "app": "gossnab",
        "version": "0.1.0"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/hooks/gossnab")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body_json["status"], "accepted");
}

#[tokio::test]
async fn test_idempotent_reconciliation() {
    let processed = Arc::new(Mutex::new(HashSet::new()));
    let state = AppState {
        processed_events: processed.clone(),
        config: None,
        gossnab_url: "http://127.0.0.1:8080".to_string(),
    };

    let router = app_router_with_state(state);

    let valid_payload = json!({
        "package": "cccp",
        "version": "3.2.0",
        "repo": "https://gambi.2lp.in/lumen/cccp"
    });

    // 1. Primeira chamada -> queued
    let res1 = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/cascade/dispatch")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&valid_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res1.status(), StatusCode::OK);

    // 2. Segunda chamada idêntica -> ignored / already_processed
    let res2 = router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/cascade/dispatch")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&valid_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res2.status(), StatusCode::OK);
    let body2 = res2.into_body().collect().await.unwrap().to_bytes();
    let body2_json: serde_json::Value = serde_json::from_slice(&body2).unwrap();
    assert_eq!(body2_json["status"], "ignored");
}
