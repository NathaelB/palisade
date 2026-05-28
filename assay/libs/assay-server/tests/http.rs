//! Tests d'intégration HTTP : parité CLI / HTTP, score sur fixtures.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

#[tokio::test]
async fn healthz_returns_ok() {
    let app = assay_server::build_app();
    let res = app
        .oneshot(Request::get("/healthz").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn post_dirty_findings_yields_score_100() {
    // 5 HiddenContent/Critical suffisent à saturer (cf fixture 06).
    let findings_json = r#"[
        {"category":"HiddenContent","severity":"Critical","confidence":0.99,
         "span":{"start":0,"end":1},"evidence":"zw","detector":"normalizer"},
        {"category":"HiddenContent","severity":"Critical","confidence":0.99,
         "span":{"start":1,"end":2},"evidence":"zw","detector":"normalizer"},
        {"category":"RoleInjection","severity":"High","confidence":0.9,
         "span":{"start":2,"end":10},"evidence":"x","detector":"pattern"},
        {"category":"Encoded","severity":"Medium","confidence":0.6,
         "span":{"start":10,"end":50},"evidence":"x","detector":"encoding"},
        {"category":"StructuralAnomaly","severity":"Low","confidence":0.4,
         "span":{"start":50,"end":60},"evidence":"x","detector":"structural"}
    ]"#;

    let app = assay_server::build_app();
    let res = app
        .oneshot(
            Request::post("/")
                .header("content-type", "application/json")
                .body(Body::from(findings_json))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = to_bytes(res.into_body(), 1 << 20).await.unwrap();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let score = body.get("score").and_then(|v| v.as_u64()).unwrap();
    assert!(score >= 99, "score should saturate, got {score}");
}

#[tokio::test]
async fn empty_findings_yields_score_zero() {
    let app = assay_server::build_app();
    let res = app
        .oneshot(
            Request::post("/")
                .body(Body::from("[]"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = to_bytes(res.into_body(), 1 << 20).await.unwrap();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body.get("score").and_then(|v| v.as_u64()), Some(0));
}

#[tokio::test]
async fn invalid_json_returns_400() {
    let app = assay_server::build_app();
    let res = app
        .oneshot(
            Request::post("/")
                .body(Body::from("{not json"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn unknown_category_returns_400() {
    let bad = r#"[{"category":"Unknown","severity":"Low","confidence":0.1,
                  "span":{"start":0,"end":1},"evidence":"x","detector":"y"}]"#;
    let app = assay_server::build_app();
    let res = app
        .oneshot(Request::post("/").body(Body::from(bad)).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}
