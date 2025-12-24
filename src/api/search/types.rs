use crate::api::domain::{Album, Discography, Track};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Default, Clone, Copy, ValueEnum, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[clap(rename_all = "lowercase")]
pub enum SearchType {
    Track,
    Album,
    Artist,
    #[default]
    All,
}

#[derive(Debug)]
pub enum SearchOutput {
    Tracks(Vec<Track>),
    Albums(Vec<Album>),
    Artists(Discography),
    All {
        tracks: Vec<Track>,
        albums: Vec<Album>,
        discography: Discography,
    },
}
