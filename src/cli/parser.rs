use crate::api::auth::{AuthClient, LoggedOut};
use crate::cli::{Cli, Command};
use anyhow::Result;
use rpassword::read_password;
use secrecy::SecretString;
use std::io::{self, Write};

pub async fn parser(cli: Cli, client: AuthClient<LoggedOut>) -> Result<()> {
    match cli.command {
        Command::Login => handle_login(&client).await?,
        Command::Whoami => handle_whoami(&client).await,
        Command::Search(cmd) => handle_search(client, cmd).await?,
    };

    Ok(())
}

async fn handle_search(client: AuthClient<LoggedOut>, cmd: super::SearchCommand) -> Result<()> {
    let search_client = client.restore_session().await?.as_search_client();
    let res = search_client.search(&cmd.query, cmd.search_type).await?;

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
