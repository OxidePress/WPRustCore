use chrono::{DateTime, NaiveDateTime, Utc};
use rustpress_core::{Role, User, UserId};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct UserRow {
    pub id: i64,
    pub user_login: String,
    pub user_pass: String,
    pub user_nicename: String,
    pub user_email: String,
    pub user_registered: NaiveDateTime,
    pub user_status: i32,
    pub display_name: String,
}

fn naive_to_utc(dt: NaiveDateTime) -> DateTime<Utc> {
    DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)
}

pub fn user_row_to_domain(row: UserRow, roles: Vec<Role>) -> User {
    User {
        id: UserId::new(row.id),
        login: row.user_login,
        nicename: row.user_nicename,
        email: row.user_email,
        display_name: row.display_name,
        registered_at: naive_to_utc(row.user_registered),
        status: row.user_status,
        roles,
        pass_hash: row.user_pass,
    }
}
