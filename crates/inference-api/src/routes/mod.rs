pub mod health;
pub mod scans;

use axum::routing::{get, post};
use axum::Router;

use crate::config::AppConfig;
use crate::engine::RiskScorer;
use crate::store::StateStore;

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub scorer: RiskScorer,
    pub store: StateStore,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health_check))
        .route("/api/health", get(health::health_check))
        .route("/api/scans", post(scans::ingest_scan))
        .route("/api/topology", get(scans::get_topology))
        .route("/api/decoys", get(scans::list_decoys).post(scans::deploy_decoy))
        .route("/api/decoys/{decoy_id}/teardown", post(scans::teardown_decoy))
        .with_state(state)
}
