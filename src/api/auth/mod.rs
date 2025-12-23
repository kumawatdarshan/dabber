pub mod errors;
pub mod login;
pub mod models;
pub mod session;
pub mod storage;

use reqwest::Client;
use reqwest_cookie_store::CookieStoreMutex;
use std::sync::Arc;

use crate::api::auth::{models::response::UserResponse, storage::FileSessionStore};

// State Markers
pub struct LoggedOut;
pub struct LoggedIn {
    pub user: UserResponse,
}

#[derive(Clone)]
pub struct AuthClient<State> {
    pub client: Client,
    pub base_url: String,
    session_store: Arc<FileSessionStore>,
    cookie_store: Arc<CookieStoreMutex>,
    state: State,
}
