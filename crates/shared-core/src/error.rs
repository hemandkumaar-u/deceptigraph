use thiserror::Error;

#[derive(Debug, Error)]
pub enum DeceptiError {
    #[error("invalid nmap xml: {0}")]
    XmlParse(String),
    #[error("empty scan topology: no hosts discovered")]
    EmptyTopology,
    #[error("inference error: {0}")]
    Inference(String),
    #[error("store error: {0}")]
    Store(String),
    #[error("container runtime error: {0}")]
    Runtime(String),
    #[error("configuration error: {0}")]
    Config(String),
}

pub type Result<T> = std::result::Result<T, DeceptiError>;
