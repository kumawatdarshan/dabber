use crate::api::auth::{AuthClient, LoggedOut};
use crate::api::download::{DownloadEvent, Downloader};
use crate::api::search::SearchProvider;
use crate::cli::{Cli, Command};
use anyhow::Result;
use rpassword::read_password;
use secrecy::SecretString;
use std::io::{self, Write};
use tokio::sync::mpsc;

pub async fn parser(cli: Cli, client: AuthClient<LoggedOut>) -> Result<()> {
    match cli.command {
        Command::Login => handle_login(&client).await?,
        Command::Whoami => handle_whoami(&client).await,
        Command::Search(cmd) => handle_search(client, cmd).await?,
        Command::Album(cmd) => handle_download_album(client, cmd.id).await?,
    };

    Ok(())
}

use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::collections::HashMap;
use std::time::Duration;

async fn handle_download_album(client: AuthClient<LoggedOut>, album_id: String) -> Result<()> {
    let api_client = client.restore_session().await?;

    // 1. Create Channel
    let (tx, mut rx) = mpsc::channel(100);

    // 2. Setup MultiProgress
    let m = MultiProgress::new();

    // Create a main spinner for the overall album status
    let main_pb = m.add(ProgressBar::new_spinner());
    main_pb.set_style(ProgressStyle::default_spinner().template("{spinner:.green} {msg}")?);
    main_pb.set_message("Fetching album metadata...");

    // 3. Spawn Downloader in Background
    let download_handle = tokio::spawn(async move {
        // Pass Some(tx) to enable progress reporting
        api_client.download_album(&album_id, Some(tx)).await
    });

    // 4. UI Loop: Consumes events
    // Map tracks by index -> ProgressBar
    let mut track_bars: HashMap<usize, ProgressBar> = HashMap::new();

    // Standard style for tracks
    let track_style = ProgressStyle::default_bar()
        .template("{prefix:.bold.dim} {spinner:.green} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}")?
        .progress_chars("=>-");

    while let Some(event) = rx.recv().await {
        match event {
            DownloadEvent::AlbumMetadata {
                title,
                total_tracks,
            } => {
                main_pb.set_message(format!("Downloading album: {}", title));
                main_pb.finish_with_message(format!("Album: {} ({} tracks)", title, total_tracks));
            }
            DownloadEvent::TrackStarted {
                index,
                title,
                total_bytes,
            } => {
                // Add a new bar to the MultiProgress
                let pb = m.add(ProgressBar::new(total_bytes.unwrap_or(0)));
                pb.set_style(track_style.clone());
                pb.set_prefix(format!("#{:02}", index + 1));
                pb.set_message(title);
                track_bars.insert(index, pb);
            }
            DownloadEvent::TrackProgress { index, delta_bytes } => {
                if let Some(pb) = track_bars.get(&index) {
                    pb.inc(delta_bytes);
                }
            }
            DownloadEvent::TrackCompleted { index } => {
                if let Some(pb) = track_bars.get(&index) {
                    pb.finish_with_message("Done");
                }
            }
        }
    }

    // 5. Await the result of the actual download
    download_handle.await??;

    // Clear bars or print success
    println!("Download complete.");
    Ok(())
}
async fn handle_search(client: AuthClient<LoggedOut>, cmd: super::SearchCommand) -> Result<()> {
    let api_client = client.restore_session().await?;
    let res = api_client.search(&cmd.query, cmd.search_type).await?;

    res.display(cmd.format);

    Ok(())
}

async fn handle_whoami(client: &AuthClient<LoggedOut>) {
    match client.restore_session().await {
        Ok(logged_in_client) => {
            let user = logged_in_client.whoami().await;
            println!("Logged in as: {} ({})", user.username, user.email);
        }
        Err(_) => {
            println!("Not logged in.");
        }
    }
}

async fn handle_login(client: &AuthClient<LoggedOut>) -> Result<(), anyhow::Error> {
    let mut email = String::new();
    print!("Email: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut email)?;
    let email = email.trim();

    print!("Password for {}: ", email);
    io::stdout().flush()?;
    let password_raw = read_password()?;
    let password = SecretString::new(password_raw);

    let logged_in_client = client.login(email, password).await?;
    println!(
        "\nSuccess! Logged in as: {}",
        logged_in_client.whoami().await.username
    );
    Ok(())
}
