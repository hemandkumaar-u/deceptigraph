pub mod error;
pub mod models;

pub use error::{DeceptiError, Result};
pub use models::{
    CriticalPath, DecoyStatus, DecoyTask, DecoyTemplate, EdgeRelation, IntrusionEvent,
    NodeRole, ScanRecord, Severity, TopologyEdge, TopologyNode, TopologySnapshot,
};
