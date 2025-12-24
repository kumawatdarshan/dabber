// In impl SearchClient

/// Direct binding to /stream
///
/// Returns the raw Response object so the caller can stream the bytes
/// (e.g., using .bytes_stream() or .chunk()).
///
/// Note: We do not parse JSON here because the success response is binary audio.
/// 
pub async fn stream_track(&self, track_id: &str) -> Result<reqwest::Response, SearchError> {
    let url = format!("{}/stream", self.base_url);

    let response = self
        .http_client
        .get(&url)
        .query(&[("trackId", track_id)])
        .send()
        .await?;

    // Check for HTTP errors (4xx, 5xx)
    if !response.status().is_success() {
        // We clone the status because we might consume the body to get the error message
        let status = response.status();

        // Try to parse the error message if it's JSON, otherwise use default
        // We assume error responses are small and still JSON even on the stream endpoint
        let message = response
            .json::<ApiErrorResponse>()
            .await
            .map(|e| e.into_message())
            .unwrap_or_else(|_| "Stream request failed (could not parse error)".to_string());

        return Err(SearchError::ApiError {
            status: status.as_u16(),
            message,
        });
    }

    Ok(response)
}
