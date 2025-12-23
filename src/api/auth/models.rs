pub mod request {
    use serde::Serialize;

    #[derive(Serialize, Debug)]
    pub struct LoginRequest {
        pub email: String,
        pub password: String,
    }
}

pub mod response {
    use serde::Deserialize;

    #[derive(Deserialize, Debug)]
    pub struct LoginResponse {
        pub message: String,
        pub user: UserResponse,
    }

    #[derive(Deserialize, Debug)]
    pub struct CurrentUserResponse {
        pub user: Option<UserResponse>,
    }

    #[derive(Deserialize, Debug)]
    pub struct MessageResponse {
        pub message: String,
    }

    #[derive(Deserialize, Debug)]
    pub struct ErrorResponse {
        #[serde(default)]
        pub error: Option<String>,
        #[serde(default)]
        pub message: Option<String>,
    }

    #[derive(Deserialize, Debug, Clone)]
    pub struct UserResponse {
        pub id: i32,
        pub username: String,
        pub email: String,
        pub created_at: Option<String>,
    }
}
