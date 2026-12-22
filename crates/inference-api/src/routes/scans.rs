use axum::extract::{Multipart, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use shared_core::{
    DecoyStatus, DecoyTask, DecoyTemplate, DeceptiError, ScanRecord, TopologySnapshot,
};
use uuid::Uuid;

use crate::engine::{build_scored_topology, select_decoy_tasks};
use crate::parser::parse_nmap_xml;
use crate::routes::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestScanResponse {
    pub scan: ScanRecord,
    pub topology: TopologySnapshot,
    pub decoys: Vec<DecoyTask>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeployDecoyRequest {
    pub template: DecoyTemplate,
    pub target_choke_node_id: String,
    pub bind_port: Option<u16>,
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

fn api_error(status: StatusCode, err: impl ToString) -> Response {
    (
        status,
        Json(ErrorBody {
            error: err.to_string(),
        }),
    )
        .into_response()
}

fn map_domain_error(err: DeceptiError) -> Response {
    let status = match err {
        DeceptiError::XmlParse(_) | DeceptiError::EmptyTopology => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    api_error(status, err)
}

async fn extract_xml_payload(
    headers: &HeaderMap,
    body: axum::body::Bytes,
    max_bytes: usize,
) -> std::result::Result<String, Response> {
    let content_type = headers
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if body.len() > max_bytes {
        return Err(api_error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "scan payload exceeds MAX_SCAN_BYTES",
        ));
    }

    if content_type.starts_with("multipart/form-data") {
        let req = axum::http::Request::builder()
            .header(axum::http::header::CONTENT_TYPE, content_type)
            .body(axum::body::Body::from(body))
            .map_err(|e| api_error(StatusCode::BAD_REQUEST, e))?;
        let mut multipart =
            <Multipart as axum::extract::FromRequest<()>>::from_request(req, &())
                .await
                .map_err(|e| api_error(StatusCode::BAD_REQUEST, e))?;
        while let Some(field) = multipart
            .next_field()
            .await
            .map_err(|e| api_error(StatusCode::BAD_REQUEST, e))?
        {
            if let Ok(text) = field.text().await {
                if !text.trim().is_empty() {
                    return Ok(text);
                }
            }
        }
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "multipart upload missing XML file",
        ));
    }

    String::from_utf8(body.to_vec()).map_err(|e| api_error(StatusCode::BAD_REQUEST, e))
}

pub async fn ingest_scan(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let xml = match extract_xml_payload(&headers, body, state.config.max_scan_bytes).await {
        Ok(content) => content,
        Err(resp) => return resp,
    };

    let nodes = match parse_nmap_xml(&xml) {
        Ok(n) => n,
        Err(e) => return map_domain_error(e),
    };

    let snapshot = match build_scored_topology(nodes, &state.scorer, state.config.top_k_paths) {
        Ok(s) => s,
        Err(e) => return map_domain_error(e),
    };

    let decoys = select_decoy_tasks(
        &snapshot,
        state.config.auto_deploy_threshold,
        &state.config.decoy_bind_host,
    );

    if let Err(e) = state.store.save_topology(&snapshot).await {
        return map_domain_error(e);
    }

    for decoy in &decoys {
        if let Err(e) = state.store.upsert_decoy(decoy).await {
            return map_domain_error(e);
        }
    }

    let scan = ScanRecord {
        scan_id: format!("scan-{}", &Uuid::new_v4().to_string()[..8]),
        node_count: snapshot.nodes.len(),
        edge_count: snapshot.edges.len(),
        critical_path_count: snapshot.critical_paths.len(),
        dispatched_decoys: decoys.len(),
        ingested_at: Utc::now(),
    };

    if let Err(e) = state.store.save_scan(&scan).await {
        return map_domain_error(e);
    }

    (
        StatusCode::CREATED,
        Json(IngestScanResponse {
            scan,
            topology: snapshot,
            decoys,
        }),
    )
        .into_response()
}

pub async fn get_topology(State(state): State<AppState>) -> Response {
    match state.store.get_topology().await {
        Some(snapshot) => (StatusCode::OK, Json(snapshot)).into_response(),
        None => api_error(StatusCode::NOT_FOUND, "no topology snapshot available"),
    }
}

pub async fn list_decoys(State(state): State<AppState>) -> Response {
    match state.store.list_decoys().await {
        Ok(decoys) => (StatusCode::OK, Json(decoys)).into_response(),
        Err(e) => map_domain_error(e),
    }
}

pub async fn deploy_decoy(
    State(state): State<AppState>,
    Json(req): Json<DeployDecoyRequest>,
) -> Response {
    let task = DecoyTask {
        decoy_id: format!("decoy-{}", &Uuid::new_v4().to_string()[..8]),
        template: req.template,
        target_choke_node_id: req.target_choke_node_id,
        bind_host: state.config.decoy_bind_host.clone(),
        bind_port: req.bind_port.unwrap_or_else(|| req.template.default_port()),
        status: DecoyStatus::PendingDeploy,
        container_id: None,
        created_at: Utc::now(),
    };

    match state.store.upsert_decoy(&task).await {
        Ok(()) => (StatusCode::CREATED, Json(task)).into_response(),
        Err(e) => map_domain_error(e),
    }
}

pub async fn teardown_decoy(
    State(state): State<AppState>,
    Path(decoy_id): Path<String>,
) -> Response {
    let existing = match state.store.list_decoys().await {
        Ok(items) => items.into_iter().find(|d| d.decoy_id == decoy_id),
        Err(e) => return map_domain_error(e),
    };

    let Some(mut task) = existing else {
        return api_error(StatusCode::NOT_FOUND, "decoy not found");
    };

    task.status = DecoyStatus::TornDown;
    match state.store.upsert_decoy(&task).await {
        Ok(()) => (StatusCode::OK, Json(task)).into_response(),
        Err(e) => map_domain_error(e),
    }
}
