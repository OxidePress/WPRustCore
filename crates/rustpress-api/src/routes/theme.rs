use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse},
};
use rustpress_core::{PostId, PostQuery};
use rustpress_theme::TemplateContext;
use serde::Deserialize;

use crate::{dto::post::parse_post_type, dto::post::parse_status, error::ApiError, state::AppState};

#[derive(Debug, Deserialize, Default)]
pub struct IndexParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

pub async fn index(
    State(state): State<AppState>,
    Query(params): Query<IndexParams>,
) -> Result<Html<String>, ApiError> {
    let per_page = params.per_page.unwrap_or(10).clamp(1, 50);
    let page = params.page.unwrap_or(1).max(1);
    let posts = state
        .posts
        .list(PostQuery {
            post_type: Some(parse_post_type(Some("post"))),
            status: Some(parse_status(Some("publish"))),
            author_id: None,
            limit: Some(per_page),
            offset: Some((page - 1) * per_page),
            include_meta: false,
        })
        .await?;

    let ctx = TemplateContext::for_index(state.site.clone(), posts)
        .insert("page", serde_json::json!(page))
        .insert("per_page", serde_json::json!(per_page));
    let html = state
        .theme
        .render("index.html", &ctx)
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Html(html))
}

pub async fn single_post(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, ApiError> {
    let post = state.posts.find_by_id(PostId::new(id)).await?;
    match post {
        Some(post) if matches!(post.status, rustpress_core::PostStatus::Publish) => {
            let ctx = TemplateContext::for_single(state.site.clone(), post);
            let html = state
                .theme
                .render("single.html", &ctx)
                .map_err(|e| ApiError::Internal(e.to_string()))?;
            Ok((StatusCode::OK, Html(html)))
        }
        _ => {
            let ctx = TemplateContext::for_index(state.site.clone(), Vec::new());
            let html = state
                .theme
                .render("404.html", &ctx)
                .map_err(|e| ApiError::Internal(e.to_string()))?;
            Ok((StatusCode::NOT_FOUND, Html(html)))
        }
    }
}
