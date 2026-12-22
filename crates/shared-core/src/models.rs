use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeRole {
    Perimeter,
    Workstation,
    JumpHost,
    CrownJewel,
}

impl NodeRole {
    pub fn is_perimeter(self) -> f32 {
        if matches!(self, Self::Perimeter) {
            1.0
        } else {
            0.0
        }
    }

    pub fn is_crown_jewel(self) -> f32 {
        if matches!(self, Self::CrownJewel) {
            1.0
        } else {
            0.0
        }
    }

    pub fn privilege_tier(self) -> f32 {
        match self {
            Self::Perimeter => 0.25,
            Self::Workstation => 0.35,
            Self::JumpHost => 0.72,
            Self::CrownJewel => 0.90,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EdgeRelation {
    CanReach,
    ExploitableVia,
    HasAdminOn,
    StoresCredsFor,
}

impl EdgeRelation {
    pub fn feature_flags(self) -> [f32; 3] {
        match self {
            Self::ExploitableVia => [1.0, 0.0, 0.0],
            Self::HasAdminOn => [0.0, 1.0, 0.0],
            Self::StoresCredsFor => [0.0, 0.0, 1.0],
            Self::CanReach => [0.0, 0.0, 0.0],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecoyTemplate {
    SshCowrie,
    MockAdminApi,
    FakePostgres,
}

impl DecoyTemplate {
    pub fn default_port(self) -> u16 {
        match self {
            Self::SshCowrie => 2222,
            Self::MockAdminApi => 8088,
            Self::FakePostgres => 5432,
        }
    }

    pub fn container_port(self) -> u16 {
        match self {
            Self::SshCowrie => 2222,
            Self::MockAdminApi => 8080,
            Self::FakePostgres => 5432,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DecoyStatus {
    PendingDeploy,
    Active,
    Failed,
    TornDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyNode {
    pub id: String,
    pub ip: String,
    pub hostname: String,
    pub role: NodeRole,
    pub open_ports: Vec<u16>,
    pub max_cvss: f32,
    pub criticality: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyEdge {
    pub id: String,
    pub source: String,
    pub target: String,
    pub relation: EdgeRelation,
    pub protocol: String,
    pub risk_score: f32,
    pub is_critical_path: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CriticalPath {
    pub path_id: String,
    pub node_ids: Vec<String>,
    pub aggregate_risk: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologySnapshot {
    pub updated_at: DateTime<Utc>,
    pub nodes: Vec<TopologyNode>,
    pub edges: Vec<TopologyEdge>,
    pub critical_paths: Vec<CriticalPath>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecoyTask {
    pub decoy_id: String,
    pub template: DecoyTemplate,
    pub target_choke_node_id: String,
    pub bind_host: String,
    pub bind_port: u16,
    pub status: DecoyStatus,
    pub container_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntrusionEvent {
    pub event_id: String,
    pub decoy_id: String,
    pub attacker_ip: String,
    pub protocol: String,
    pub credentials_tried: Vec<String>,
    pub payload: String,
    pub severity: Severity,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRecord {
    pub scan_id: String,
    pub node_count: usize,
    pub edge_count: usize,
    pub critical_path_count: usize,
    pub dispatched_decoys: usize,
    pub ingested_at: DateTime<Utc>,
}
