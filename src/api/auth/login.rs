use crate::api::auth::errors::AuthError;
use crate::api::auth::{
    AuthClient, LoggedIn, LoggedOut,
    models::{
        request::LoginRequest,
        response::{CurrentUserResponse, LoginResponse},
    },
    storage::FileSessionStore,
};
use anyhow::{Context, Result};
use reqwest::Client;
use reqwest_cookie_store::CookieStoreMutex;
use secrecy::{ExposeSecret, SecretString};
use std::sync::Arc;

impl AuthClient<LoggedOut> {
    pub fn new(base_url: String, store: FileSessionStore) -> Result<Self> {
        let cookies = store
            .load()
            .unwrap_or_else(|e| {
                eprintln!("Warning: Failed to load session: {}. Starting fresh.", e);
                None
            })
            .unwrap_or_default();

        let cookie_store = Arc::new(CookieStoreMutex::new(cookies));
        let session_store = Arc::new(store);

        let client = Client::builder()
            .cookie_provider(Arc::clone(&cookie_store))
            .build()
            .context("Failed to build Reqwest client")?;

        Ok(Self {
            client,
            base_url,
            session_store,
            cookie_store,
            state: LoggedOut,
        })
    }

    pub async fn restore_session(&self) -> Result<AuthClient<LoggedIn>, AuthError> {
        let response = self
            .client
            .get(format!("{}/api/auth/me", self.base_url))
            .send()
            .await?;

        if response.status().is_success() {
            let body: CurrentUserResponse = response
                .json()
                .await
                .map_err(|_| AuthError::Unknown("Failed to parse user response".into()))?;

            if let Some(user) = body.user {
                return Ok(AuthClient {
                    client: self.client.to_owned(),
                    base_url: self.base_url.to_owned(),
                    session_store: self.session_store.to_owned(),
                    cookie_store: self.cookie_store.to_owned(),
                    state: LoggedIn { user },
                });
            }
        }

        // Cleanup on failure
        {
            let mut store = self.cookie_store.lock().unwrap();
            *store = cookie_store::CookieStore::default();
            let _ = self.session_store.save(&store);
        }
        Err(AuthError::SessionExpired)
    }

    pub async fn login(
        &self,
        email: &str,
        password: SecretString,
    ) -> Result<AuthClient<LoggedIn>, AuthError> {
        let req = LoginRequest {
            email: email.to_string(),
            password: password.expose_secret().to_string(),
        };
        let res = self
            .client
            .post(format!("{}/api/auth/login", self.base_url))
            .json(&req)
            .send()
            .await?;

        match res.status().as_u16() {
            200..=299 => {
                let body: LoginResponse = res.json().await.map_err(AuthError::Network)?;
                {
                    let store = self.cookie_store.lock().unwrap();
                    self.session_store.save(&store)?;
                }
                Ok(AuthClient {
                    client: self.client.to_owned(),
                    base_url: self.base_url.to_owned(),
                    session_store: self.session_store.to_owned(),
                    cookie_store: self.cookie_store.to_owned(),
                    state: LoggedIn { user: body.user },
                })
            }
            401 | 403 => Err(AuthError::InvalidCredentials),
            code => Err(AuthError::ServerError(code)),
        }
    }
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    use crate::api::auth::storage::FileSessionStore; // Import the new store
    use dotenvy::dotenv;
    use secrecy::SecretString;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Helper that returns the client AND the path used for storage,
    /// so we can reference that path later to verify persistence/restoration.
    async fn get_test_client() -> (AuthClient<LoggedOut>, PathBuf) {
        dotenv().ok();
        let base_url = std::env::var("TEST_BASE_URL").expect("TEST_BASE_URL not set");

        // Generate a unique temp file name for this specific test run
        // (Prevents collisions if you run tests in parallel)
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let mut cookie_path = std::env::temp_dir();
        cookie_path.push(format!("auth_test_cookies_{}.json", timestamp));

        // Create the store strategy
        let store = FileSessionStore::new(cookie_path.clone());

        // Inject the store into the client
        let client = AuthClient::new(base_url, store).expect("Failed to create client");

        (client, cookie_path)
    }

    #[tokio::test]
    async fn test_real_login_flow() -> Result<()> {
        let (client, cookie_path) = get_test_client().await;

        let email = SecretString::new(std::env::var("TEST_EMAIL").expect("TEST_EMAIL not set"));
        let password =
            SecretString::new(std::env::var("TEST_PASSWORD").expect("TEST_PASSWORD not set"));

        // --- 1. Test Login ---
        let logged_in_client = client
            .login(email.expose_secret(), SecretString::from(password))
            .await
            .context("Login failed with real credentials")?;

        println!(
            "Successfully logged in as: {}",
            logged_in_client.state.user.username
        );

        assert!(!logged_in_client.state.user.username.is_empty());

        // Verify the file was actually created on disk
        assert!(cookie_path.exists(), "Cookie file should exist after login");

        // --- 2. Test Session Restoration ---

        // We simulate a fresh application start by creating a BRAND NEW client
        // but pointing it to the SAME storage path.
        let base_url = std::env::var("TEST_BASE_URL").unwrap();
        let store = FileSessionStore::new(cookie_path.clone());

        // This 'second_client' will load the cookies from disk in `AuthClient::new`
        let second_client = AuthClient::new(base_url, store)?;

        let restored_client = second_client
            .restore_session()
            .await
            .context("Failed to restore session from saved cookies")?;

        assert_eq!(
            restored_client.state.user.id,
            logged_in_client.state.user.id
        );

        println!(
            "Session successfully restored for user ID: {}",
            restored_client.state.user.id
        );

        // --- Cleanup ---
        if cookie_path.exists() {
            let _ = std::fs::remove_file(cookie_path);
        }

        Ok(())
    }
}
