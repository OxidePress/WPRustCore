use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use tokio::sync::RwLock;
use tracing::{error, warn};

use crate::action::{ActionHandler, ActionPayload, ActionRegistration};
use crate::filter::{FilterHandler, FilterRegistration, FilterValue};

/// Typed hook key. Using a key type instead of raw strings prevents accidental
/// type mismatches (e.g. registering a `String` filter under a hook that is
/// later applied as `i64`).
pub trait HookKey: Send + Sync + 'static {
    type Value: Clone + Send + Sync + 'static;
    const NAME: &'static str;
}

/// Action hook key marker.
pub trait ActionKey: HookKey where Self::Value: ActionPayload {}
impl<T> ActionKey for T
where
    T: HookKey,
    T::Value: ActionPayload,
{
}

/// Filter hook key marker.
pub trait FilterKey: HookKey where Self::Value: FilterValue {}
impl<T> FilterKey for T
where
    T: HookKey,
    T::Value: FilterValue,
{
}

#[derive(Clone)]
struct StoredEntry {
    priority: i32,
    sequence: u64,
    inner: Arc<dyn Any + Send + Sync>,
}

impl StoredEntry {
    fn new<T: Send + Sync + 'static>(priority: i32, sequence: u64, value: T) -> Self {
        Self {
            priority,
            sequence,
            inner: Arc::new(value),
        }
    }
}

fn sort_entries(entries: &mut [StoredEntry]) {
    entries.sort_by(|a, b| a.priority.cmp(&b.priority).then(a.sequence.cmp(&b.sequence)));
}

#[derive(Default)]
pub struct HookRegistry {
    actions: RwLock<HashMap<&'static str, Vec<StoredEntry>>>,
    filters: RwLock<HashMap<&'static str, Vec<StoredEntry>>>,
    sequence: AtomicU64,
}

impl HookRegistry {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn next_sequence(&self) -> u64 {
        self.sequence.fetch_add(1, Ordering::Relaxed)
    }

    pub async fn add_action<T>(&self, name: &'static str, priority: i32, handler: ActionHandler<T>)
    where
        T: ActionPayload,
    {
        let mut map = self.actions.write().await;
        let list = map.entry(name).or_default();
        list.push(StoredEntry::new(
            priority,
            self.next_sequence(),
            ActionRegistration::<T> {
                priority,
                sequence: 0,
                handler,
            },
        ));
        sort_entries(list);
    }

    pub async fn add_action_for<K>(&self, priority: i32, handler: ActionHandler<K::Value>)
    where
        K: ActionKey,
    {
        self.add_action::<K::Value>(K::NAME, priority, handler).await;
    }

    pub async fn do_action<T>(&self, name: &'static str, payload: T)
    where
        T: ActionPayload,
    {
        let handlers: Vec<ActionRegistration<T>> = {
            let map = self.actions.read().await;
            map.get(name)
                .map(|entries| {
                    entries
                        .iter()
                        .filter_map(|entry| {
                            entry
                                .inner
                                .as_ref()
                                .downcast_ref::<ActionRegistration<T>>()
                                .cloned()
                        })
                        .collect()
                })
                .unwrap_or_default()
        };

        for reg in handlers {
            if let Err(message) = (reg.handler)(payload.clone()).await {
                error!(hook = name, priority = reg.priority, %message, "action handler failed");
            }
        }
    }

    pub async fn do_action_for<K>(&self, payload: K::Value)
    where
        K: ActionKey,
    {
        self.do_action::<K::Value>(K::NAME, payload).await;
    }

    pub async fn add_filter<T>(&self, name: &'static str, priority: i32, handler: FilterHandler<T>)
    where
        T: FilterValue,
    {
        let mut map = self.filters.write().await;
        let list = map.entry(name).or_default();
        list.push(StoredEntry::new(
            priority,
            self.next_sequence(),
            FilterRegistration::<T> {
                priority,
                sequence: 0,
                handler,
            },
        ));
        sort_entries(list);
    }

    pub async fn add_filter_for<K>(&self, priority: i32, handler: FilterHandler<K::Value>)
    where
        K: FilterKey,
    {
        self.add_filter::<K::Value>(K::NAME, priority, handler).await;
    }

    pub async fn apply_filters<T>(&self, name: &'static str, mut value: T) -> T
    where
        T: FilterValue,
    {
        let handlers: Vec<FilterRegistration<T>> = {
            let map = self.filters.read().await;
            let Some(entries) = map.get(name) else {
                return value;
            };
            let mut matched = Vec::with_capacity(entries.len());
            for entry in entries {
                match entry
                    .inner
                    .as_ref()
                    .downcast_ref::<FilterRegistration<T>>()
                {
                    Some(reg) => matched.push(reg.clone()),
                    None => {
                        warn!(hook = name, "filter registration type mismatch; skipping");
                    }
                }
            }
            matched
        };

        for reg in handlers {
            match (reg.handler)(value.clone()).await {
                Ok(next) => value = next,
                Err(message) => {
                    error!(hook = name, priority = reg.priority, %message, "filter handler failed; keeping previous value");
                }
            }
        }

        value
    }

    pub async fn apply_filters_for<K>(&self, value: K::Value) -> K::Value
    where
        K: FilterKey,
    {
        self.apply_filters::<K::Value>(K::NAME, value).await
    }

    /// Returns number of registered action handlers for a hook name (all types).
    pub async fn action_count(&self, name: &'static str) -> usize {
        let map = self.actions.read().await;
        map.get(name).map_or(0, Vec::len)
    }

    /// Returns number of registered filter handlers for a hook name (all types).
    pub async fn filter_count(&self, name: &'static str) -> usize {
        let map = self.filters.read().await;
        map.get(name).map_or(0, Vec::len)
    }
}
