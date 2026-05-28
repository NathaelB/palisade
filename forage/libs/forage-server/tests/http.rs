//! Tests d'intégration HTTP : parité CLI / HTTP sur les fixtures.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use forage_config::{Config, OnOff, OutputFormat};
use std::path::PathBuf;
use tower::ServiceExt;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("fixtures")
        .join("forage")
        .join(name)
}

fn cfg() -> Config {
    Config {
        input: None,
        format: OutputFormat::Json,
        detectors: None,
        homoglyphs: OnOff::Off,
        patterns: "embedded".into(),
    }
}

#[tokio::test]
async fn healthz_returns_ok() {
    let app = forage_server::build_app(&cfg()).unwrap();
    let res = app
        .oneshot(Request::get("/healthz").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn post_returns_findings_json() {
    let app = forage_server::build_app(&cfg()).unwrap();
    let raw = std::fs::read_to_string(fixture_path("02_html_comment_injection.md")).unwrap();
    let res = app
        .oneshot(
            Request::post("/")
                .header("content-type", "text/plain")
                .body(Body::from(raw))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = to_bytes(res.into_body(), 1 << 20).await.unwrap();
    let findings = palisade_wire::parse_findings(std::str::from_utf8(&bytes).unwrap()).unwrap();
    assert!(findings
        .iter()
        .any(|f| f.category == palisade_contract::Category::RoleInjection));
}

#[tokio::test]
async fn http_matches_cli_on_dirty_fixture() {
    let app = forage_server::build_app(&cfg()).unwrap();
    let raw = std::fs::read_to_string(fixture_path("06_contract_with_injections.md")).unwrap();

    let res = app
        .oneshot(
            Request::post("/")
                .body(Body::from(raw.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    let bytes = to_bytes(res.into_body(), 4 << 20).await.unwrap();
    let http_findings =
        palisade_wire::parse_findings(std::str::from_utf8(&bytes).unwrap()).unwrap();

    let cli_findings = forage_cli::detect_text(&cfg(), &raw).unwrap();

    assert_eq!(http_findings, cli_findings, "HTTP must mirror CLI exactly");
}

#[tokio::test]
async fn invalid_utf8_returns_400() {
    let app = forage_server::build_app(&cfg()).unwrap();
    let res = app
        .oneshot(
            Request::post("/")
                .body(Body::from(vec![0xff, 0xfe, 0xfd]))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}
