use sqlx::{Pool, Result, Sqlite};

pub async fn all_null(pool: &Pool<Sqlite>, table: &str, field: &str) -> Result<bool> {
    let q = format!("SELECT 1 FROM {table} WHERE {field} IS NOT NULL LIMIT 1");
    Ok(sqlx::query(&q).fetch_optional(pool).await?.is_none())
}

pub async fn contains_null(
    pool: &Pool<Sqlite>,
    table: &str,
    field: &str,
) -> Result<bool> {
    let q = format!("SELECT 1 FROM {table} WHERE {field} IS NULL LIMIT 1");
    Ok(sqlx::query(&q).fetch_optional(pool).await?.is_some())
}
