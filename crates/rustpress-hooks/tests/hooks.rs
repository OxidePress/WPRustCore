use std::sync::{Arc, Mutex};

use rustpress_hooks::{HookKey, HookRegistry};

struct TitleFilter;
impl HookKey for TitleFilter {
    type Value = String;
    const NAME: &'static str = "the_title";
}

struct SavePostAction;
impl HookKey for SavePostAction {
    type Value = i64;
    const NAME: &'static str = "save_post";
}

#[tokio::test]
async fn filter_pipeline_runs_in_priority_order() {
    let hooks = HookRegistry::new();

    hooks
        .add_filter_for::<TitleFilter>(
            20,
            Arc::new(|value| Box::pin(async move { Ok(format!("{value}!")) })),
        )
        .await;
    hooks
        .add_filter_for::<TitleFilter>(
            10,
            Arc::new(|value| Box::pin(async move { Ok(format!("hi {value}")) })),
        )
        .await;

    let out = hooks.apply_filters_for::<TitleFilter>("wp".to_string()).await;
    assert_eq!(out, "hi wp!");
}

#[tokio::test]
async fn action_handlers_receive_payload() {
    let hooks = HookRegistry::new();
    let seen: Arc<Mutex<Vec<i64>>> = Arc::new(Mutex::new(Vec::new()));
    let seen_clone = Arc::clone(&seen);

    hooks
        .add_action_for::<SavePostAction>(
            10,
            Arc::new(move |post_id| {
                let seen = Arc::clone(&seen_clone);
                Box::pin(async move {
                    let mut guard = seen.lock().map_err(|_| "poisoned mutex".to_string())?;
                    guard.push(post_id);
                    Ok(())
                })
            }),
        )
        .await;

    hooks.do_action_for::<SavePostAction>(42).await;

    let guard = seen.lock().expect("mutex not poisoned");
    assert_eq!(&*guard, &[42]);
}

#[tokio::test]
async fn failing_filter_keeps_previous_value() {
    let hooks = HookRegistry::new();

    hooks
        .add_filter::<String>(
            "name",
            10,
            Arc::new(|_value| Box::pin(async move { Err("boom".to_string()) })),
        )
        .await;
    hooks
        .add_filter::<String>(
            "name",
            20,
            Arc::new(|value| Box::pin(async move { Ok(format!("{value}-ok")) })),
        )
        .await;

    let out = hooks.apply_filters("name", "seed".to_string()).await;
    assert_eq!(out, "seed-ok");
}
