use rustpress_core::DomainError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("database error: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("migration error: {0}")]
    Migration(String),

    #[error("data mapping error: {0}")]
    Mapping(String),

    #[error(transparent)]
    Domain(#[from] DomainError),
}

impl DbError {
    pub fn mapping(message: impl Into<String>) -> Self {
        Self::Mapping(message.into())
    }

    pub fn migration(message: impl Into<String>) -> Self {
        Self::Migration(message.into())
    }
}

impl From<DbError> for DomainError {
    fn from(value: DbError) -> Self {
        match value {
            DbError::Domain(err) => err,
            DbError::Sqlx(sqlx::Error::RowNotFound) => DomainError::not_found("row", "unknown"),
            DbError::Sqlx(err) => DomainError::Invariant(err.to_string()),
            DbError::Migration(err) => DomainError::Invariant(err),
            DbError::Mapping(msg) => DomainError::Invariant(msg),
        }
    }
}
