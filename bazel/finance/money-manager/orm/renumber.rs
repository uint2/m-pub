use crate::prelude::*;

pub async fn renumber<T, F: Fn(&T) -> u32, G: Fn(&T) -> &str>(
    pool: &Pool<Sqlite>,
    tbl: &'static str,
    z_ent: u8,
    values: &[T],
    pk: F,
    uid: G,
) {
    if values.is_empty() {
        return;
    }

    // Everything is in order already.
    if values.iter().enumerate().all(|(i, t)| pk(t) == i as u32 + 1) {
        return println!("\x1b[32mAlready numbered correctly!...\x1b[m");
    }

    let n = values.len() as u32;

    let query = format!("UPDATE {} SET Z_PK=? WHERE ZUID=?;", tbl);

    println!("\x1b[35mShifting to a safe range...\x1b[m");
    let max_pk = values.iter().map(pk).max().unwrap_or(0);
    for (pk_int, t) in values.iter().enumerate() {
        let pk_int = pk_int as u32 + max_pk + 1;

        // This should not fail because we're moving everything to primary keys
        // that have never been used.
        sqlx::query(&query).bind(pk_int).bind(uid(t)).execute(pool).await.unwrap();
    }

    println!("\x1b[35mRenumbering...\x1b[m");
    for (pk_int, t) in values.iter().enumerate() {
        let pk_int = pk_int as u32 + 1;

        sqlx::query(&query).bind(pk_int).bind(uid(t)).execute(pool).await.unwrap();
    }

    // Update the primary key table.
    sqlx::query("UPDATE Z_PRIMARYKEY SET Z_MAX=? WHERE Z_ENT=?;")
        .bind(n)
        .bind(z_ent)
        .execute(pool)
        .await
        .unwrap();
}

impl ZINOUTCOME {
    /// Renumber the transactions to use consecutive numbers. Useful after
    /// deleting unused transactions.
    pub async fn renumber(pool: &Pool<Sqlite>) {
        let values: Vec<_> = sqlx::query_as("SELECT * FROM ZINOUTCOME ORDER BY ZDATE;")
            .fetch_all(pool)
            .await
            .unwrap();

        renumber::renumber(
            pool,
            ZINOUTCOME::tbl(),
            ZINOUTCOME::entity_number(),
            &values,
            ZINOUTCOME::pk,
            ZINOUTCOME::uid,
        )
        .await;
    }
}

impl ZASSET {
    pub async fn renumber(pool: &Pool<Sqlite>) {
        let values: Vec<_> = sqlx::query_as("SELECT * FROM ZASSET ORDER BY Z_PK;")
            .fetch_all(pool)
            .await
            .unwrap();

        renumber::renumber(
            pool,
            ZASSET::tbl(),
            ZASSET::entity_number(),
            &values,
            ZASSET::pk,
            ZASSET::uid,
        )
        .await;
    }
}
