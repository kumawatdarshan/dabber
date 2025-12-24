use crate::api::{
    auth::{AuthClient, LoggedIn, models::response::UserResponse},
    search::SearchClient,
};

impl AuthClient<LoggedIn> {
    pub fn as_search_client(&self) -> SearchClient {
        SearchClient {
            base_url: self.base_url.clone(),
            http_client: self.client.clone(),
        }
    }

    pub async fn whoami(&self) -> &UserResponse {
        &self.state.user
    }
}
