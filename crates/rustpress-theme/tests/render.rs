use chrono::{TimeZone, Utc};
use rustpress_core::{CommentStatus, MetaValue, PingStatus, Post, PostId, PostMeta, PostStatus, PostType, UserId};
use rustpress_theme::{SiteContext, TemplateContext, ThemeEngine};

fn sample_post(title: &str, slug: &str) -> Post {
    Post {
        id: PostId::new(1),
        author_id: UserId::new(2),
        created_at_gmt: Utc.with_ymd_and_hms(2026, 3, 8, 12, 0, 0).single().expect("valid date"),
        modified_at_gmt: Utc.with_ymd_and_hms(2026, 3, 8, 12, 0, 0).single().expect("valid date"),
        title: title.to_string(),
        content: "<p>Hello <strong>world</strong></p>".to_string(),
        excerpt: "Hello world".to_string(),
        status: PostStatus::Publish,
        post_type: PostType::Post,
        slug: slug.to_string(),
        parent_id: None,
        guid: "https://example.test/?p=1".to_string(),
        menu_order: 0,
        comment_status: CommentStatus::Open,
        ping_status: PingStatus::Open,
        comment_count: 0,
        meta: vec![PostMeta {
            meta_id: 1,
            post_id: PostId::new(1),
            key: "color".to_string(),
            value: MetaValue::String("blue".to_string()),
        }],
    }
}

#[test]
fn renders_index_with_posts() {
    let engine = ThemeEngine::with_builtins().expect("engine");
    let ctx = TemplateContext::for_index(SiteContext::default(), vec![sample_post("My Post", "my-post")]);
    let html = engine.render("index.html", &ctx).expect("render");
    assert!(html.contains("WPRustCore"));
    assert!(html.contains("My Post"));
    assert!(html.contains("/my-post/"));
    assert!(html.contains("Hello world"));
}

#[test]
fn renders_single_post() {
    let engine = ThemeEngine::with_builtins().expect("engine");
    let ctx = TemplateContext::for_single(SiteContext::default(), sample_post("Single", "single"));
    let html = engine.render("single.html", &ctx).expect("render");

    assert!(html.contains("Single"));
    assert!(html.contains("<p>Hello <strong>world</strong></p>"));
}

#[test]
fn escapes_title_by_default() {
    let engine = ThemeEngine::with_builtins().expect("engine");
    let mut post = sample_post("<script>xss</script>", "x");
    post.content = "<p>safe content</p>".to_string();
    let ctx = TemplateContext::for_single(SiteContext::default(), post);
    let html = engine.render("single.html", &ctx).expect("render");
    assert!(!html.contains("<script>xss</script>"));
    assert!(html.contains("&lt;script&gt;xss&lt;&#x2f;script&gt;"));
    assert!(html.contains("<p>safe content</p>"));
}

#[test]
fn renders_404_template() {
    let engine = ThemeEngine::with_builtins().expect("engine");
    let ctx = TemplateContext::for_index(SiteContext::default(), vec![]);
    let html = engine.render("404.html", &ctx).expect("render");
    assert!(html.contains("404"));
}
