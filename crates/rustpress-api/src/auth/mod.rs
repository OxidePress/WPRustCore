pub mod jwt;
pub mod password;

use axum::http::{header::AUTHORIZATION, HeaderMap};

use crate::{error::ApiError, state::AppState};

pub use jwt::{issue_token, verify_token, JwtConfig};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: i64,
    pub login: String,
}

pub fn authenticate(headers: &HeaderMap, state: &AppState) -> Result<AuthUser, ApiError> {
    authenticate_optional(headers, state)?
        .ok_or_else(|| ApiError::Unauthorized("missing Authorization header".to_string()))
}

/// Returns Ok(None) when no Authorization header is present.
/// Returns Err for malformed/invalid credentials.
pub fn authenticate_optional(
    headers: &HeaderMap,
    state: &AppState,
) -> Result<Option<AuthUser>, ApiError> {
    let Some(value) = headers.get(AUTHORIZATION) else {
        return Ok(None);
    };
    let header = value
        .to_str()
        .map_err(|_| ApiError::Unauthorized("invalid Authorization header".to_string()))?;
    let token = header
        .strip_prefix("Bearer ")
        .ok_or_else(|| ApiError::Unauthorized("expected Bearer token".to_string()))?;

    let claims = verify_token(token, &state.jwt)
        .map_err(|_| ApiError::Unauthorized("invalid token".to_string()))?;
    Ok(Some(AuthUser {
        user_id: claims.sub,
        login: claims.login,
    }))
}
