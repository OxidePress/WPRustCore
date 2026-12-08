use async_trait::async_trait;
use rustpress_core::{DomainError, User, UserId, UserRepository};

use crate::{error::DbError, mappings::user_row_to_domain, mappings::UserRow, pool::DbPool};

#[derive(Clone)]
pub struct SqlxUserRepository {
    pool: DbPool,
}

impl SqlxUserRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for SqlxUserRepository {
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, DomainError> {
        let res: Result<Option<User>, DbError> = async {
            match &self.pool {
                DbPool::Postgres(pool) => {
                    let row = sqlx::query_as::<_, UserRow>(
                        "SELECT id, user_login, user_pass, user_nicename, user_email, user_registered, user_status, display_name FROM wp_users WHERE id = $1",
                    )
                    .bind(id.get())
                    .fetch_optional(pool)
                    .await?;
                    Ok(row.map(|r| user_row_to_domain(r, Vec::new())))
                }
                DbPool::MySql(pool) => {
                    let row = sqlx::query_as::<_, UserRow>(
                        "SELECT id, user_login, user_pass, user_nicename, user_email, user_registered, user_status, display_name FROM wp_users WHERE id = ?",
                    )
                    .bind(id.get())
                    .fetch_optional(pool)
                    .await?;
                    Ok(row.map(|r| user_row_to_domain(r, Vec::new())))
                }
            }
        }
        .await;
        res.map_err(Into::into)
    }

    async fn find_by_login(&self, login: &str) -> Result<Option<User>, DomainError> {
        let res: Result<Option<User>, DbError> = async {
            match &self.pool {
                DbPool::Postgres(pool) => {
                    let row = sqlx::query_as::<_, UserRow>(
                        "SELECT id, user_login, user_pass, user_nicename, user_email, user_registered, user_status, display_name FROM wp_users WHERE user_login = $1",
                    )
                    .bind(login)
                    .fetch_optional(pool)
                    .await?;
                    Ok(row.map(|r| user_row_to_domain(r, Vec::new())))
                }
                DbPool::MySql(pool) => {
                    let row = sqlx::query_as::<_, UserRow>(
                        "SELECT id, user_login, user_pass, user_nicename, user_email, user_registered, user_status, display_name FROM wp_users WHERE user_login = ?",
                    )
                    .bind(login)
                    .fetch_optional(pool)
                    .await?;
                    Ok(row.map(|r| user_row_to_domain(r, Vec::new())))
                }
            }
        }
        .await;
        res.map_err(Into::into)
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let res: Result<Option<User>, DbError> = async {
            match &self.pool {
                DbPool::Postgres(pool) => {
                    let row = sqlx::query_as::<_, UserRow>(
                        "SELECT id, user_login, user_pass, user_nicename, user_email, user_registered, user_status, display_name FROM wp_users WHERE user_email = $1",
                    )
                    .bind(email)
                    .fetch_optional(pool)
                    .await?;
                    Ok(row.map(|r| user_row_to_domain(r, Vec::new())))
                }
                DbPool::MySql(pool) => {
                    let row = sqlx::query_as::<_, UserRow>(
                        "SELECT id, user_login, user_pass, user_nicename, user_email, user_registered, user_status, display_name FROM wp_users WHERE user_email = ?",
                    )
                    .bind(email)
                    .fetch_optional(pool)
                    .await?;
                    Ok(row.map(|r| user_row_to_domain(r, Vec::new())))
                }
            }
        }
        .await;
        res.map_err(Into::into)
    }

    async fn update_password_hash(&self, id: UserId, password_hash: &str) -> Result<(), DomainError> {
        let res: Result<(), DbError> = async {
            match &self.pool {
                DbPool::Postgres(pool) => {
                    sqlx::query("UPDATE wp_users SET user_pass = $1 WHERE id = $2")
                        .bind(password_hash)
                        .bind(id.get())
                        .execute(pool)
                        .await?;
                    Ok(())
                }
                DbPool::MySql(pool) => {
                    sqlx::query("UPDATE wp_users SET user_pass = ? WHERE id = ?")
                        .bind(password_hash)
                        .bind(id.get())
                        .execute(pool)
                        .await?;
                    Ok(())
                }
            }
        }
        .await;
        res.map_err(Into::into)
    }
}
