use clap::ValueEnum;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[derive(Debug, Deserialize, Serialize, Default, Clone, ValueEnum)]
#[serde(rename_all = "lowercase")]
#[clap(rename_all = "lowercase")]
pub enum SearchType {
    #[default]
    Track,
    Album,
}

// #[derive(Debug, Serialize, Deserialize)]
// #[serde(rename_all = "camelCase")]
// pub struct MusicSearchResponse {
//     pub albums: Option<Vec<Album>>,
//     pub tracks: Option<Vec<Track>>,
//     pub pagination: Pagination,
// }

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub release_date: String,
    pub genre: String,
    pub cover: String,
    pub track_count: u32,
    pub audio_quality: AudioQuality,
    pub label: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TrackId {
    String(String),
    Integer(u64),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: TrackId,
    pub title: String,
    pub artist: String,
    pub artist_id: u64,
    pub album_title: String,
    pub album_cover: String,
    pub album_id: String,
    pub release_date: String,
    pub genre: String,
    pub duration: u32,
    pub audio_quality: AudioQuality,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct AudioQuality {
    pub maximum_bit_depth: u32,
    pub maximum_sampling_rate: f64,
    pub is_hi_res: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Pagination {
    pub offset: u32,
    pub limit: u32,
    pub total: u32,
    pub has_more: bool,
    pub loaded: Option<u32>,
    pub returned: Option<u32>,
}

// 1. The Strict, Typestate Response
// T determines whether this holds Tracks or Albums. No Options needed.
#[derive(Debug, Serialize, Deserialize)]
pub struct MusicSearchResponse<T> {
    pub items: Vec<T>,
    pub pagination: Pagination,
}

// 2. The Intermediate "Raw" DTO
// We use this internally to catch the loose JSON from the API
#[derive(Debug, Deserialize)]
pub struct RawSearchResponse {
    albums: Option<Vec<Album>>,
    tracks: Option<Vec<Track>>,
    pub pagination: Pagination,
}

// 3. The Trait to enforce Typestate logic
pub trait Searchable: Sized + DeserializeOwned {
    // Maps the Rust Type to the API "type" query parameter (e.g., "track", "album")
    fn search_type() -> SearchType;

    // Logic to extract the specific vector from the raw response
    fn from_raw(raw: RawSearchResponse) -> Option<Vec<Self>>;
}

impl Searchable for Track {
    fn search_type() -> SearchType {
        SearchType::Track
    }

    fn from_raw(raw: RawSearchResponse) -> Option<Vec<Self>> {
        raw.tracks
    }
}

impl Searchable for Album {
    fn search_type() -> SearchType {
        SearchType::Album
    }

    fn from_raw(raw: RawSearchResponse) -> Option<Vec<Self>> {
        raw.albums
    }
}
