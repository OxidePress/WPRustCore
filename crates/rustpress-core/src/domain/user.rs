use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::ids::UserId;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct Capability(pub String);

impl Capability {
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }
}

impl From<&str> for Capability {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Role {
    pub name: String,
    #[serde(default)]
    pub capabilities: Vec<Capability>,
}

impl Role {
    pub fn can(&self, capability: &str) -> bool {
        self.capabilities.iter().any(|c| c.0 == capability)
    }
}

/// Core user entity. Maps to `wp_users` + role/capability metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct User {
    pub id: UserId,
    pub login: String,
    pub nicename: String,
    pub email: String,
    pub display_name: String,
    pub registered_at: DateTime<Utc>,
    pub status: i32,
    #[serde(default)]
    pub roles: Vec<Role>,
    /// Password hash is intentionally excluded from serialized API payloads.
    #[serde(skip_serializing, default)]
    pub pass_hash: String,
}

impl User {
    pub fn has_capability(&self, capability: &str) -> bool {
        self.roles.iter().any(|role| role.can(capability))
    }
}
