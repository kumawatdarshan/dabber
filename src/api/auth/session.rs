use crate::api::auth::{AuthClient, LoggedIn, models::response::UserResponse};

pub type ApiClient = AuthClient<LoggedIn>;

impl ApiClient {
    pub async fn whoami(&self) -> &UserResponse {
        &self.state.user
    }
}
