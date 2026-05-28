//! Binaire `forage-server` : entrypoint axum.

use clap::Parser;
use forage_config::Config;
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "forage_server=info,tower_http=info".into()),
        )
        .init();

    let cfg = Config::parse_from(["forage-server"]);
    let app = forage_server::build_app(&cfg)?;

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8888);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!(%addr, "forage-server listening");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
