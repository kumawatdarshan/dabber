mod prettyprint;
pub mod schema;

use crate::api::{
    auth::{AuthClient, LoggedIn},
    search::schema::{MusicSearchResponse, RawSearchResponse, SearchType, Searchable},
}; // Removed LoggedIn restriction if possible
use derive_builder::Builder;
use reqwest::Method;
use thiserror::Error;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Error, Debug)]
pub enum SearchError {
    #[error("Request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("API Error {status}: {message}")]
    ApiError { status: u16, message: String },
}

// Helper struct for API error responses
#[derive(Deserialize)]
struct ErrorResponse {
    error: Option<String>,
    message: Option<String>,
}

#[derive(Debug, Serialize, Builder, Default, Clone)]
#[builder(setter(into, strip_option), default)]
pub struct SearchParams {
    /// Search query (Required)
    #[serde(rename = "q")]
    pub query: String,

    /// Type of content to search for
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")] // Add this
    pub search_type: Option<SearchType>,

    /// Number of results (1-50)
    #[serde(skip_serializing_if = "Option::is_none")] // Add this
    pub limit: Option<u8>,
}

// Assuming AuthClient is generic over State, or you can use AuthClient<LoggedIn>
impl AuthClient<LoggedIn> {
    pub async fn search<T: Searchable>(
        &self,
        params: &SearchParams,
    ) -> Result<MusicSearchResponse<T>, SearchError> {
        let url = format!("{}/api/search", self.base_url);

        // We clone params to ensure the 'type' param matches the Generic T.
        // This prevents calling search::<Track> while requesting "type=album".
        let mut strict_params = params.clone();
        // Assuming SearchParams has a public field or setter for type
        // If not, you might need to use your Builder here.
        strict_params.search_type = Some(T::search_type());

        let res = self
            .client
            .request(Method::GET, &url)
            .query(&strict_params)
            .send()
            .await?;

        let status = res.status();

        if status.is_success() {
            // 1. Deserialize into the loose Raw structure
            let raw = res.json::<RawSearchResponse>().await?;
            let pagination = raw.pagination;

            // 2. Extract the data based on T (Track or Album)
            let items = T::from_raw(raw).ok_or_else(|| SearchError::ApiError {
                status: 200, // It was a 200 OK, but data was missing
                message: "API returned success but missing expected data field".to_string(),
            })?;

            // 3. Return the strict Typed response
            Ok(MusicSearchResponse { items, pagination })
        } else {
            // Error handling remains the same...
            let message = res
                .json::<ErrorResponse>()
                .await
                .map(|e| {
                    e.message
                        .or(e.error)
                        .unwrap_or_else(|| "Unknown error".to_string())
                })
                .unwrap_or_else(|_| "Could not parse error response".to_string());

            Err(SearchError::ApiError {
                status: status.as_u16(),
                message,
            })
        }
    }
}
