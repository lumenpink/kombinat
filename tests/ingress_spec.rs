use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use kombinat::ingress::app_router;
use serde_json::json;
use tower::ServiceExt;

#[tokio::test]
async fn test_health_check() {
    let app = app_router();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body_json["status"], "ok");
    assert_eq!(body_json["service"], "kombinat");
}

#[tokio::test]
async fn test_cascade_dispatch_and_idempotency() {
    let app = app_router();

    let valid_payload = json!({
        "package": "joaju-pedigree",
        "version": "0.2.0-dev.88+20261102.1234567",
        "repo": "https://gambi.2lp.in/lumen/joaju-pedigree",
        "artifact_type": "cargo"
    });

    // 1. Primeiro envio -> Queued
    let response = app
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

    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body_json["status"], "queued");

    // 2. Segundo envio com o mesmo pacote e versão -> Idempotente (Ignored)
    let response_dup = app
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

    assert_eq!(response_dup.status(), StatusCode::OK);
    let body_dup = response_dup
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes();
    let body_dup_json: serde_json::Value = serde_json::from_slice(&body_dup).unwrap();
    assert_eq!(body_dup_json["status"], "ignored");
    assert_eq!(body_dup_json["reason"], "already_processed");
}

#[tokio::test]
async fn test_cascade_dispatch_invalid_payload() {
    let app = app_router();

    let invalid_payload = json!({
        "package": "",
        "version": "not-a-semver"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/cascade/dispatch")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&invalid_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
