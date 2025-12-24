pub mod parser;

use crate::api::search::types::SearchType;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Login,
    Whoami,
    Search(SearchCommand),
    Album(AlbumCommand),
}

#[derive(Parser)]
pub struct AlbumCommand {
    pub id: String,
}

#[derive(Parser)]
pub struct SearchCommand {
    pub query: String,

    #[arg(short = 't', long, value_enum, default_value = "all")]
    pub search_type: SearchType,

    #[arg(short = 'd', long)]
    pub download: bool,

    #[arg(short = 's', long)]
    pub stream: bool,

    #[arg(short = 'f', long, value_enum, default_value = "table")]
    pub format: OutputFormat,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Table,
}
