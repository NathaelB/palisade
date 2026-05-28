//! Construction du router axum pour Forage. Réutilisé par le binaire et les
//! tests d'intégration.

use axum::{
    body::Bytes,
    extract::State,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use forage_application::DetectionService;
use forage_config::Config;
use forage_normalizer_unicode::UnicodeNormalizer;
use forage_parser_markdown::MarkdownParser;
use forage_ports::DetectUseCase;
use serde_json::json;
use std::sync::Arc;
use tower_http::{limit::RequestBodyLimitLayer, trace::TraceLayer};

pub type Service = DetectionService<UnicodeNormalizer, MarkdownParser>;

pub struct AppState {
    pub service: Service,
}

pub fn build_app(cfg: &Config) -> Result<Router, forage_cli::CliError> {
    let service = forage_cli::build_service(cfg)?;
    let state = Arc::new(AppState { service });
    Ok(Router::new()
        .route("/", post(detect))
        .route("/healthz", get(healthz))
        .with_state(state)
        .layer(RequestBodyLimitLayer::new(1 << 20))
        .layer(TraceLayer::new_for_http()))
}

async fn healthz() -> &'static str {
    "ok"
}

async fn detect(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    let raw = match std::str::from_utf8(&body) {
        Ok(s) => s.to_string(),
        Err(_) => return error(StatusCode::BAD_REQUEST, "body is not valid UTF-8"),
    };

    let state2 = state.clone();
    let result = tokio::task::spawn_blocking(move || state2.service.detect(&raw)).await;

    let findings = match result {
        Ok(Ok(f)) => f,
        Ok(Err(e)) => {
            tracing::error!(error = %e, "detection failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
        }
        Err(e) => {
            tracing::error!(error = %e, "blocking task join failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "internal error");
        }
    };

    match palisade_wire::render_findings(&findings) {
        Ok(json) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/json")],
            json,
        )
            .into_response(),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

fn error(status: StatusCode, msg: &str) -> Response {
    (status, Json(json!({ "error": msg }))).into_response()
}
