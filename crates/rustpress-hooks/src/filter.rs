use std::{future::Future, pin::Pin, sync::Arc};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Filter values flow through a pipeline; clone is required so a failed handler
/// can keep the previous value without partial-move hazards.
pub trait FilterValue: Clone + Send + Sync + 'static {}

impl<T> FilterValue for T where T: Clone + Send + Sync + 'static {}

pub type FilterHandler<T> =
    Arc<dyn Fn(T) -> BoxFuture<'static, Result<T, String>> + Send + Sync>;

#[derive(Clone)]
pub struct FilterRegistration<T: FilterValue> {
    pub priority: i32,
    pub sequence: u64,
    pub handler: FilterHandler<T>,
}
