use axum::{extract::State, http::HeaderMap, Json};
use rustpress_core::UserId;

use crate::{auth, dto::MeResponse, error::ApiError, state::AppState};

pub async fn me(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<MeResponse>, ApiError> {
    let auth_user = auth::authenticate(&headers, &state)?;
    let user = state
        .users
        .find_by_id(UserId::new(auth_user.user_id))
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("user#{}", auth_user.user_id)))?;

    let roles = if user.roles.is_empty() {
        default_roles(user.id.get())
    } else {
        user.roles.iter().map(|r| r.name.clone()).collect()
    };
    let capabilities = default_capabilities(&roles);

    Ok(Json(MeResponse {
        id: user.id.get(),
        login: user.login,
        display_name: user.display_name,
        email: user.email,
        roles,
        capabilities,
    }))
}

pub fn default_roles(user_id: i64) -> Vec<String> {
    if user_id == 1 {
        vec!["administrator".to_string()]
    } else {
        vec!["author".to_string()]
    }
}

pub fn default_capabilities(roles: &[String]) -> Vec<String> {
    let mut caps: Vec<String> = Vec::new();
    for role in roles {
        match role.as_str() {
            "administrator" => {
                caps.extend([
                    "read",
                    "edit_posts",
                    "publish_posts",
                    "edit_others_posts",
                    "delete_posts",
                    "manage_options",
                ].into_iter().map(str::to_string));
            }
            "editor" => {
                caps.extend(["read", "edit_posts", "publish_posts", "edit_others_posts", "delete_posts"].into_iter().map(str::to_string));
            }
            "author" => {
                caps.extend(["read", "edit_posts", "publish_posts", "delete_posts"].into_iter().map(str::to_string));
            }
            "contributor" => {
                caps.extend(["read", "edit_posts"].into_iter().map(str::to_string));
            }
            _ => {
                caps.push("read".to_string());
            }
        }
    }
    if caps.is_empty() {
        caps.push("read".to_string());
    }
    caps.sort();
    caps.dedup();
    caps
}

pub fn can_create_posts(user_id: i64, roles: &[String]) -> bool {
    let caps = default_capabilities(roles);
    caps.iter().any(|c| c == "edit_posts") || user_id == 1
}
