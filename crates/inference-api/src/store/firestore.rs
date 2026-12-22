use std::path::PathBuf;
use std::sync::Arc;

use firestore::{FirestoreDb, FirestoreDbOptions};
use shared_core::{DecoyTask, DeceptiError, Result, ScanRecord, TopologySnapshot};
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct StateStore {
    db: Option<FirestoreDb>,
    latest_topology: Arc<RwLock<Option<TopologySnapshot>>>,
    decoys: Arc<RwLock<Vec<DecoyTask>>>,
}

impl StateStore {
    pub async fn connect(project_id: Option<String>) -> Result<Self> {
        let db = match project_id {
            Some(pid) => {
                let creds = std::env::var("GOOGLE_APPLICATION_CREDENTIALS")
                    .ok()
                    .filter(|v| !v.trim().is_empty());
                let client = match creds {
                    Some(path) => FirestoreDb::with_options_service_account_key_file(
                        FirestoreDbOptions::new(pid),
                        PathBuf::from(path),
                    )
                    .await
                    .map_err(|e| DeceptiError::Store(e.to_string()))?,
                    None => FirestoreDb::new(pid)
                        .await
                        .map_err(|e| DeceptiError::Store(e.to_string()))?,
                };
                Some(client)
            }
            None => None,
        };

        Ok(Self {
            db,
            latest_topology: Arc::new(RwLock::new(None)),
            decoys: Arc::new(RwLock::new(Vec::new())),
        })
    }

    pub async fn save_topology(&self, snapshot: &TopologySnapshot) -> Result<()> {
        *self.latest_topology.write().await = Some(snapshot.clone());
        if let Some(db) = &self.db {
            db.fluent()
                .update()
                .in_col("topology")
                .document_id("current")
                .object(snapshot)
                .execute::<TopologySnapshot>()
                .await
                .map_err(|e| DeceptiError::Store(e.to_string()))?;
        }
        Ok(())
    }

    pub async fn save_scan(&self, record: &ScanRecord) -> Result<()> {
        if let Some(db) = &self.db {
            db.fluent()
                .update()
                .in_col("scans")
                .document_id(&record.scan_id)
                .object(record)
                .execute::<ScanRecord>()
                .await
                .map_err(|e| DeceptiError::Store(e.to_string()))?;
        }
        Ok(())
    }

    pub async fn upsert_decoy(&self, task: &DecoyTask) -> Result<()> {
        {
            let mut list = self.decoys.write().await;
            if let Some(existing) = list.iter_mut().find(|d| d.decoy_id == task.decoy_id) {
                *existing = task.clone();
            } else {
                list.push(task.clone());
            }
        }
        if let Some(db) = &self.db {
            db.fluent()
                .update()
                .in_col("decoys")
                .document_id(&task.decoy_id)
                .object(task)
                .execute::<DecoyTask>()
                .await
                .map_err(|e| DeceptiError::Store(e.to_string()))?;
        }
        Ok(())
    }

    pub async fn list_decoys(&self) -> Result<Vec<DecoyTask>> {
        if let Some(db) = &self.db {
            let docs: Vec<DecoyTask> = db
                .fluent()
                .select()
                .from("decoys")
                .obj()
                .query()
                .await
                .map_err(|e| DeceptiError::Store(e.to_string()))?;
            return Ok(docs);
        }
        Ok(self.decoys.read().await.clone())
    }

    pub async fn get_topology(&self) -> Option<TopologySnapshot> {
        self.latest_topology.read().await.clone()
    }

    pub fn is_firestore_connected(&self) -> bool {
        self.db.is_some()
    }
}
