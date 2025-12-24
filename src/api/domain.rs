use serde::Deserialize;
use std::fmt::Display;

#[derive(Debug, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct AudioQuality {
    pub maximum_bit_depth: u32,
    pub maximum_sampling_rate: f64,
    pub is_hi_res: bool,
}

// for some reason this is snake_case
#[derive(Debug, Deserialize, Clone)]
pub struct Label {
    pub name: String,
    pub albums_count: u32,
    pub supplier_id: u32,
    pub slug: String,
}

impl Display for AudioQuality {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_hi_res {
            write!(
                f,
                "Hi-Res ({}bit/{}kHz)",
                self.maximum_bit_depth, self.maximum_sampling_rate
            )
        } else {
            write!(f, "{}bit", self.maximum_bit_depth)
        }
    }
}

#[derive(Debug, Deserialize, Clone, Copy, Default)]
#[serde(rename_all = "camelCase")]
pub struct Pagination {
    pub offset: u32,
    pub limit: u32,
    pub total: u32,
    pub has_more: bool,
    pub loaded: Option<u32>,
    pub returned: Option<u32>,
}

impl Pagination {
    pub fn current_count(&self) -> u32 {
        self.returned.or(self.loaded).unwrap_or(0)
    }
}

#[derive(Debug, Deserialize, Clone)]
#[serde(untagged)]
pub enum TrackId {
    String(String),
    Integer(u64),
}

impl Display for TrackId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TrackId::String(s) => write!(f, "{}", s),
            TrackId::Integer(i) => write!(f, "{}", i),
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: TrackId,
    pub title: String,
    pub artist: String,
    pub artist_id: u64,
    pub album_title: String,
    pub album_id: String,
    pub release_date: String,
    pub genre: String,
    pub audio_quality: AudioQuality,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    pub id: Option<String>,
    pub title: String,
    pub artist: String,
    pub release_date: String,
    pub genre: String,
    pub track_count: u32,
    pub audio_quality: AudioQuality,

    // Only for /album endpoint
    pub duration: Option<u32>,
    pub tracks: Option<Vec<Track>>,
}

#[derive(Debug, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Artist {
    pub name: String,
    pub albums_count: Option<u32>,
    pub similar_artist_ids: Vec<u64>,
}

/// Full artist details with complete discography
#[derive(Debug, Deserialize)]
pub struct Discography {
    pub artist: Artist,
    pub albums: Vec<Album>,
}

pub trait HasReleaseDate {
    fn release_date(&self) -> &str;
}

impl HasReleaseDate for Album {
    fn release_date(&self) -> &str {
        &self.release_date
    }
}

impl HasReleaseDate for Track {
    fn release_date(&self) -> &str {
        &self.release_date
    }
}
