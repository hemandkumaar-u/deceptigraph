use axum::extract::State;
use axum::Json;
use serde::Serialize;

use crate::routes::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthResponse {
    pub status: &'static str,
    pub firestore_connected: bool,
    pub model_loaded: bool,
}

pub async fn health_check(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        firestore_connected: state.store.is_firestore_connected(),
        model_loaded: true,
    })
}
