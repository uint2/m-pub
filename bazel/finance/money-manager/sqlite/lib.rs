use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Pool, Result, Row, Sqlite};
use std::future::Future;

use mmgr_orm::{Z_PRIMARYKEY, ZINOUTCOME};

pub async fn maintenance(pool: &Pool<Sqlite>) {
    _maintenance(pool, false).await
}

/// Harmless edits for data sanitation.
async fn _maintenance(pool: &Pool<Sqlite>, quick: bool) {
    ZINOUTCOME::nullify_useless_columns(&pool).await;
    ZINOUTCOME::zero_null_zisdel(&pool).await;
    ZINOUTCOME::nullify_zmemo(&pool).await;

    if !quick {
        println!("Refreshing all values...");
        ZINOUTCOME::refresh(pool).await;
        println!("Syncing transfer pairs...");
        ZINOUTCOME::sync_transfer_pairs(&pool).await;
        println!("Removing deleted ZINOUTCOME rows...");
        ZINOUTCOME::remove_deleted(pool).await;
        println!("Renumbering...");
        ZINOUTCOME::renumber(pool).await;
    }

    // Updates the primary keys with the maximums.
    Z_PRIMARYKEY::update_max_primary_keys(&pool, false).await;
}

/// Opens a SQLite file (in write mode). Any changes to this SQLite state will
/// result in a change to the SQLite file.
pub async fn open(path: &str) -> Pool<Sqlite> {
    // Create the pool.
    let opts = SqliteConnectOptions::new().filename(path);
    let pool =
        SqlitePoolOptions::new().max_connections(1).connect_with(opts).await.unwrap();

    ZINOUTCOME::pertube_zdate(&pool).await;

    _maintenance(&pool, true).await;

    pool
}

/// Loads a SQLite file (in read mode).
pub async fn read(path: &str) -> Pool<Sqlite> {
    let opts = SqliteConnectOptions::new().filename(path).read_only(true);
    SqlitePoolOptions::new().max_connections(1).connect_with(opts).await.unwrap()
}

pub trait SimpleSqlOps {
    /// Gets all tables in the Sqlite database, sorted by name.
    fn all_tables(&self) -> impl Future<Output = Result<Vec<String>>>;

    fn fetch_columns(
        &self,
        table_name: &str,
    ) -> impl Future<Output = Result<Vec<String>>>;

    /// Counts the number of rows.
    fn count_rows(&self, table: &str) -> impl Future<Output = Result<u64>>;
}

impl SimpleSqlOps for Pool<Sqlite> {
    async fn all_tables(&self) -> sqlx::Result<Vec<String>> {
        sqlx::query_as::<_, (String,)>(
            "SELECT NAME FROM sqlite_master WHERE TYPE='table' ORDER BY NAME;",
        )
        .fetch_all(self)
        .await
        .map(|v| v.into_iter().map(|v| v.0).collect())
    }

    async fn fetch_columns(&self, table_name: &str) -> sqlx::Result<Vec<String>> {
        let query = format!("PRAGMA table_info({table_name})");
        let result = sqlx::query(&query).fetch_all(self).await?;
        Ok(result.into_iter().map(|v| v.get("name")).collect())
    }

    async fn count_rows(&self, table: &str) -> sqlx::Result<u64> {
        sqlx::query(&format!("SELECT COUNT(1) FROM {table};"))
            .fetch_one(self)
            .await
            .map(|v| v.get(0))
    }
}
