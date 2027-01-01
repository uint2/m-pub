use crate::prelude::*;

impl Z_PRIMARYKEY {
    /// Updates the maximum primary keys in the Z_PRIMARYKEY table.
    pub async fn update_max_primary_keys(pool: &Pool<Sqlite>, verbose: bool) {
        for tbl in Self::all() {
            if let Some(pk) = Self::tbl_to_pk(tbl) {
                if verbose {
                    println!("Updating \x1b[36m{tbl}\x1b[m's maximum primary key...");
                }
                let query = format!("SELECT MAX(Z_PK) FROM {};", tbl);
                let (count,) =
                    sqlx::query_as::<_, (u32,)>(&query).fetch_one(pool).await.unwrap();
                sqlx::query("UPDATE Z_PRIMARYKEY SET Z_MAX=? WHERE Z_ENT=?;")
                    .bind(count)
                    .bind(pk)
                    .execute(pool)
                    .await
                    .unwrap();
            }
        }
    }
}
