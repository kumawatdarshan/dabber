use std::io::{self, Write};

use crate::api::auth::{AuthClient, LoggedOut}; // Ensure states are imported
use crate::api::search::SearchParamsBuilder;
use crate::api::search::schema::{Album, SearchType, Track};
use crate::cli::{Cli, Commands};
use anyhow::{Context, Result};
use rpassword::read_password;
use secrecy::SecretString;

pub async fn parser(cli: Cli, client: AuthClient<LoggedOut>) -> Result<()> {
    match cli.command {
        Commands::Login => login(&client).await?,

        Commands::Search {
            query,
            limit,
            search_type,
        } => search(&client, query, limit, search_type).await?,

        Commands::Whoami => whoami(client).await,
    }
    Ok(())
}

async fn whoami(client: AuthClient<LoggedOut>) {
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

async fn search(
    client: &AuthClient<LoggedOut>,
    query: Option<String>,
    limit: Option<u32>,
    search_type: Option<SearchType>,
) -> Result<(), anyhow::Error> {
    let client = client
        .restore_session()
        .await
        .context("Session expired or missing. Please run `login` first.")?;
    let mut builder = SearchParamsBuilder::default();

    if let Some(q) = query {
        builder.query(q);
    }
    if let Some(l) = limit {
        builder.limit(l as u8);
    }

    let search_type_enum = search_type.unwrap_or(SearchType::Track);

    builder.search_type(search_type_enum.clone());
    let search_params = builder.build().unwrap();

    println!("Searching for '{}'...", search_params.query);
    match search_type_enum {
        SearchType::Track => {
            let response = client.search::<Track>(&search_params).await?;
            response.display_table();
        }
        SearchType::Album => {
            let response = client.search::<Album>(&search_params).await?;
            response.display_table();
        }
    };

    Ok(())
}

async fn login(client: &AuthClient<LoggedOut>) -> Result<(), anyhow::Error> {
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
