use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{TimeZone, Utc};
use rustpress_core::{CommentStatus, DomainError, PingStatus, Post, PostId, PostQuery, PostRepository, PostStatus, PostType, User, UserId, UserRepository};
use rustpress_hooks::HookRegistry;
use rustpress_theme::{SiteContext, ThemeEngine};
use rustpress_wasm::PluginRuntime;
use tower::ServiceExt;

use crate::{app::app, auth::JwtConfig, state::AppState};

#[derive(Clone)]
struct MockPosts {
    posts: Arc<Mutex<Vec<Post>>>,
}

impl MockPosts {
    fn new(posts: Vec<Post>) -> Self {
        Self { posts: Arc::new(Mutex::new(posts)) }
    }
}

#[async_trait]
impl PostRepository for MockPosts {
    async fn find_by_id(&self, id: PostId) -> Result<Option<Post>, DomainError> {
        let posts = self.posts.lock().map_err(|_| DomainError::Invariant("mutex poisoned".into()))?;
        Ok(posts.iter().find(|p| p.id == id).cloned())
    }

    async fn list(&self, query: PostQuery) -> Result<Vec<Post>, DomainError> {
        let posts = self.posts.lock().map_err(|_| DomainError::Invariant("mutex poisoned".into()))?;
        let mut out: Vec<Post> = posts
            .iter()
            .filter(|p| query.post_type.as_ref().map(|t| &p.post_type == t).unwrap_or(true))
            .filter(|p| query.status.as_ref().map(|s| &p.status == s).unwrap_or(true))
            .filter(|p| query.author_id.map(|a| p.author_id == a).unwrap_or(true))
            .cloned()
            .collect();
        let offset = query.offset.unwrap_or(0) as usize;
        let limit = query.limit.unwrap_or(20) as usize;
        if offset >= out.len() {
            return Ok(Vec::new());
        }
        out = out.into_iter().skip(offset).take(limit).collect();
        if !query.include_meta {
            for p in &mut out {
                p.meta.clear();
            }
        }
        Ok(out)
    }

    async fn save(&self, post: &Post) -> Result<PostId, DomainError> {
        let mut posts = self.posts.lock().map_err(|_| DomainError::Invariant("mutex poisoned".into()))?;
        let next_id = PostId::new((posts.len() as i64) + 1);
        let mut stored = post.clone();
        stored.id = next_id;
        posts.push(stored);
        Ok(next_id)
    }
}

#[derive(Clone)]
struct MockUsers {
    users: Arc<Mutex<Vec<User>>>,
}

impl MockUsers {
    fn new(users: Vec<User>) -> Self {
        Self { users: Arc::new(Mutex::new(users)) }
    }
}

#[async_trait]
impl UserRepository for MockUsers {
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, DomainError> {
        let users = self.users.lock().map_err(|_| DomainError::Invariant("mutex poisoned".into()))?;
        Ok(users.iter().find(|u| u.id == id).cloned())
    }

    async fn find_by_login(&self, login: &str) -> Result<Option<User>, DomainError> {
        let users = self.users.lock().map_err(|_| DomainError::Invariant("mutex poisoned".into()))?;
        Ok(users.iter().find(|u| u.login == login).cloned())
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let users = self.users.lock().map_err(|_| DomainError::Invariant("mutex poisoned".into()))?;
        Ok(users.iter().find(|u| u.email == email).cloned())
    }

    async fn update_password_hash(&self, id: UserId, password_hash: &str) -> Result<(), DomainError> {
        let mut users = self.users.lock().map_err(|_| DomainError::Invariant("mutex poisoned".into()))?;
        if let Some(user) = users.iter_mut().find(|u| u.id == id) {
            user.pass_hash = password_hash.to_string();
        }
        Ok(())
    }
}

fn sample_post(id: i64, status: PostStatus, title: &str) -> Post {
    let ts = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).single().expect("valid time");
    Post {
        id: PostId::new(id),
        author_id: UserId::new(1),
        created_at_gmt: ts,
        modified_at_gmt: ts,
        title: title.to_string(),
        content: "content".to_string(),
        excerpt: String::new(),
        status,
        post_type: PostType::Post,
        slug: format!("post-{id}"),
        parent_id: None,
        guid: format!("/?p={id}"),
        menu_order: 0,
        comment_status: CommentStatus::Open,
        ping_status: PingStatus::Open,
        comment_count: 0,
        meta: Vec::new(),
    }
}

fn sample_user() -> User {
    let ts = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).single().expect("valid time");
    User {
        id: UserId::new(1),
        login: "admin".to_string(),
        nicename: "admin".to_string(),
        email: "admin@example.com".to_string(),
        display_name: "Admin".to_string(),
        registered_at: ts,
        status: 0,
        roles: vec![rustpress_core::Role { name: "administrator".to_string(), capabilities: vec![rustpress_core::Capability::new("edit_posts")] }],
        pass_hash: "$P$612345678U1QdGJQj/LH52EnuhEn170".to_string(), // phpass "password"
    }
}

fn test_state(posts: Vec<Post>, users: Vec<User>) -> (AppState, Arc<Mutex<Vec<User>>>) {
    let user_store = Arc::new(Mutex::new(users));
    let users_repo = MockUsers { users: user_store.clone() };
    let state = AppState::new(
        Arc::new(MockPosts::new(posts)),
        Arc::new(users_repo),
        JwtConfig { secret: "test-secret".to_string(), ttl_minutes: 60 },
        ThemeEngine::with_builtins().expect("theme"),
        SiteContext::default(),
        PluginRuntime::new().expect("plugins"),
        HookRegistry::new(),
    );
    (state, user_store)
}

async fn body_json(resp: axum::response::Response) -> serde_json::Value {
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.expect("body");
    serde_json::from_slice(&bytes).expect("json")
}

#[tokio::test]
async fn list_posts_defaults_to_published_for_anon() {
    let (state, _) = test_state(
        vec![
            sample_post(1, PostStatus::Publish, "Pub"),
            sample_post(2, PostStatus::Draft, "Draft"),
        ],
        vec![sample_user()],
    );
    let req = Request::builder().uri("/wp-json/wp/v2/posts").body(Body::empty()).unwrap();
    let resp = app(state).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let json = body_json(resp).await;
    let arr = json.as_array().expect("array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["title"]["rendered"], "Pub");
}

#[tokio::test]
async fn list_draft_posts_requires_auth() {
    let (state, _) = test_state(vec![sample_post(1, PostStatus::Draft, "Draft")], vec![sample_user()]);
    let req = Request::builder().uri("/wp-json/wp/v2/posts?status=draft").body(Body::empty()).unwrap();
    let resp = app(state).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn get_draft_post_hides_from_anon() {
    let (state, _) = test_state(vec![sample_post(2, PostStatus::Draft, "Draft")], vec![sample_user()]);
    let req = Request::builder().uri("/wp-json/wp/v2/posts/2").body(Body::empty()).unwrap();
    let resp = app(state).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn login_rehashes_legacy_password() {
    let (state, users) = test_state(Vec::new(), vec![sample_user()]);
    let req = Request::builder()
        .method("POST")
        .uri("/wp-json/wp/v2/auth/token")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"username":"admin","password":"password"}"#))
        .unwrap();
    let resp = app(state).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let json = body_json(resp).await;
    assert_eq!(json["user_login"], "admin");
    assert!(json["token"].as_str().unwrap().len() > 20);

    let users = users.lock().unwrap();
    assert!(users[0].pass_hash.starts_with("$argon2"), "expected rehashed argon2, got {}", users[0].pass_hash);
}

#[tokio::test]
async fn create_post_requires_auth_and_capability() {
    let (state, _) = test_state(Vec::new(), vec![sample_user()]);
    let req = Request::builder()
        .method("POST")
        .uri("/wp-json/wp/v2/posts")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"title":"Hi","content":"x","status":"publish"}"#))
        .unwrap();
    let resp = app(state.clone()).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // login to get token
    let login_req = Request::builder()
        .method("POST")
        .uri("/wp-json/wp/v2/auth/token")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"username":"admin","password":"password"}"#))
        .unwrap();
    let login_resp = app(state.clone()).oneshot(login_req).await.unwrap();
    let login_json = body_json(login_resp).await;
    let token = login_json["token"].as_str().unwrap();

    let req = Request::builder()
        .method("POST")
        .uri("/wp-json/wp/v2/posts")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::from(r#"{"title":"Hi","content":"x","status":"publish"}"#))
        .unwrap();
    let resp = app(state).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let json = body_json(resp).await;
    assert_eq!(json["title"]["rendered"], "Hi");
    assert_eq!(json["status"], "publish");
}

#[tokio::test]
async fn users_me_returns_profile() {
    let (state, _) = test_state(Vec::new(), vec![sample_user()]);
    let login_req = Request::builder()
        .method("POST")
        .uri("/wp-json/wp/v2/auth/token")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"username":"admin","password":"password"}"#))
        .unwrap();
    let login_resp = app(state.clone()).oneshot(login_req).await.unwrap();
    let token = body_json(login_resp).await["token"].as_str().unwrap().to_string();

    let req = Request::builder()
        .uri("/wp-json/wp/v2/users/me")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let resp = app(state).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let json = body_json(resp).await;
    assert_eq!(json["login"], "admin");
    assert!(json["capabilities"].as_array().unwrap().iter().any(|v| v == "edit_posts"));
}
