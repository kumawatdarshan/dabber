mod display;
pub mod errors;
pub mod types;

use serde::Deserialize;

use crate::api::domain::{Album, Pagination, Track};
use crate::api::search::types::SearchType;
use crate::api::{
    domain::Discography,
    search::{
        errors::{ApiErrorResponse, SearchError},
        types::SearchOutput,
    },
};

#[derive(Debug, Deserialize)]
struct RawSearchResponse {
    albums: Option<Vec<Album>>,
    tracks: Option<Vec<Track>>,
    #[serde(default)]
    pagination: Pagination,
}

pub struct SearchClient {
    pub base_url: String,
    pub http_client: reqwest::Client,
}

impl SearchClient {
    pub async fn search(
        &self,
        query: &str,
        search_type: SearchType,
    ) -> Result<SearchOutput, SearchError> {
        match search_type {
            SearchType::Track => {
                let response = self.call_search_api(query, "track").await?;
                let tracks = response.tracks.ok_or(SearchError::MissingData)?;
                Ok(SearchOutput::Tracks(tracks))
            }

            SearchType::Album => {
                let response = self.call_search_api(query, "album").await?;
                let albums = response.albums.ok_or(SearchError::MissingData)?;
                Ok(SearchOutput::Albums(albums))
            }

            SearchType::Artist => {
                let response = self.call_search_api(query, "track").await?;
                let tracks = response.tracks.ok_or(SearchError::MissingData)?;

                let artist_id = tracks
                    .first()
                    .map(|t| t.artist_id)
                    .ok_or(SearchError::MissingData)?;

                let discography = self.call_discography_api(artist_id).await?;
                Ok(SearchOutput::Artists(discography))
            }

            SearchType::All => {
                let track_response = self.call_search_api(query, "track").await?;
                let tracks = track_response.tracks.ok_or(SearchError::MissingData)?;

                let artist_id = tracks
                    .first()
                    .map(|t| t.artist_id)
                    .ok_or(SearchError::MissingData)?;

                let discography = self.call_discography_api(artist_id).await?;

                let album_response = self.call_search_api(query, "album").await?;
                let albums = album_response.albums.ok_or(SearchError::MissingData)?;

                Ok(SearchOutput::All {
                    tracks,
                    albums,
                    discography,
                })
            }
        }
    }

    async fn call_search_api(
        &self,
        query: &str,
        search_type: &str,
    ) -> Result<RawSearchResponse, SearchError> {
        let url = format!("{}/api/search", self.base_url);

        let params = vec![("q", query.to_string()), ("type", search_type.to_string())];

        let response = self.http_client.get(&url).query(&params).send().await?;

        self.handle_response(response).await
    }

    async fn call_discography_api(&self, artist_id: u64) -> Result<Discography, SearchError> {
        let url = format!("{}/api/discography", self.base_url);

        let response = self
            .http_client
            .get(&url)
            .query(&[("artistId", artist_id)])
            .send()
            .await?;

        self.handle_response(response).await
    }

    async fn handle_response<T: serde::de::DeserializeOwned>(
        &self,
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
}
