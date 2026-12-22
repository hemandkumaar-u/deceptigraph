use chrono::{DateTime, Utc};
use firestore::FirestoreDb;
use futures_util::StreamExt;
use serde::Deserialize;
use shared_core::{IntrusionEvent, Severity};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::docker_mgr::DockerManager;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawHoneypotLog {
    attacker_ip: String,
    protocol: String,
    #[serde(default)]
    credentials_tried: Vec<String>,
    #[serde(default)]
    payload: String,
    severity: Option<Severity>,
    timestamp: Option<DateTime<Utc>>,
}

pub fn spawn_log_shipper(
    docker: DockerManager,
    db: FirestoreDb,
    decoy_id: String,
    container_id: String,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut stream = docker.log_stream(&container_id);
        let mut buffer = String::new();

        while let Some(chunk) = stream.next().await {
            match chunk {
                Ok(output) => {
                    buffer.push_str(&output.to_string());
                    while let Some(newline_pos) = buffer.find('\n') {
                        let line = buffer[..newline_pos].trim().to_string();
                        buffer.drain(..=newline_pos);
                        if line.is_empty() {
                            continue;
                        }
                        if let Ok(raw) = serde_json::from_str::<RawHoneypotLog>(&line) {
                            let event = IntrusionEvent {
                                event_id: format!("evt-{}", &Uuid::new_v4().to_string()[..12]),
                                decoy_id: decoy_id.clone(),
                                attacker_ip: raw.attacker_ip,
                                protocol: raw.protocol,
                                credentials_tried: raw.credentials_tried,
                                payload: raw.payload,
                                severity: raw.severity.unwrap_or(Severity::High),
                                timestamp: raw.timestamp.unwrap_or_else(Utc::now),
                            };
                            if let Err(err) = db
                                .fluent()
                                .update()
                                .in_col("intrusion_logs")
                                .document_id(&event.event_id)
                                .object(&event)
                                .execute::<IntrusionEvent>()
                                .await
                            {
                                error!(error = %err, decoy_id = %decoy_id, "failed to persist intrusion event");
                            } else {
                                info!(event_id = %event.event_id, decoy_id = %decoy_id, "shipped intrusion event");
                            }
                        } else {
                            warn!(decoy_id = %decoy_id, raw = %line, "ignored non-json honeypot line");
                        }
                    }
                }
                Err(err) => {
                    warn!(error = %err, decoy_id = %decoy_id, "docker log stream ended with error");
                    break;
                }
            }
        }
    })
}
