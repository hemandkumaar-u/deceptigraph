use std::path::Path;
use std::sync::{Arc, Mutex};

use ndarray::{Array2, Ix1};
use ort::environment::Environment;
use ort::session::Session;
use ort::value::Tensor;
use shared_core::{DeceptiError, Result};

#[derive(Clone)]
pub struct RiskScorer {
    session: Arc<Mutex<Session>>,
}

impl RiskScorer {
    pub fn load(env: &Environment, model_path: &Path) -> Result<Self> {
        let session = Session::builder(env)
            .map_err(|e| DeceptiError::Inference(e.to_string()))?
            .with_intra_threads(2)
            .map_err(|e| DeceptiError::Inference(e.to_string()))?
            .commit_from_file(model_path)
            .map_err(|e| DeceptiError::Inference(e.to_string()))?;

        Ok(Self {
            session: Arc::new(Mutex::new(session)),
        })
    }

    pub fn score_edges(
        &self,
        node_features: Array2<f32>,
        edge_index: Array2<i64>,
        edge_features: Array2<f32>,
    ) -> Result<Vec<f32>> {
        let edge_count = edge_features.nrows();
        if edge_count == 0 {
            return Ok(Vec::new());
        }

        let x_tensor =
            Tensor::from_array(node_features).map_err(|e| DeceptiError::Inference(e.to_string()))?;
        let idx_tensor =
            Tensor::from_array(edge_index).map_err(|e| DeceptiError::Inference(e.to_string()))?;
        let attr_tensor =
            Tensor::from_array(edge_features).map_err(|e| DeceptiError::Inference(e.to_string()))?;

        let mut session = self
            .session
            .lock()
            .map_err(|_| DeceptiError::Inference("model session lock poisoned".to_string()))?;

        let outputs = session
            .run(ort::inputs![
                "x" => x_tensor,
                "edge_index" => idx_tensor,
                "edge_attr" => attr_tensor
            ])
            .map_err(|e| DeceptiError::Inference(e.to_string()))?;

        let arr = outputs["risk_scores"]
            .try_extract_array::<f32>()
            .map_err(|e| DeceptiError::Inference(e.to_string()))?;

        let scores = arr
            .into_dimensionality::<Ix1>()
            .map_err(|e| DeceptiError::Inference(e.to_string()))?
            .iter()
            .map(|v| v.clamp(1e-6, 1.0))
            .collect();

        Ok(scores)
    }
}
