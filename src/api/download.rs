use crate::api::auth::{AuthClient, LoggedIn};
use futures_util::StreamExt;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DownloadError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Server returned error: {0}")]
    ServerError(u16),
    #[error("Target directory does not exist")]
    InvalidPath,
}

impl AuthClient<LoggedIn> {
    /// Downloads a file from the given `endpoint` and saves it to `destination`.
    ///
    /// This uses a stream to ensure low memory usage even for large files.
    pub async fn download_file(
        &self,
        endpoint: &str,
        destination: &Path,
    ) -> Result<(), DownloadError> {
        // 1. Validate destination directory
        if let Some(parent) = destination.parent()
            && !parent.exists()
        {
            return Err(DownloadError::InvalidPath);
        }

        // 2. Initiate Request
        let url = format!("{}{}", self.base_url, endpoint);
        let res = self.client.get(&url).send().await?;

        // 3. Check Status
        if !res.status().is_success() {
            return Err(DownloadError::ServerError(res.status().as_u16()));
        }

        // 4. Create File
        // Using std::fs::File inside the loop with async writing can be blocking.
        // For max performance in async, we usually use tokio::fs::File,
        // but std::fs is acceptable if the file isn't massive or concurrency is low.
        // Below is the robust `tokio` implementation.
        let mut file = tokio::fs::File::create(destination).await?;

        // 5. Stream Content
        let mut stream = res.bytes_stream();

        while let Some(chunk_result) = stream.next().await {
            let chunk = chunk_result.map_err(DownloadError::Network)?;
            tokio::io::AsyncWriteExt::write_all(&mut file, &chunk).await?;
        }

        // 6. Ensure flush
        tokio::io::AsyncWriteExt::flush(&mut file).await?;

        Ok(())
    }
}
