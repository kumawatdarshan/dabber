use serde::Deserialize;

use crate::api::search::errors::SearchError;

pub(crate) mod auth;
pub(crate) mod domain;
pub(crate) mod download;
pub(crate) mod search;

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

async fn handle_response<T: serde::de::DeserializeOwned>(
    response: reqwest::Response,
) -> Result<T, SearchError> {
    let status = response.status();
    let body = response.text().await?; // consume ONCE

    if !status.is_success() {
        let message = serde_json::from_str::<ApiErrorResponse>(&body)
            .map(|e| e.into_message())
            .unwrap_or_else(|_| body);

        return Err(SearchError::ApiError {
            status: status.as_u16(),
            message,
        });
    }

    serde_json::from_str::<T>(&body).map_err(|err| {
        eprintln!("Deserialization failed.");
        eprintln!("Body:\n{}", body);
        eprintln!("Error: {}", err);

        SearchError::InvalidRequest(format!("Failed to deserialize response: {}", err))
    })
}
