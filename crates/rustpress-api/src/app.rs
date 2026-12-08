use axum::Router;

use crate::{routes, state::AppState};

pub fn app(state: AppState) -> Router {
    routes::router().with_state(state)
}
