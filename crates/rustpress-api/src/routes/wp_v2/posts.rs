use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use chrono::Utc;
use rustpress_core::{CommentStatus, PingStatus, Post, PostId, PostQuery, PostStatus, UserId};
use serde::Deserialize;

use crate::{
    auth,
    dto::{post::parse_post_type, post::parse_status, CreatePostRequest, PostDto},
    error::ApiError,
    state::AppState,
};

#[derive(Debug, Deserialize, Default)]
pub struct ListPostsParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub status: Option<String>,
    #[serde(rename = "type")]
    pub post_type: Option<String>,
    pub author: Option<i64>,
    pub include_meta: Option<bool>,
}

pub async fn list_posts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<ListPostsParams>,
) -> Result<Json<Vec<PostDto>>, ApiError> {
    let per_page = params.per_page.unwrap_or(10).clamp(1, 100);
    let page = params.page.unwrap_or(1).max(1);
    let requested_status = params.status.as_deref().map(|s| parse_status(Some(s)));
    let auth_user = auth::authenticate_optional(&headers, &state)?;

    let status = match requested_status {
        Some(status) => {
            if !matches!(status, PostStatus::Publish) && auth_user.is_none() {
                return Err(ApiError::Unauthorized(
                    "authentication required for non-published status".to_string(),
                ));
            }
            Some(status)
        }
        None => Some(PostStatus::Publish),
    };

    let query = PostQuery {
        post_type: Some(parse_post_type(params.post_type.as_deref())),
        status,
        author_id: params.author.map(UserId::new),
        limit: Some(per_page),
        offset: Some((page - 1) * per_page),
        include_meta: params.include_meta.unwrap_or(false),
    };
    let posts = state.posts.list(query).await?;
    let posts = posts
        .into_iter()
        .map(|mut p| {
            p.title = state.plugins.apply_filter_chain("the_title", p.title);
            p.content = state.plugins.apply_filter_chain("the_content", p.content);
            PostDto::from(p)
        })
        .collect();
    Ok(Json(posts))
}

pub async fn get_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<PostDto>, ApiError> {
    let mut post = state
        .posts
        .find_by_id(PostId::new(id))
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("post#{id}")))?;

    if !matches!(post.status, PostStatus::Publish) {
        let is_authed = auth::authenticate_optional(&headers, &state)
            .map_err(|_| ApiError::NotFound(format!("post#{id}")))?
            .is_some();
        if !is_authed {
            return Err(ApiError::NotFound(format!("post#{id}")));
        }
    }

    post.title = state.plugins.apply_filter_chain("the_title", post.title);
    post.content = state.plugins.apply_filter_chain("the_content", post.content);
    Ok(Json(PostDto::from(post)))
}

pub async fn create_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreatePostRequest>,
) -> Result<Json<PostDto>, ApiError> {
    let auth_user = auth::authenticate(&headers, &state)?;
    let user = state
        .users
        .find_by_id(UserId::new(auth_user.user_id))
        .await?
        .ok_or_else(|| ApiError::Unauthorized("authenticated user not found".to_string()))?;
    let roles = if user.roles.is_empty() {
        super::users::default_roles(user.id.get())
    } else {
        user.roles.iter().map(|r| r.name.clone()).collect()
    };
    if !super::users::can_create_posts(user.id.get(), &roles) {
        return Err(ApiError::Forbidden("insufficient capability: edit_posts".to_string()));
    }

    if payload.title.trim().is_empty() {
        return Err(ApiError::BadRequest("title is required".to_string()));
    }
    let now = Utc::now();
    let title = state.plugins.apply_filter_chain("the_title", payload.title);
    let content = state.plugins.apply_filter_chain("the_content", payload.content);
    let post = Post {
        id: PostId::new(0),
        author_id: UserId::new(payload.author.unwrap_or(auth_user.user_id)),
        created_at_gmt: now,
        modified_at_gmt: now,
        title,
        content,
        excerpt: payload.excerpt.unwrap_or_default(),
        status: parse_status(payload.status.as_deref()),
        post_type: parse_post_type(payload.post_type.as_deref()),
        slug: payload.slug.unwrap_or_default(),
        parent_id: None,
        guid: String::new(),
        menu_order: 0,
        comment_status: CommentStatus::Open,
        ping_status: PingStatus::Open,
        comment_count: 0,
        meta: Vec::new(),
    };
    let id = state.posts.save(&post).await?;
    let mut created = post;
    created.id = id;
    if created.guid.is_empty() {
        created.guid = format!("/?p={}", id.get());
    }
    state
        .hooks
        .do_action("save_post", created.id.get())
        .await;
    Ok(Json(PostDto::from(created)))
}
