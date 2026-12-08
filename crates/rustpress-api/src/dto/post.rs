use chrono::{DateTime, Utc};
use rustpress_core::{MetaValue, Post, PostMeta, PostStatus, PostType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct PostDto {
    pub id: i64,
    pub author: i64,
    pub date_gmt: DateTime<Utc>,
    pub modified_gmt: DateTime<Utc>,
    pub title: Rendered,
    pub content: Rendered,
    pub excerpt: Rendered,
    pub status: String,
    pub r#type: String,
    pub slug: String,
    pub parent: Option<i64>,
    pub guid: Rendered,
    pub menu_order: i32,
    pub comment_status: String,
    pub ping_status: String,
    pub meta: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct Rendered {
    pub rendered: String,
}

#[derive(Debug, Deserialize)]
pub struct CreatePostRequest {
    pub title: String,
    pub content: String,
    pub excerpt: Option<String>,
    pub status: Option<String>,
    #[serde(rename = "type")]
    pub post_type: Option<String>,
    pub slug: Option<String>,
    pub author: Option<i64>,
}

impl From<Post> for PostDto {
    fn from(post: Post) -> Self {
        Self {
            id: post.id.get(),
            author: post.author_id.get(),
            date_gmt: post.created_at_gmt,
            modified_gmt: post.modified_at_gmt,
            title: Rendered { rendered: post.title },
            content: Rendered { rendered: post.content },
            excerpt: Rendered { rendered: post.excerpt },
            status: status_to_string(&post.status),
            r#type: type_to_string(&post.post_type),
            slug: post.slug,
            parent: post.parent_id.map(|id| id.get()),
            guid: Rendered { rendered: post.guid },
            menu_order: post.menu_order,
            comment_status: comment_status_to_string(&post.comment_status),
            ping_status: ping_status_to_string(&post.ping_status),
            meta: meta_to_json(&post.meta),
        }
    }
}

fn status_to_string(status: &PostStatus) -> String {
    match status {
        PostStatus::Publish => "publish".into(),
        PostStatus::Draft => "draft".into(),
        PostStatus::Pending => "pending".into(),
        PostStatus::Private => "private".into(),
        PostStatus::Trash => "trash".into(),
        PostStatus::Future => "future".into(),
        PostStatus::Inherit => "inherit".into(),
        PostStatus::Custom(v) => v.clone(),
    }
}

fn type_to_string(t: &PostType) -> String {
    match t {
        PostType::Post => "post".into(),
        PostType::Page => "page".into(),
        PostType::Attachment => "attachment".into(),
        PostType::Revision => "revision".into(),
        PostType::NavMenuItem => "nav_menu_item".into(),
        PostType::Custom(v) => v.clone(),
    }
}

fn comment_status_to_string(s: &rustpress_core::CommentStatus) -> String {
    match s {
        rustpress_core::CommentStatus::Open => "open".into(),
        rustpress_core::CommentStatus::Closed => "closed".into(),
        rustpress_core::CommentStatus::Custom(v) => v.clone(),
    }
}

fn ping_status_to_string(s: &rustpress_core::PingStatus) -> String {
    match s {
        rustpress_core::PingStatus::Open => "open".into(),
        rustpress_core::PingStatus::Closed => "closed".into(),
        rustpress_core::PingStatus::Custom(v) => v.clone(),
    }
}

fn meta_to_json(meta: &[PostMeta]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for item in meta {
        let value = match &item.value {
            MetaValue::Null => serde_json::Value::Null,
            MetaValue::Bool(v) => serde_json::Value::Bool(*v),
            MetaValue::Int(v) => serde_json::json!(*v),
            MetaValue::Float(v) => serde_json::json!(*v),
            MetaValue::String(v) => serde_json::Value::String(v.clone()),
            MetaValue::Json(v) => v.clone(),
        };
        map.insert(item.key.clone(), value);
    }
    serde_json::Value::Object(map)
}

pub fn parse_status(value: Option<&str>) -> PostStatus {
    match value.unwrap_or("draft") {
        "publish" => PostStatus::Publish,
        "draft" => PostStatus::Draft,
        "pending" => PostStatus::Pending,
        "private" => PostStatus::Private,
        "trash" => PostStatus::Trash,
        "future" => PostStatus::Future,
        "inherit" => PostStatus::Inherit,
        other => PostStatus::Custom(other.to_string()),
    }
}

pub fn parse_post_type(value: Option<&str>) -> PostType {
    match value.unwrap_or("post") {
        "post" => PostType::Post,
        "page" => PostType::Page,
        "attachment" => PostType::Attachment,
        "revision" => PostType::Revision,
        "nav_menu_item" => PostType::NavMenuItem,
        other => PostType::Custom(other.to_string()),
    }
}
