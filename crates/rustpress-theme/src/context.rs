use rustpress_core::Post;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
pub struct SiteContext {
    pub name: String,
    pub description: String,
    pub url: String,
}

impl Default for SiteContext {
    fn default() -> Self {
        Self {
            name: "WPRustCore".to_string(),
            description: "A fast WordPress-compatible core in Rust".to_string(),
            url: "/".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PostView {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub excerpt: String,
    pub slug: String,
    pub status: String,
    pub post_type: String,
    pub author_id: i64,
    pub date_gmt: String,
    pub link: String,
    pub meta: Value,
}

impl From<&Post> for PostView {
    fn from(post: &Post) -> Self {
        let mut meta = serde_json::Map::new();
        for m in &post.meta {
            let v = match &m.value {
                rustpress_core::MetaValue::Null => Value::Null,
                rustpress_core::MetaValue::Bool(b) => Value::Bool(*b),
                rustpress_core::MetaValue::Int(n) => serde_json::json!(*n),
                rustpress_core::MetaValue::Float(n) => serde_json::json!(*n),
                rustpress_core::MetaValue::String(s) => Value::String(s.clone()),
                rustpress_core::MetaValue::Json(j) => j.clone(),
            };
            meta.insert(m.key.clone(), v);
        }
        let status = match &post.status {
            rustpress_core::PostStatus::Publish => "publish",
            rustpress_core::PostStatus::Draft => "draft",
            rustpress_core::PostStatus::Pending => "pending",
            rustpress_core::PostStatus::Private => "private",
            rustpress_core::PostStatus::Trash => "trash",
            rustpress_core::PostStatus::Future => "future",
            rustpress_core::PostStatus::Inherit => "inherit",
            rustpress_core::PostStatus::Custom(s) => s.as_str(),
        }
        .to_string();
        let post_type = match &post.post_type {
            rustpress_core::PostType::Post => "post".to_string(),
            rustpress_core::PostType::Page => "page".to_string(),
            rustpress_core::PostType::Attachment => "attachment".to_string(),
            rustpress_core::PostType::Revision => "revision".to_string(),
            rustpress_core::PostType::NavMenuItem => "nav_menu_item".to_string(),
            rustpress_core::PostType::Custom(s) => s.clone(),
        };

        Self {
            id: post.id.get(),
            title: post.title.clone(),
            content: post.content.clone(),
            excerpt: post.excerpt.clone(),
            slug: post.slug.clone(),
            status,
            post_type,
            author_id: post.author_id.get(),
            date_gmt: post.created_at_gmt.to_rfc3339(),
            link: if post.slug.is_empty() {
                format!("/?p={}", post.id.get())
            } else {
                format!("/{}/", post.slug)
            },
            meta: Value::Object(meta),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateContext {
    pub site: SiteContext,
    pub posts: Vec<PostView>,
    pub post: Option<PostView>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

impl TemplateContext {
    pub fn for_index(site: SiteContext, posts: Vec<Post>) -> Self {
        Self {
            site,
            posts: posts.iter().map(PostView::from).collect(),
            post: None,
            extra: serde_json::Map::new(),
        }
    }

    pub fn for_single(site: SiteContext, post: Post) -> Self {
        let view = PostView::from(&post);
        Self {
            site,
            posts: vec![view.clone()],
            post: Some(view),
            extra: serde_json::Map::new(),
        }
    }

    pub fn insert(mut self, key: impl Into<String>, value: Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }
}
