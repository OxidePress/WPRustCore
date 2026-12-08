use axum::{extract::State, Json};
use tracing::warn;

use crate::{
    auth::{
        issue_token,
        password::{hash_password, needs_rehash, verify_password},
    },
    dto::{LoginRequest, LoginResponse},
    error::ApiError,
    state::AppState,
};

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    if payload.username.trim().is_empty() || payload.password.is_empty() {
        return Err(ApiError::BadRequest(
            "username and password are required".to_string(),
        ));
    }

    let user = state
        .users
        .find_by_login(&payload.username)
        .await?
        .ok_or_else(|| ApiError::Unauthorized("invalid credentials".to_string()))?;

    let ok = verify_password(&payload.password, &user.pass_hash)
        .map_err(|e| ApiError::Internal(format!("password verification error: {e}")))?;
    if !ok {
        return Err(ApiError::Unauthorized("invalid credentials".to_string()));
    }

    // Transparent migration: upgrade legacy phpass/md5 hashes to Argon2id on successful login.
    if needs_rehash(&user.pass_hash) {
        match hash_password(&payload.password) {
            Ok(new_hash) => {
                if let Err(err) = state.users.update_password_hash(user.id, &new_hash).await {
                    warn!(user_id = %user.id, error = %err, "failed to rehash legacy password");
                }
            }
            Err(err) => warn!(user_id = %user.id, error = %err, "failed to generate argon2 hash"),
        }
    }

    let token = issue_token(user.id.get(), &user.login, &state.jwt)
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(Json(LoginResponse {
        token,
        token_type: "Bearer",
        user_id: user.id.get(),
        user_login: user.login,
        display_name: user.display_name,
    }))
}
