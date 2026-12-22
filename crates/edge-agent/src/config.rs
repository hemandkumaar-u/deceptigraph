use std::env;
use std::time::Duration;

use anyhow::{Context, Result};
use shared_core::DecoyTemplate;

#[derive(Debug, Clone)]
pub struct AgentConfig {
    pub firebase_project_id: String,
    #[cfg_attr(not(unix), allow(dead_code))]
    pub docker_socket: String,
    pub poll_interval: Duration,
    pub memory_limit_bytes: i64,
    pub network_mode: String,
    pub ssh_image: String,
    pub admin_image: String,
    pub pg_image: String,
}

impl AgentConfig {
    pub fn from_env() -> Result<Self> {
        let firebase_project_id = env::var("FIREBASE_PROJECT_ID")
            .or_else(|_| env::var("GOOGLE_CLOUD_PROJECT"))
            .context("FIREBASE_PROJECT_ID or GOOGLE_CLOUD_PROJECT must be set")?;

        let docker_socket =
            env::var("DOCKER_SOCKET").unwrap_or_else(|_| "/var/run/docker.sock".to_string());

        let poll_ms = env::var("POLL_INTERVAL_MS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(2000);

        let memory_limit_bytes = env::var("CONTAINER_MEMORY_LIMIT_BYTES")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(128 * 1024 * 1024);

        let network_mode = env::var("DECOY_NETWORK").unwrap_or_else(|_| "bridge".to_string());

        let ssh_image = env::var("HONEYPOT_SSH_IMAGE")
            .unwrap_or_else(|_| "deceptigraph/ssh-cowrie:latest".to_string());
        let admin_image = env::var("HONEYPOT_ADMIN_IMAGE")
            .unwrap_or_else(|_| "deceptigraph/mock-admin-api:latest".to_string());
        let pg_image = env::var("HONEYPOT_PG_IMAGE")
            .unwrap_or_else(|_| "deceptigraph/fake-postgres:latest".to_string());

        Ok(Self {
            firebase_project_id,
            docker_socket,
            poll_interval: Duration::from_millis(poll_ms),
            memory_limit_bytes,
            network_mode,
            ssh_image,
            admin_image,
            pg_image,
        })
    }

    pub fn image_for(&self, template: DecoyTemplate) -> &str {
        match template {
            DecoyTemplate::SshCowrie => &self.ssh_image,
            DecoyTemplate::MockAdminApi => &self.admin_image,
            DecoyTemplate::FakePostgres => &self.pg_image,
        }
    }
}
