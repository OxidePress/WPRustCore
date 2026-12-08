pub mod theme;
pub mod wp_v2;

use axum::{routing::{get, post}, Router};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/", get(theme::index))
        .route("/posts/:id", get(theme::single_post))
        .route("/wp-json/wp/v2/posts", get(wp_v2::posts::list_posts).post(wp_v2::posts::create_post))
        .route("/wp-json/wp/v2/posts/:id", get(wp_v2::posts::get_post))
        .route("/wp-json/wp/v2/auth/token", post(wp_v2::auth::login))
        .route("/wp-json/wp/v2/users/me", get(wp_v2::users::me))
}
