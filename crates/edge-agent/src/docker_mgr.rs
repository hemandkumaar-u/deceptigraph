use std::collections::HashMap;

use bollard::container::{
    Config as ContainerConfig, CreateContainerOptions, LogsOptions, RemoveContainerOptions,
    StartContainerOptions, StopContainerOptions,
};
use bollard::models::{HostConfig, PortBinding};
use bollard::Docker;
use futures_util::Stream;
use shared_core::{DecoyTask, DeceptiError, Result};

use crate::config::AgentConfig;

#[derive(Clone)]
pub struct DockerManager {
    docker: Docker,
    config: AgentConfig,
}

impl DockerManager {
    pub fn connect(config: AgentConfig) -> Result<Self> {
        #[cfg(unix)]
        let docker = if config.docker_socket.starts_with('/') {
            Docker::connect_with_socket(&config.docker_socket, 120, bollard::API_DEFAULT_VERSION)
                .map_err(|e| DeceptiError::Runtime(e.to_string()))?
        } else {
            Docker::connect_with_local_defaults()
                .map_err(|e| DeceptiError::Runtime(e.to_string()))?
        };
        #[cfg(not(unix))]
        let docker = Docker::connect_with_local_defaults()
            .map_err(|e| DeceptiError::Runtime(e.to_string()))?;
        Ok(Self { docker, config })
    }

    pub async fn deploy_decoy(&self, task: &DecoyTask) -> Result<String> {
        let container_name = format!("deceptigraph-{}", task.decoy_id);
        let container_port_key = format!("{}/tcp", task.template.container_port());
        let image = self.config.image_for(task.template).to_string();

        let mut port_bindings = HashMap::new();
        port_bindings.insert(
            container_port_key.clone(),
            Some(vec![PortBinding {
                host_ip: Some(task.bind_host.clone()),
                host_port: Some(task.bind_port.to_string()),
            }]),
        );

        let mut exposed_ports = HashMap::new();
        exposed_ports.insert(container_port_key, HashMap::new());

        let host_config = HostConfig {
            memory: Some(self.config.memory_limit_bytes),
            memory_swap: Some(self.config.memory_limit_bytes),
            nano_cpus: Some(500_000_000),
            network_mode: Some(self.config.network_mode.clone()),
            port_bindings: Some(port_bindings),
            auto_remove: Some(false),
            ..Default::default()
        };

        let container_config = ContainerConfig {
            image: Some(image),
            env: Some(vec![format!("DECOY_ID={}", task.decoy_id)]),
            exposed_ports: Some(exposed_ports),
            host_config: Some(host_config),
            attach_stdout: Some(true),
            attach_stderr: Some(true),
            ..Default::default()
        };

        let create_opts = CreateContainerOptions {
            name: container_name.as_str(),
            platform: None,
        };

        let created = self
            .docker
            .create_container(Some(create_opts), container_config)
            .await
            .map_err(|e| DeceptiError::Runtime(e.to_string()))?;

        self.docker
            .start_container(&created.id, None::<StartContainerOptions<String>>)
            .await
            .map_err(|e| DeceptiError::Runtime(e.to_string()))?;

        Ok(created.id)
    }

    pub async fn teardown_decoy(&self, container_id: &str) -> Result<()> {
        let stop_opts = StopContainerOptions { t: 5 };
        let _ = self.docker.stop_container(container_id, Some(stop_opts)).await;

        let remove_opts = RemoveContainerOptions {
            force: true,
            ..Default::default()
        };
        let _ = self
            .docker
            .remove_container(container_id, Some(remove_opts))
            .await;

        Ok(())
    }

    pub fn log_stream(
        &self,
        container_id: &str,
    ) -> impl Stream<Item = std::result::Result<bollard::container::LogOutput, bollard::errors::Error>>
    {
        let opts = LogsOptions::<String> {
            follow: true,
            stdout: true,
            stderr: true,
            tail: "0".to_string(),
            ..Default::default()
        };
        self.docker.logs(container_id, Some(opts))
    }
}
