use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum HookError {
    #[error("action handler failed on '{hook}' (priority {priority}): {message}")]
    ActionHandler {
        hook: &'static str,
        priority: i32,
        message: String,
    },

    #[error("filter handler failed on '{hook}' (priority {priority}): {message}")]
    FilterHandler {
        hook: &'static str,
        priority: i32,
        message: String,
    },
}
