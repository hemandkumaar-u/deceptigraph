mod config;
mod engine;
mod parser;
mod routes;
mod store;

use std::net::SocketAddr;

use anyhow::Result;
use axum::http::{HeaderValue, Method};
use tower_http::cors::{Any, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::config::AppConfig;
use crate::engine::RiskScorer;
use crate::routes::{build_router, AppState};
use crate::store::StateStore;

#[tokio::main]
async fn main() -> Result<()> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let _ = dotenvy::dotenv();
    if std::env::var("FIRESTORE_EMULATOR_HOST")
        .map(|v| v.trim().is_empty())
        .unwrap_or(false)
    {
        std::env::remove_var("FIRESTORE_EMULATOR_HOST");
    }

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .json()
        .init();

    let ort_env = ort::init().build()?;

    let config = AppConfig::from_env()?;
    let scorer = RiskScorer::load(&ort_env, &config.model_path)?;
    let store = StateStore::connect(config.firebase_project_id.clone()).await?;

    let cors = if config.cors_origin == "*" {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
            .allow_headers(Any)
    } else {
        let origin = HeaderValue::from_str(&config.cors_origin)?;
        CorsLayer::new()
            .allow_origin(origin)
            .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
            .allow_headers(Any)
    };

    let state = AppState {
        config: config.clone(),
        scorer,
        store,
    };

    let app = build_router(state)
        .layer(RequestBodyLimitLayer::new(config.max_scan_bytes))
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    info!(address = %addr, model = %config.model_path.display(), "inference-api listening");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
