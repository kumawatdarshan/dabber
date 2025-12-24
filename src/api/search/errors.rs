use serde::Deserialize;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SearchError {
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("API error (status {status}): {message}")]
    ApiError { status: u16, message: String },

    #[error("Response missing expected data field: ")]
    MissingData,

    #[error("{0}")]
    InvalidRequest(String),
}

#[derive(Deserialize)]
pub struct ApiErrorResponse {
    error: Option<String>,
    message: Option<String>,
}

impl ApiErrorResponse {
    pub fn into_message(self) -> String {
        self.message
            .or(self.error)
            .unwrap_or_else(|| "Unknown error".to_string())
    }
}
