use chrono::{DateTime, NaiveDateTime, Utc};
use rustpress_core::{CommentStatus, MetaValue, PingStatus, Post, PostId, PostMeta, PostStatus, PostType, UserId};
use sqlx::FromRow;

use crate::error::DbError;

#[derive(Debug, Clone, FromRow)]
pub struct PostRow {
    pub id: i64,
    pub post_author: i64,
    pub post_date_gmt: NaiveDateTime,
    pub post_modified_gmt: NaiveDateTime,
    pub post_title: String,
    pub post_content: String,
    pub post_excerpt: String,
    pub post_status: String,
    pub post_type: String,
    pub post_name: String,
    pub post_parent: Option<i64>,
    pub guid: String,
    pub menu_order: i32,
    pub comment_status: String,
    pub ping_status: String,
    pub comment_count: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct PostMetaRow {
    pub meta_id: i64,
    pub post_id: i64,
    pub meta_key: Option<String>,
    pub meta_value: Option<String>,
}

fn naive_to_utc(dt: NaiveDateTime) -> DateTime<Utc> {
    DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)
}

fn parse_post_status(raw: &str) -> PostStatus {
    match raw {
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

fn parse_post_type(raw: &str) -> PostType {
    match raw {
        "post" => PostType::Post,
        "page" => PostType::Page,
        "attachment" => PostType::Attachment,
        "revision" => PostType::Revision,
        "nav_menu_item" => PostType::NavMenuItem,
        other => PostType::Custom(other.to_string()),
    }
}

fn parse_comment_status(raw: &str) -> CommentStatus {
    match raw {
        "open" => CommentStatus::Open,
        "closed" => CommentStatus::Closed,
        other => CommentStatus::Custom(other.to_string()),
    }
}

fn parse_ping_status(raw: &str) -> PingStatus {
    match raw {
        "open" => PingStatus::Open,
        "closed" => PingStatus::Closed,
        other => PingStatus::Custom(other.to_string()),
    }
}

pub fn post_row_to_domain(row: PostRow, meta: Vec<PostMeta>) -> Post {
    Post {
        id: PostId::new(row.id),
        author_id: UserId::new(row.post_author),
        created_at_gmt: naive_to_utc(row.post_date_gmt),
        modified_at_gmt: naive_to_utc(row.post_modified_gmt),
        title: row.post_title,
        content: row.post_content,
        excerpt: row.post_excerpt,
        status: parse_post_status(&row.post_status),
        post_type: parse_post_type(&row.post_type),
        slug: row.post_name,
        parent_id: row.post_parent.map(PostId::new),
        guid: row.guid,
        menu_order: row.menu_order,
        comment_status: parse_comment_status(&row.comment_status),
        ping_status: parse_ping_status(&row.ping_status),
        comment_count: row.comment_count,
        meta,
    }
}

fn parse_meta_value(raw: Option<String>) -> MetaValue {
    let Some(value) = raw else {
        return MetaValue::Null;
    };
    // Try JSON first for structured values we may have stored; keep string fallback
    // to preserve WP/PHP-serialized values losslessly.
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&value) {
        return match json {
            serde_json::Value::Null => MetaValue::Null,
            serde_json::Value::Bool(v) => MetaValue::Bool(v),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    MetaValue::Int(i)
                } else if let Some(f) = n.as_f64() {
                    MetaValue::Float(f)
                } else {
                    MetaValue::String(value)
                }
            }
            serde_json::Value::String(s) => MetaValue::String(s),
            other => MetaValue::Json(other),
        };
    }
    MetaValue::String(value)
}

pub fn meta_row_to_domain(row: PostMetaRow) -> Result<PostMeta, DbError> {
    let key = row
        .meta_key
        .ok_or_else(|| DbError::mapping("wp_postmeta.meta_key is NULL"))?;
    Ok(PostMeta {
        meta_id: row.meta_id,
        post_id: PostId::new(row.post_id),
        key,
        value: parse_meta_value(row.meta_value),
    })
}

pub fn meta_value_to_db_string(value: &MetaValue) -> Option<String> {
    match value {
        MetaValue::Null => None,
        MetaValue::String(s) => Some(s.clone()),
        MetaValue::Int(v) => Some(v.to_string()),
        MetaValue::Float(v) => Some(v.to_string()),
        MetaValue::Bool(v) => Some(if *v { "1".to_string() } else { "0".to_string() }),
        MetaValue::Json(v) => Some(v.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_builtin_status_and_type() {
        assert_eq!(parse_post_status("publish"), PostStatus::Publish);
        assert_eq!(parse_post_type("page"), PostType::Page);
        assert_eq!(parse_post_type("book"), PostType::Custom("book".to_string()));
    }

    #[test]
    fn meta_string_round_trip_preserves_php_serialized() {
        let raw = "a:1:{s:3:\"foo\";s:3:\"bar\";}".to_string();
        let parsed = parse_meta_value(Some(raw.clone()));
        assert_eq!(parsed, MetaValue::String(raw));
    }
}
