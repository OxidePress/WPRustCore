use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::ids::{PostId, UserId};
use super::post_meta::PostMeta;

/// Mirrors WordPress `post_status` while preserving unknown plugin-provided values.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum PostStatus {
    Publish,
    #[default]
    Draft,
    Pending,
    Private,
    Trash,
    Future,
    Inherit,
    #[serde(untagged)]
    Custom(String),
}

/// Mirrors WordPress `post_type`. Known built-ins are typed; CPTs are preserved.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PostType {
    Post,
    Page,
    Attachment,
    Revision,
    NavMenuItem,
    #[serde(untagged)]
    Custom(String),
}

impl Default for PostType {
    fn default() -> Self {
        Self::Post
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum CommentStatus {
    #[default]
    Open,
    Closed,
    #[serde(untagged)]
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PingStatus {
    #[default]
    Open,
    Closed,
    #[serde(untagged)]
    Custom(String),
}

/// Core post entity. Maps to `wp_posts` conceptually; `meta` is loaded
/// explicitly/aggregated by repositories to avoid N+1 queries.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Post {
    pub id: PostId,
    pub author_id: UserId,
    pub created_at_gmt: DateTime<Utc>,
    pub modified_at_gmt: DateTime<Utc>,
    pub title: String,
    pub content: String,
    pub excerpt: String,
    pub status: PostStatus,
    pub post_type: PostType,
    pub slug: String,
    pub parent_id: Option<PostId>,
    pub guid: String,
    pub menu_order: i32,
    pub comment_status: CommentStatus,
    pub ping_status: PingStatus,
    pub comment_count: i64,
    #[serde(default)]
    pub meta: Vec<PostMeta>,
}

impl Post {
    pub fn is_published(&self) -> bool {
        matches!(self.status, PostStatus::Publish)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{MetaValue, PostMeta};

    fn sample_post(status: PostStatus) -> Post {
        let now = DateTime::<Utc>::from_timestamp(1_700_000_000, 0).expect("valid timestamp");
        Post {
            id: PostId::new(1),
            author_id: UserId::new(7),
            created_at_gmt: now,
            modified_at_gmt: now,
            title: "Hello".to_string(),
            content: "Body".to_string(),
            excerpt: String::new(),
            status,
            post_type: PostType::Post,
            slug: "hello".to_string(),
            parent_id: None,
            guid: "https://example.test/?p=1".to_string(),
            menu_order: 0,
            comment_status: CommentStatus::Open,
            ping_status: PingStatus::Open,
            comment_count: 0,
            meta: vec![PostMeta {
                meta_id: 10,
                post_id: PostId::new(1),
                key: "views".to_string(),
                value: MetaValue::Int(42),
            }],
        }
    }

    #[test]
    fn published_status_is_detected() {
        assert!(sample_post(PostStatus::Publish).is_published());
        assert!(!sample_post(PostStatus::Draft).is_published());
    }

    #[test]
    fn custom_status_round_trips() {
        let json = serde_json::to_string(&PostStatus::Custom("review".to_string()))
            .expect("serializable");
        let decoded: PostStatus = serde_json::from_str(&json).expect("deserializable");
        assert_eq!(decoded, PostStatus::Custom("review".to_string()));
    }
}
