use thiserror::Error;

#[derive(Error, Debug)]
pub enum FdcError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("API error: {0}")]
    Api(String),

    #[error("Rate limited (429). Retries exhausted.")]
    RateLimited,

    #[error("Food not found: FDC ID {0}")]
    NotFound(u64),

    #[error("Cache error: {0}")]
    Cache(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
