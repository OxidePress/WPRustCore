use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ids::PostId;

/// Typed representation of WordPress post meta values.
/// WordPress stores meta as strings; adapters can decode into richer types while
/// preserving an exact string fallback for round-tripping unknown formats.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum MetaValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Json(Value),
}

impl MetaValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value.as_str()),
            _ => None,
        }
    }
}

impl From<String> for MetaValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for MetaValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

/// Maps conceptually to `wp_postmeta`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostMeta {
    pub meta_id: i64,
    pub post_id: PostId,
    pub key: String,
    pub value: MetaValue,
}
