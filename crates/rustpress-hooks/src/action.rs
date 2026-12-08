use std::{future::Future, pin::Pin, sync::Arc};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Action payloads must be cloneable so the same event can be fanned out to
/// multiple handlers without moving ownership.
pub trait ActionPayload: Clone + Send + Sync + 'static {}

impl<T> ActionPayload for T where T: Clone + Send + Sync + 'static {}

pub type ActionHandler<T> =
    Arc<dyn Fn(T) -> BoxFuture<'static, Result<(), String>> + Send + Sync>;

#[derive(Clone)]
pub struct ActionRegistration<T: ActionPayload> {
    pub priority: i32,
    pub sequence: u64,
    pub handler: ActionHandler<T>,
}
