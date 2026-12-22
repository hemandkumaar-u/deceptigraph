use std::collections::HashMap;

use anyhow::Result;
use firestore::FirestoreDb;
use shared_core::{DecoyStatus, DecoyTask};
use tokio::task::JoinHandle;
use tracing::{error, info};

use crate::config::AgentConfig;
use crate::docker_mgr::DockerManager;
use crate::log_shipper::spawn_log_shipper;

pub struct DecoyWatcher {
    db: FirestoreDb,
    docker: DockerManager,
    config: AgentConfig,
    shippers: HashMap<String, JoinHandle<()>>,
}

impl DecoyWatcher {
    pub fn new(db: FirestoreDb, docker: DockerManager, config: AgentConfig) -> Self {
        Self {
            db,
            docker,
            config,
            shippers: HashMap::new(),
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        let mut ticker = tokio::time::interval(self.config.poll_interval);
        loop {
            ticker.tick().await;
            if let Err(err) = self.reconcile_once().await {
                error!(error = %err, "reconcile iteration failed");
            }
        }
    }

    async fn reconcile_once(&mut self) -> Result<()> {
        let tasks: Vec<DecoyTask> = self
            .db
            .fluent()
            .select()
            .from("decoys")
            .obj()
            .query()
            .await?;

        for mut task in tasks {
            match task.status {
                DecoyStatus::PendingDeploy => {
                    info!(decoy_id = %task.decoy_id, template = ?task.template, "deploying decoy container");
                    match self.docker.deploy_decoy(&task).await {
                        Ok(container_id) => {
                            task.status = DecoyStatus::Active;
                            task.container_id = Some(container_id.clone());
                            self.update_task(&task).await?;
                            let handle = spawn_log_shipper(
                                self.docker.clone(),
                                self.db.clone(),
                                task.decoy_id.clone(),
                                container_id,
                            );
                            self.shippers.insert(task.decoy_id.clone(), handle);
                        }
                        Err(err) => {
                            error!(error = %err, decoy_id = %task.decoy_id, "failed to deploy decoy");
                            task.status = DecoyStatus::Failed;
                            self.update_task(&task).await?;
                        }
                    }
                }
                DecoyStatus::Active => {
                    if let Some(container_id) = task.container_id.clone() {
                        if !self.shippers.contains_key(&task.decoy_id) {
                            let handle = spawn_log_shipper(
                                self.docker.clone(),
                                self.db.clone(),
                                task.decoy_id.clone(),
                                container_id,
                            );
                            self.shippers.insert(task.decoy_id.clone(), handle);
                        }
                    }
                }
                DecoyStatus::TornDown => {
                    if let Some(handle) = self.shippers.remove(&task.decoy_id) {
                        handle.abort();
                    }
                    if let Some(container_id) = task.container_id.take() {
                        info!(decoy_id = %task.decoy_id, container_id = %container_id, "tearing down decoy");
                        self.docker.teardown_decoy(&container_id).await?;
                        self.update_task(&task).await?;
                    }
                }
                DecoyStatus::Failed => {}
            }
        }

        Ok(())
    }

    async fn update_task(&self, task: &DecoyTask) -> Result<()> {
        self.db
            .fluent()
            .update()
            .in_col("decoys")
            .document_id(&task.decoy_id)
            .object(task)
            .execute::<DecoyTask>()
            .await?;
        Ok(())
    }
}
