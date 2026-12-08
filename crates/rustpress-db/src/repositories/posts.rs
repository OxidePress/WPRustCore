use async_trait::async_trait;
use rustpress_core::{DomainError, Post, PostId, PostQuery, PostRepository};
use serde_json::Value;
use sqlx::{MySqlPool, PgPool, Row};

use crate::error::DbError;
use crate::mappings::{meta_row_to_domain, post_row_to_domain, PostMetaRow, PostRow};
use crate::pool::DbPool;

#[derive(Clone)]
pub struct SqlxPostRepository {
    pool: DbPool,
}

impl SqlxPostRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    async fn find_by_id_pg(&self, pool: &PgPool, id: PostId) -> Result<Option<Post>, DbError> {
        // Single query: post + aggregated meta JSONB (avoids N+1 wp_posts/wp_postmeta).
        let row = sqlx::query(
            r#"
            SELECT p.id, p.post_author, p.post_date_gmt, p.post_modified_gmt, p.post_title, p.post_content,
                   p.post_excerpt, p.post_status, p.post_type, p.post_name, p.post_parent, p.guid, p.menu_order,
                   p.comment_status, p.ping_status, p.comment_count,
                   COALESCE(
                     jsonb_agg(
                       jsonb_build_object(
                         'meta_id', m.meta_id,
                         'post_id', m.post_id,
                         'meta_key', m.meta_key,
                         'meta_value', m.meta_value
                       ) ORDER BY m.meta_id
                     ) FILTER (WHERE m.meta_id IS NOT NULL),
                     '[]'::jsonb
                   ) AS meta
            FROM wp_posts p
            LEFT JOIN wp_postmeta m ON m.post_id = p.id
            WHERE p.id = $1
            GROUP BY p.id
            "#,
        )
        .bind(id.get())
        .fetch_optional(pool)
        .await?;

        let Some(row) = row else { return Ok(None); };
        let post_row = pg_row_to_post_row(&row)?;
        let meta = parse_meta_json(row.try_get::<Value, _>("meta").map_err(|e| DbError::mapping(e.to_string()))?, post_row.id)?;
        Ok(Some(post_row_to_domain(post_row, meta)))
    }

    async fn find_by_id_mysql(&self, pool: &MySqlPool, id: PostId) -> Result<Option<Post>, DbError> {
        // Two queries (post + meta) to avoid N+1 and avoid MySQL JSON_ARRAYAGG NULL edge cases.
        let row = sqlx::query_as::<_, PostRow>(
            r#"
            SELECT id, post_author, post_date_gmt, post_modified_gmt, post_title, post_content,
                   post_excerpt, post_status, post_type, post_name, post_parent, guid, menu_order,
                   comment_status, ping_status, comment_count
            FROM wp_posts WHERE id = ?
            "#,
        )
        .bind(id.get())
        .fetch_optional(pool)
        .await?;

        let Some(row) = row else { return Ok(None); };
        let meta_rows = fetch_meta_mysql(pool, &[row.id]).await?;
        let mut posts = hydrate_posts(vec![row], meta_rows)?;
        Ok(posts.pop())
    }

    async fn list_pg(&self, pool: &PgPool, query: PostQuery) -> Result<Vec<Post>, DbError> {
        let rows = sqlx::query_as::<_, PostRow>(
            r#"
            SELECT id, post_author, post_date_gmt, post_modified_gmt, post_title, post_content,
                   post_excerpt, post_status, post_type, post_name, post_parent, guid, menu_order,
                   comment_status, ping_status, comment_count
            FROM wp_posts
            WHERE ($1::text IS NULL OR post_type = $1)
              AND ($2::text IS NULL OR post_status = $2)
              AND ($3::bigint IS NULL OR post_author = $3)
            ORDER BY post_date_gmt DESC
            LIMIT $4 OFFSET $5
            "#,
        )
        .bind(query.post_type.as_ref().map(post_type_to_db))
        .bind(query.status.as_ref().map(post_status_to_db))
        .bind(query.author_id.map(|id| id.get()))
        .bind(i64::from(query.limit.unwrap_or(20)))
        .bind(i64::from(query.offset.unwrap_or(0)))
        .fetch_all(pool)
        .await?;

        let ids: Vec<i64> = rows.iter().map(|r| r.id).collect();
        let meta_rows = if query.include_meta {
            fetch_meta_pg(pool, &ids).await?
        } else {
            Vec::new()
        };
        hydrate_posts(rows, meta_rows)
    }

    async fn list_mysql(&self, pool: &MySqlPool, query: PostQuery) -> Result<Vec<Post>, DbError> {
        let rows = sqlx::query_as::<_, PostRow>(
            r#"
            SELECT id, post_author, post_date_gmt, post_modified_gmt, post_title, post_content,
                   post_excerpt, post_status, post_type, post_name, post_parent, guid, menu_order,
                   comment_status, ping_status, comment_count
            FROM wp_posts
            WHERE (? IS NULL OR post_type = ?)
              AND (? IS NULL OR post_status = ?)
              AND (? IS NULL OR post_author = ?)
            ORDER BY post_date_gmt DESC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(query.post_type.as_ref().map(post_type_to_db))
        .bind(query.post_type.as_ref().map(post_type_to_db))
        .bind(query.status.as_ref().map(post_status_to_db))
        .bind(query.status.as_ref().map(post_status_to_db))
        .bind(query.author_id.map(|id| id.get()))
        .bind(query.author_id.map(|id| id.get()))
        .bind(query.limit.unwrap_or(20))
        .bind(query.offset.unwrap_or(0))
        .fetch_all(pool)
        .await?;

        let ids: Vec<i64> = rows.iter().map(|r| r.id).collect();
        let meta_rows = if query.include_meta {
            fetch_meta_mysql(pool, &ids).await?
        } else {
            Vec::new()
        };
        hydrate_posts(rows, meta_rows)
    }
}

#[async_trait]
impl PostRepository for SqlxPostRepository {
    async fn find_by_id(&self, id: PostId) -> Result<Option<Post>, DomainError> {
        let result: Result<Option<Post>, DbError> = async {
            match &self.pool {
                DbPool::Postgres(pool) => self.find_by_id_pg(pool, id).await,
                DbPool::MySql(pool) => self.find_by_id_mysql(pool, id).await,
            }
        }
        .await;
        result.map_err(Into::into)
    }

    async fn list(&self, query: PostQuery) -> Result<Vec<Post>, DomainError> {
        let result: Result<Vec<Post>, DbError> = async {
            match &self.pool {
                DbPool::Postgres(pool) => self.list_pg(pool, query).await,
                DbPool::MySql(pool) => self.list_mysql(pool, query).await,
            }
        }
        .await;
        result.map_err(Into::into)
    }

    async fn save(&self, post: &Post) -> Result<PostId, DomainError> {
        let result: Result<PostId, DbError> = async {
            match &self.pool {
                DbPool::Postgres(pool) => save_pg(pool, post).await,
                DbPool::MySql(pool) => save_mysql(pool, post).await,
            }
        }
        .await;
        result.map_err(Into::into)
    }
}

async fn fetch_meta_pg(pool: &PgPool, post_ids: &[i64]) -> Result<Vec<PostMetaRow>, DbError> {
    if post_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, PostMetaRow>(
        "SELECT meta_id, post_id, meta_key, meta_value
         FROM wp_postmeta
         WHERE post_id = ANY($1)
         ORDER BY post_id, meta_id",
    )
    .bind(post_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

async fn fetch_meta_mysql(pool: &MySqlPool, post_ids: &[i64]) -> Result<Vec<PostMetaRow>, DbError> {
    if post_ids.is_empty() {
        return Ok(Vec::new());
    }
    let placeholders = std::iter::repeat_n("?", post_ids.len()).collect::<Vec<_>>().join(",");
    let sql = format!(
        "SELECT meta_id, post_id, meta_key, meta_value
         FROM wp_postmeta
         WHERE post_id IN ({placeholders})
         ORDER BY post_id, meta_id"
    );
    let mut query = sqlx::query_as::<_, PostMetaRow>(&sql);
    for id in post_ids {
        query = query.bind(*id);
    }
    Ok(query.fetch_all(pool).await?)
}

fn hydrate_posts(rows: Vec<PostRow>, meta_rows: Vec<PostMetaRow>) -> Result<Vec<Post>, DbError> {
    use std::collections::HashMap;
    let mut grouped: HashMap<i64, Vec<rustpress_core::PostMeta>> = HashMap::new();
    for row in meta_rows {
        let post_id = row.post_id;
        let meta = meta_row_to_domain(row)?;
        grouped.entry(post_id).or_default().push(meta);
    }
    Ok(rows
        .into_iter()
        .map(|row| {
            let meta = grouped.remove(&row.id).unwrap_or_default();
            post_row_to_domain(row, meta)
        })
        .collect())
}

fn parse_meta_json(value: Value, fallback_post_id: i64) -> Result<Vec<rustpress_core::PostMeta>, DbError> {
    let arr = match value {
        Value::Array(items) => items,
        Value::Null => return Ok(Vec::new()),
        other => return Err(DbError::mapping(format!("expected meta array, got {other}"))),
    };

    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let obj = match item {
            Value::Object(map) => map,
            Value::Null => continue,
            other => return Err(DbError::mapping(format!("expected meta object, got {other}"))),
        };
        let meta_id = obj.get("meta_id").and_then(Value::as_i64).unwrap_or(0);
        let post_id = obj
            .get("post_id")
            .and_then(Value::as_i64)
            .unwrap_or(fallback_post_id);
        let key = obj
            .get("meta_key")
            .and_then(Value::as_str)
            .ok_or_else(|| DbError::mapping("meta_key missing in aggregated meta"))?
            .to_string();
        let raw_value = obj.get("meta_value").and_then(|v| match v {
            Value::Null => None,
            Value::String(s) => Some(s.clone()),
            other => Some(other.to_string()),
        });
        let row = PostMetaRow {
            meta_id,
            post_id,
            meta_key: Some(key),
            meta_value: raw_value,
        };
        out.push(meta_row_to_domain(row)?);
    }
    Ok(out)
}

fn pg_row_to_post_row(row: &sqlx::postgres::PgRow) -> Result<PostRow, DbError> {
    Ok(PostRow {
        id: row.try_get("id").map_err(|e| DbError::mapping(e.to_string()))?,
        post_author: row.try_get("post_author").map_err(|e| DbError::mapping(e.to_string()))?,
        post_date_gmt: row.try_get("post_date_gmt").map_err(|e| DbError::mapping(e.to_string()))?,
        post_modified_gmt: row.try_get("post_modified_gmt").map_err(|e| DbError::mapping(e.to_string()))?,
        post_title: row.try_get("post_title").map_err(|e| DbError::mapping(e.to_string()))?,
        post_content: row.try_get("post_content").map_err(|e| DbError::mapping(e.to_string()))?,
        post_excerpt: row.try_get("post_excerpt").map_err(|e| DbError::mapping(e.to_string()))?,
        post_status: row.try_get("post_status").map_err(|e| DbError::mapping(e.to_string()))?,
        post_type: row.try_get("post_type").map_err(|e| DbError::mapping(e.to_string()))?,
        post_name: row.try_get("post_name").map_err(|e| DbError::mapping(e.to_string()))?,
        post_parent: row.try_get("post_parent").map_err(|e| DbError::mapping(e.to_string()))?,
        guid: row.try_get("guid").map_err(|e| DbError::mapping(e.to_string()))?,
        menu_order: row.try_get("menu_order").map_err(|e| DbError::mapping(e.to_string()))?,
        comment_status: row.try_get("comment_status").map_err(|e| DbError::mapping(e.to_string()))?,
        ping_status: row.try_get("ping_status").map_err(|e| DbError::mapping(e.to_string()))?,
        comment_count: row.try_get("comment_count").map_err(|e| DbError::mapping(e.to_string()))?,
    })
}

fn post_status_to_db(status: &rustpress_core::PostStatus) -> String {
    match status {
        rustpress_core::PostStatus::Publish => "publish".to_string(),
        rustpress_core::PostStatus::Draft => "draft".to_string(),
        rustpress_core::PostStatus::Pending => "pending".to_string(),
        rustpress_core::PostStatus::Private => "private".to_string(),
        rustpress_core::PostStatus::Trash => "trash".to_string(),
        rustpress_core::PostStatus::Future => "future".to_string(),
        rustpress_core::PostStatus::Inherit => "inherit".to_string(),
        rustpress_core::PostStatus::Custom(v) => v.clone(),
    }
}

fn post_type_to_db(post_type: &rustpress_core::PostType) -> String {
    match post_type {
        rustpress_core::PostType::Post => "post".to_string(),
        rustpress_core::PostType::Page => "page".to_string(),
        rustpress_core::PostType::Attachment => "attachment".to_string(),
        rustpress_core::PostType::Revision => "revision".to_string(),
        rustpress_core::PostType::NavMenuItem => "nav_menu_item".to_string(),
        rustpress_core::PostType::Custom(v) => v.clone(),
    }
}

async fn save_pg(pool: &PgPool, post: &Post) -> Result<PostId, DbError> {
    let status = post_status_to_db(&post.status);
    let post_type = post_type_to_db(&post.post_type);
    let comment_status = match &post.comment_status {
        rustpress_core::CommentStatus::Open => "open",
        rustpress_core::CommentStatus::Closed => "closed",
        rustpress_core::CommentStatus::Custom(v) => v.as_str(),
    };
    let ping_status = match &post.ping_status {
        rustpress_core::PingStatus::Open => "open",
        rustpress_core::PingStatus::Closed => "closed",
        rustpress_core::PingStatus::Custom(v) => v.as_str(),
    };

    if post.id.get() > 0 {
        sqlx::query(
            r#"
            UPDATE wp_posts
            SET post_author=$2, post_date_gmt=$3, post_modified_gmt=$4, post_title=$5,
                post_content=$6, post_excerpt=$7, post_status=$8, post_type=$9, post_name=$10,
                post_parent=$11, guid=$12, menu_order=$13, comment_status=$14, ping_status=$15, comment_count=$16
            WHERE id=$1
            "#,
        )
        .bind(post.id.get())
        .bind(post.author_id.get())
        .bind(post.created_at_gmt.naive_utc())
        .bind(post.modified_at_gmt.naive_utc())
        .bind(&post.title)
        .bind(&post.content)
        .bind(&post.excerpt)
        .bind(&status)
        .bind(&post_type)
        .bind(&post.slug)
        .bind(post.parent_id.map(|id| id.get()))
        .bind(&post.guid)
        .bind(post.menu_order)
        .bind(comment_status)
        .bind(ping_status)
        .bind(post.comment_count)
        .execute(pool)
        .await?;
        return Ok(post.id);
    }

    let row = sqlx::query(
        r#"
        INSERT INTO wp_posts (post_author, post_date_gmt, post_modified_gmt, post_title, post_content,
            post_excerpt, post_status, post_type, post_name, post_parent, guid, menu_order,
            comment_status, ping_status, comment_count)
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)
        RETURNING id
        "#,
    )
    .bind(post.author_id.get())
    .bind(post.created_at_gmt.naive_utc())
    .bind(post.modified_at_gmt.naive_utc())
    .bind(&post.title)
    .bind(&post.content)
    .bind(&post.excerpt)
    .bind(&status)
    .bind(&post_type)
    .bind(&post.slug)
    .bind(post.parent_id.map(|id| id.get()))
    .bind(&post.guid)
    .bind(post.menu_order)
    .bind(comment_status)
    .bind(ping_status)
    .bind(post.comment_count)
    .fetch_one(pool)
    .await?;
    let id: i64 = row.try_get("id").map_err(|e| DbError::mapping(e.to_string()))?;
    Ok(PostId::new(id))
}

async fn save_mysql(pool: &MySqlPool, post: &Post) -> Result<PostId, DbError> {
    let status = post_status_to_db(&post.status);
    let post_type = post_type_to_db(&post.post_type);
    let comment_status = match &post.comment_status {
        rustpress_core::CommentStatus::Open => "open",
        rustpress_core::CommentStatus::Closed => "closed",
        rustpress_core::CommentStatus::Custom(v) => v.as_str(),
    };
    let ping_status = match &post.ping_status {
        rustpress_core::PingStatus::Open => "open",
        rustpress_core::PingStatus::Closed => "closed",
        rustpress_core::PingStatus::Custom(v) => v.as_str(),
    };

    if post.id.get() > 0 {
        sqlx::query(
            r#"
            UPDATE wp_posts
            SET post_author=?, post_date_gmt=?, post_modified_gmt=?, post_title=?,
                post_content=?, post_excerpt=?, post_status=?, post_type=?, post_name=?,
                post_parent=?, guid=?, menu_order=?, comment_status=?, ping_status=?, comment_count=?
            WHERE id=?
            "#,
        )
        .bind(post.author_id.get())
        .bind(post.created_at_gmt.naive_utc())
        .bind(post.modified_at_gmt.naive_utc())
        .bind(&post.title)
        .bind(&post.content)
        .bind(&post.excerpt)
        .bind(&status)
        .bind(&post_type)
        .bind(&post.slug)
        .bind(post.parent_id.map(|id| id.get()))
        .bind(&post.guid)
        .bind(post.menu_order)
        .bind(comment_status)
        .bind(ping_status)
        .bind(post.comment_count)
        .bind(post.id.get())
        .execute(pool)
        .await?;
        return Ok(post.id);
    }

    let result = sqlx::query(
        r#"
        INSERT INTO wp_posts (post_author, post_date_gmt, post_modified_gmt, post_title, post_content,
            post_excerpt, post_status, post_type, post_name, post_parent, guid, menu_order,
            comment_status, ping_status, comment_count)
        VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)
        "#,
    )
    .bind(post.author_id.get())
    .bind(post.created_at_gmt.naive_utc())
    .bind(post.modified_at_gmt.naive_utc())
    .bind(&post.title)
    .bind(&post.content)
    .bind(&post.excerpt)
    .bind(&status)
    .bind(&post_type)
    .bind(&post.slug)
    .bind(post.parent_id.map(|id| id.get()))
    .bind(&post.guid)
    .bind(post.menu_order)
    .bind(comment_status)
    .bind(ping_status)
    .bind(post.comment_count)
    .execute(pool)
    .await?;

    let id = i64::try_from(result.last_insert_id()).map_err(|e| DbError::mapping(e.to_string()))?;
    Ok(PostId::new(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_aggregated_meta_json() {
        let meta = json!([
            {"meta_id": 1, "post_id": 2, "meta_key": "color", "meta_value": "blue"},
            {"meta_id": 2, "post_id": 2, "meta_key": "views", "meta_value": "10"}
        ]);
        let parsed = parse_meta_json(meta, 2).expect("meta parses");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].key, "color");
        assert_eq!(parsed[1].post_id, PostId::new(2));
    }
}
