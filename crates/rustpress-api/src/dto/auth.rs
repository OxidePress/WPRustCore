use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub token_type: &'static str,
    pub user_id: i64,
    pub user_login: String,
    pub display_name: String,
}

#[derive(Debug, Serialize)]
pub struct MeResponse {
    pub id: i64,
    pub login: String,
    pub display_name: String,
    pub email: String,
    pub roles: Vec<String>,
    pub capabilities: Vec<String>,
}
