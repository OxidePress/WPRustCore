use crate::{error::DbError, pool::DbPool};

/// Runs the built-in schema migration for the active backend.
///
/// This uses versioned SQL embedded at compile time so the binary is self-contained.
pub async fn run(pool: &DbPool) -> Result<(), DbError> {
    match pool {
        DbPool::Postgres(pool) => {
            sqlx::query(include_str!("../migrations/postgres/0001_wp_core.sql"))
                .execute(pool)
                .await?;
            Ok(())
        }
        DbPool::MySql(pool) => {
            // MySQL driver executes one statement at a time; split conservatively on ';'.
            for stmt in split_sql_statements(include_str!("../migrations/mysql/0001_wp_core.sql")) {
                sqlx::query(stmt).execute(pool).await?;
            }
            Ok(())
        }
    }
}

fn split_sql_statements(sql: &str) -> Vec<&str> {
    sql.split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter(|s| !s.lines().all(|line| line.trim_start().starts_with("--") || line.trim().is_empty()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::split_sql_statements;

    #[test]
    fn splits_mysql_statements() {
        let sql = "CREATE TABLE a(id INT); -- cmt\nCREATE TABLE b(id INT);";
        let stmts = split_sql_statements(sql);
        assert_eq!(stmts.len(), 2);
    }
}
