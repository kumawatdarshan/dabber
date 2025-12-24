use crate::api::{
    auth::session::ApiClient,
    domain::{Album, TrackId},
    handle_response,
    search::errors::SearchError,
};
use anyhow::Context;
use futures_util::StreamExt;
use reqwest::Response;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use thiserror::Error;
use tokio::io::AsyncWriteExt;

use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub enum DownloadEvent {
    AlbumMetadata {
        title: String,
        total_tracks: usize,
    },
    TrackStarted {
        index: usize, // Used to map event to a specific UI bar
        title: String,
        total_bytes: Option<u64>,
    },
    TrackProgress {
        index: usize,
        delta_bytes: u64,
    },
    TrackCompleted {
        index: usize,
    },
}

#[derive(Debug, Error)]
pub enum DownloadError {
    #[error("File system error at '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Network I/O error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("Metadata lookup failed: {0}")]
    Metadata(#[from] SearchError),

    #[error("Invalid destination path: {0}")]
    InvalidPath(PathBuf),

    #[error("Server refused download (Status {0})")]
    ServerError(u16),

    #[error("Album {0} contains no tracks")]
    EmptyAlbum(String),
}

pub trait Downloader {
    /// Download a single track by ID to a specific file path.
    async fn download_track(
        &self,
        track_id: &TrackId,
        destination: &Path,
        index: usize,
        track_title: &str,
        tx: Option<mpsc::Sender<DownloadEvent>>,
    ) -> Result<(), DownloadError>;

    /// Download a full album by ID.
    ///
    /// This will:
    /// 1. Fetch album metadata to get the track list.
    /// 2. Create the destination directory if it doesn't exist.
    /// 3. Download all tracks in parallel (up to 4 concurrent downloads).
    async fn download_album(
        &self,
        album_id: &str,
        tx: Option<mpsc::Sender<DownloadEvent>>,
    ) -> Result<(), DownloadError>;
}

#[derive(Debug, Deserialize)]
pub struct AlbumResponse {
    pub album: Album,
}

#[derive(Debug, Deserialize)]
pub struct StreamResponse {
    url: String,
}

impl ApiClient {
    async fn get_album_data(&self, album_id: &str) -> Result<AlbumResponse, SearchError> {
        let url = format!("{}/api/album", self.base_url);
        let response = self
            .client
            .get(&url)
            .query(&[("albumId", album_id)])
            .send()
            .await?;

        handle_response(response).await
    }

    async fn get_track_dl_link(&self, track_id: &TrackId) -> Result<Response, reqwest::Error> {
        let url = format!("{}/api/stream?trackId={}", self.base_url, track_id);
        let response = self.client.get(&url).send().await?;

        // if !response.status().is_success() {
        //     return Err(DownloadError::ServerError(response.status().as_u16()));
        // }
        let res = handle_response::<StreamResponse>(response)
            .await
            .context("Failed to parse as StreamResponse")
            .unwrap();

        let dl_url = res.url;

        self.client.get(dl_url).send().await
    }
}

use tokio::fs::File;

// Helper to allow generic sending without cluttering logic code
async fn report(tx: &Option<mpsc::Sender<DownloadEvent>>, event: DownloadEvent) {
    if let Some(tx) = tx {
        let _ = tx.send(event).await; // Ignore errors if receiver dropped
    }
}

impl Downloader for ApiClient {
    // Add tx argument
    async fn download_album(
        &self,
        album_id: &str,
        tx: Option<mpsc::Sender<DownloadEvent>>,
    ) -> Result<(), DownloadError> {
        let album = self.get_album_data(album_id).await?.album;

        let tracks = album
            .tracks
            .ok_or_else(|| DownloadError::EmptyAlbum(album.title.clone()))?;
        if tracks.is_empty() {
            return Err(DownloadError::EmptyAlbum(album.title));
        }

        // 1. Report Album Metadata
        report(
            &tx,
            DownloadEvent::AlbumMetadata {
                title: album.title.clone(),
                total_tracks: tracks.len(),
            },
        )
        .await;

        let destination_dir = Path::new(".").join(album.artist).join(&album.title);
        ensure_directory(&destination_dir).await?;

        const CONCURRENCY_LIMIT: usize = 5;

        // 2. Iterate with Progress Hook
        let download_futures = futures_util::stream::iter(tracks.into_iter())
            .enumerate()
            .map(|(idx, track)| {
                let dir = destination_dir.to_path_buf();
                let client = self;
                let tx_clone = tx.clone(); // Clone sender for each task

                async move {
                    let filename = format!("{:02} - {}.mp3", idx + 1, track.title);
                    let file_path = dir.join(filename);

                    // Pass the index and sender down
                    client
                        .download_track(&track.id, &file_path, idx, &track.title, tx_clone)
                        .await?;
                    Ok(file_path)
                }
            })
            .buffer_unordered(CONCURRENCY_LIMIT);

        let results: Vec<Result<PathBuf, DownloadError>> = download_futures.collect().await;

        // Simple error check
        for res in results {
            res?;
        }
        Ok(())
    }

    async fn download_track(
        &self,
        track_id: &TrackId,
        destination: &Path,
        index: usize,      // Added for UI mapping
        track_title: &str, // Added for UI display
        tx: Option<mpsc::Sender<DownloadEvent>>,
    ) -> Result<(), DownloadError> {
        let sanitized_filename =
            sanitize_filename::sanitize(destination.file_name().unwrap().to_str().unwrap());
        let sanitized_path = destination.with_file_name(sanitized_filename);
        ensure_directory(sanitized_path.parent().unwrap()).await?;

        let response = self.get_track_dl_link(track_id).await?;
        let total_bytes = response.content_length();

        // Report Track Start
        report(
            &tx,
            DownloadEvent::TrackStarted {
                index,
                title: track_title.to_string(),
                total_bytes,
            },
        )
        .await;

        // Save with progress reporting
        streaming_save(&sanitized_path, response, index, tx.clone()).await?;

        // Report Completion
        report(&tx, DownloadEvent::TrackCompleted { index }).await;

        Ok(())
    }
}

// Custom streaming save to capture progress
async fn streaming_save(
    path: &Path,
    mut response: reqwest::Response,
    index: usize,
    tx: Option<mpsc::Sender<DownloadEvent>>,
) -> Result<(), DownloadError> {
    let mut file = File::create(path).await.map_err(|e| DownloadError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| DownloadError::Network(e))?
    {
        file.write_all(&chunk)
            .await
            .map_err(|e| DownloadError::Io {
                path: path.to_path_buf(),
                source: e,
            })?;

        // Report incremental bytes
        report(
            &tx,
            DownloadEvent::TrackProgress {
                index,
                delta_bytes: chunk.len() as u64,
            },
        )
        .await;
    }
    Ok(())
}

// async fn streaming_save(
//     destination: &Path,
//     response: reqwest::Response,
// ) -> Result<(), DownloadError> {
//     let mut file = tokio::fs::File::create(destination)
//         .await
//         .map_err(|e| DownloadError::Io {
//             path: destination.to_path_buf(),
//             source: e,
//         })?;

//     let mut stream = response.bytes_stream();
//     while let Some(chunk_result) = stream.next().await {
//         let chunk = chunk_result?;
//         file.write_all(&chunk)
//             .await
//             .map_err(|e| DownloadError::Io {
//                 path: destination.to_path_buf(),
//                 source: e,
//             })?;
//     }

//     file.flush().await.map_err(|e| DownloadError::Io {
//         path: destination.to_path_buf(),
//         source: e,
//     })?;
//     Ok(())
// }

async fn ensure_directory(path: &Path) -> Result<(), DownloadError> {
    if !path.exists() {
        tokio::fs::create_dir_all(path)
            .await
            .map_err(|e| DownloadError::Io {
                path: path.to_path_buf(),
                source: e,
            })?;
    }
    Ok(())
}
