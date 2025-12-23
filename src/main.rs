mod api;
mod cli;

use crate::api::auth::{AuthClient, storage::FileSessionStore};
use crate::cli::Cli;
use crate::cli::parser::parser;
use anyhow::{Context, Result};
use clap::Parser;
use directories::ProjectDirs;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    // i should use xdg
    let proj_dirs = ProjectDirs::from("com", "darshan", "dab-cli")
        .context("Could not determine config directory")?;

    let config_dir = proj_dirs.config_dir();
    std::fs::create_dir_all(config_dir)?;
    let session_path = config_dir.join("session.json");

    let base_url = std::env::var("TEST_BASE_URL").unwrap();

    let store = FileSessionStore::new(session_path);
    let client = AuthClient::new(base_url, store)?;

    // 3. Parse Args
    let cli = Cli::parse();

    parser(cli, client).await?;

    Ok(())
}
