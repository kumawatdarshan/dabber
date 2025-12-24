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
        pub user: UserResponse,
    }

    #[derive(Deserialize, Debug)]
    pub struct CurrentUserResponse {
        pub user: Option<UserResponse>,
    }

    #[derive(Deserialize, Debug, Clone)]
    pub struct UserResponse {
        pub id: i32,
        pub username: String,
        pub email: String,
    }
}
