use crate::api::auth::{AuthClient, LoggedIn, models::response::UserResponse};

impl AuthClient<LoggedIn> {
    pub async fn whoami(&self) -> &UserResponse {
        &self.state.user
    }
}
