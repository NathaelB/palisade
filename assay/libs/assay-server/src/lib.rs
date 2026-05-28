//! Construction du router axum pour Assay.

use assay_application::ScoringService;
use assay_ports::ScoreUseCase;
use assay_ruleset_embedded::EmbeddedRulesetProvider;
use axum::{
    body::Bytes,
    extract::State,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde_json::json;
use std::sync::Arc;
use tower_http::{limit::RequestBodyLimitLayer, trace::TraceLayer};

pub type Service = ScoringService<EmbeddedRulesetProvider>;

pub struct AppState {
    pub service: Service,
}

pub fn build_app() -> Router {
    let service = ScoringService::new(EmbeddedRulesetProvider::new());
    let state = Arc::new(AppState { service });
    Router::new()
        .route("/", post(score))
        .route("/healthz", get(healthz))
        .with_state(state)
        .layer(RequestBodyLimitLayer::new(4 << 20))
        .layer(TraceLayer::new_for_http())
}

async fn healthz() -> &'static str {
    "ok"
}

async fn score(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    let json_str = match std::str::from_utf8(&body) {
        Ok(s) => s,
        Err(_) => return error(StatusCode::BAD_REQUEST, "body is not valid UTF-8"),
    };

    let findings = match palisade_wire::parse_findings(json_str) {
        Ok(f) => f,
        Err(e) => return error(StatusCode::BAD_REQUEST, &e.to_string()),
    };

    let breakdown = match state.service.score(&findings) {
        Ok(b) => b,
        Err(e) => {
            tracing::error!(error = %e, "scoring failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
        }
    };

    match assay_io::render_breakdown_json(&breakdown) {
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
