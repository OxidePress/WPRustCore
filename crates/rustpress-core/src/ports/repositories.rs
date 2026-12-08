use async_trait::async_trait;

use crate::domain::{
    DomainError, Post, PostId, PostMeta, PostType, TermAssignment, TermId, User, UserId,
};

#[derive(Debug, Clone, Default)]
pub struct PostQuery {
    pub post_type: Option<PostType>,
    pub status: Option<crate::domain::PostStatus>,
    pub author_id: Option<UserId>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub include_meta: bool,
}

#[async_trait]
pub trait PostRepository: Send + Sync {
    async fn find_by_id(&self, id: PostId) -> Result<Option<Post>, DomainError>;
    async fn list(&self, query: PostQuery) -> Result<Vec<Post>, DomainError>;
    async fn save(&self, post: &Post) -> Result<PostId, DomainError>;
}

#[async_trait]
pub trait PostMetaRepository: Send + Sync {
    async fn find_by_post_id(&self, post_id: PostId) -> Result<Vec<PostMeta>, DomainError>;
    async fn upsert(&self, meta: &PostMeta) -> Result<i64, DomainError>;
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, DomainError>;
    async fn find_by_login(&self, login: &str) -> Result<Option<User>, DomainError>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError>;
    async fn update_password_hash(&self, id: UserId, password_hash: &str) -> Result<(), DomainError>;
}

#[async_trait]
pub trait TermRepository: Send + Sync {
    async fn find_by_id(&self, id: TermId) -> Result<Option<TermAssignment>, DomainError>;
    async fn list_for_post(&self, post_id: PostId) -> Result<Vec<TermAssignment>, DomainError>;
}

#[async_trait]
pub trait OptionRepository: Send + Sync {
    async fn get(&self, key: &str) -> Result<Option<String>, DomainError>;
    async fn set(&self, key: &str, value: &str) -> Result<(), DomainError>;
}
