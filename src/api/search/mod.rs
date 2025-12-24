mod display;
pub mod errors;
pub mod types;

use serde::Deserialize;

use crate::api::auth::session::ApiClient;
use crate::api::domain::{Album, Pagination, Track};
use crate::api::handle_response;
use crate::api::search::types::SearchType;
use crate::api::{
    domain::Discography,
    search::{errors::SearchError, types::SearchOutput},
};

#[derive(Debug, Deserialize)]
struct RawSearchResponse {
    albums: Option<Vec<Album>>,
    tracks: Option<Vec<Track>>,
    #[serde(default)]
    pagination: Pagination,
}

pub trait SearchProvider {
    async fn search(&self, query: &str, st: SearchType) -> Result<SearchOutput, SearchError>;
}

impl SearchProvider for ApiClient {
    async fn search(&self, query: &str, st: SearchType) -> Result<SearchOutput, SearchError> {
        match st {
            SearchType::Track => Ok(SearchOutput::Tracks(self.search_tracks(query).await?)),
            SearchType::Album => Ok(SearchOutput::Albums(self.search_albums(query).await?)),
            SearchType::Artist => Ok(SearchOutput::Artist(
                self.search_discography_from_query(query).await?,
            )),
            SearchType::All => {
                let tracks = self.search_tracks(query).await?;
                let albums = self.search_albums(query).await?;
                let artist_id = Self::extract_artist_id(&tracks)?;
                let discography = self.call_discography_api(artist_id).await?;
                Ok(SearchOutput::All {
                    tracks,
                    albums,
                    discography,
                })
            }
        }
    }
}

trait InternalSearchUtils {
    async fn search_tracks(&self, query: &str) -> Result<Vec<Track>, SearchError>;
    async fn search_albums(&self, query: &str) -> Result<Vec<Album>, SearchError>;
    async fn search_discography_from_query(&self, query: &str) -> Result<Discography, SearchError>;
    async fn call_search_api(
        &self,
        query: &str,
        kind: &str,
    ) -> Result<RawSearchResponse, SearchError>;
    async fn call_discography_api(&self, id: u64) -> Result<Discography, SearchError>;

    fn extract_artist_id(tracks: &[Track]) -> Result<u64, SearchError> {
        tracks
            .first()
            .map(|t| t.artist_id)
            .ok_or(SearchError::MissingData)
    }
}

impl InternalSearchUtils for ApiClient {
    async fn search_tracks(&self, query: &str) -> Result<Vec<Track>, SearchError> {
        let response = self.call_search_api(query, "track").await?;
        response.tracks.ok_or(SearchError::MissingData)
    }

    async fn search_albums(&self, query: &str) -> Result<Vec<Album>, SearchError> {
        let response = self.call_search_api(query, "album").await?;
        response.albums.ok_or(SearchError::MissingData)
    }

    fn extract_artist_id(tracks: &[Track]) -> Result<u64, SearchError> {
        tracks
            .first()
            .map(|t| t.artist_id)
            .ok_or(SearchError::MissingData)
    }

    async fn search_discography_from_query(&self, query: &str) -> Result<Discography, SearchError> {
        let tracks = self.search_tracks(query).await?;
        let artist_id = Self::extract_artist_id(&tracks)?;
        self.call_discography_api(artist_id).await
    }

    async fn call_search_api(
        &self,
        query: &str,
        search_type: &str,
    ) -> Result<RawSearchResponse, SearchError> {
        let url = format!("{}/api/search", self.base_url,);

        let response = self
            .client
            .get(&url)
            .query(&[("q", query), ("type", search_type)])
            .send()
            .await?;

        handle_response(response).await
    }

    async fn call_discography_api(&self, artist_id: u64) -> Result<Discography, SearchError> {
        let url = format!("{}/api/discography", self.base_url);
        let response = self
            .client
            .get(&url)
            .query(&[("artistId", artist_id)])
            .send()
            .await?;

        handle_response(response).await
    }
}
