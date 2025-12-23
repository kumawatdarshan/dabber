pub mod parser;

use crate::api::search::schema::SearchType;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Login,
    Search {
        #[arg(short, long)]
        query: Option<String>,

        #[arg(short, long)]
        limit: Option<u32>,

        /// Type of content: track, album, artist
        #[arg(short, long = "type")]
        search_type: Option<SearchType>,
    },
    Whoami,
}
