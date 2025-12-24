use thiserror::Error;

#[derive(Error, Debug)]
pub enum SessionStoreError {
    #[error("Failed to perform IO operation on session file")]
    Io(#[from] std::io::Error),
    #[error("Failed to parse/serialize cookie data")]
    Serialization(#[from] serde_json::Error),
    // #[error("Unexpected error in session store: {0}")]
    // Unknown(String),
}

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("Invalid credentials")]
    InvalidCredentials,
    #[error("Session invalid or expired")]
    SessionExpired,
    #[error("Session storage failed: {0}")]
    Store(#[from] SessionStoreError),
    #[error("Server returned error: {0}")]
    ServerError(u16),
    #[error("Unknown error: {0}")]
    Unknown(String),
}
