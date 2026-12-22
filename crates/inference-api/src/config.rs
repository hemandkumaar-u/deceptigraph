use std::env;
use std::path::PathBuf;

use anyhow::Result;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub port: u16,
    pub model_path: PathBuf,
    pub firebase_project_id: Option<String>,
    pub top_k_paths: usize,
    pub auto_deploy_threshold: f32,
    pub decoy_bind_host: String,
    pub cors_origin: String,
    pub max_scan_bytes: usize,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8080);

        let model_path = env::var("MODEL_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("crates/inference-api/artifacts/deceptigraph.onnx"));

        let firebase_project_id = env::var("FIREBASE_PROJECT_ID")
            .or_else(|_| env::var("GOOGLE_CLOUD_PROJECT"))
            .ok()
            .filter(|v| !v.trim().is_empty());

        let top_k_paths = env::var("TOP_K_PATHS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3);

        let auto_deploy_threshold = env::var("AUTO_DEPLOY_THRESHOLD")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.65);

        let decoy_bind_host =
            env::var("DECOY_BIND_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());

        let cors_origin = env::var("CORS_ORIGIN").unwrap_or_else(|_| "*".to_string());

        let max_scan_bytes = env::var("MAX_SCAN_BYTES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(10 * 1024 * 1024);

        Ok(Self {
            port,
            model_path,
            firebase_project_id,
            top_k_paths,
            auto_deploy_threshold,
            decoy_bind_host,
            cors_origin,
            max_scan_bytes,
        })
    }
}
