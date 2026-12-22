mod config;
mod docker_mgr;
mod log_shipper;
mod watcher;

use std::path::PathBuf;

use anyhow::Result;
use firestore::{FirestoreDb, FirestoreDbOptions};
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::config::AgentConfig;
use crate::docker_mgr::DockerManager;
use crate::watcher::DecoyWatcher;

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

    let config = AgentConfig::from_env()?;
    let creds = std::env::var("GOOGLE_APPLICATION_CREDENTIALS")
        .ok()
        .filter(|v| !v.trim().is_empty());
    let db = match creds {
        Some(path) => {
            FirestoreDb::with_options_service_account_key_file(
                FirestoreDbOptions::new(config.firebase_project_id.clone()),
                PathBuf::from(path),
            )
            .await?
        }
        None => FirestoreDb::new(config.firebase_project_id.clone()).await?,
    };
    let docker = DockerManager::connect(config.clone())?;

    info!(
        project = %config.firebase_project_id,
        memory_limit = config.memory_limit_bytes,
        "edge-agent started"
    );

    let mut watcher = DecoyWatcher::new(db, docker, config);
    watcher.run().await
}
