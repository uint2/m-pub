use crate::prelude::*;
use datatype::AssetTotal;

use sqlx::{Pool, Sqlite};

/// One of the coolest SQL query of this entire project.
pub async fn get_asset_totals(pool: &Pool<Sqlite>) -> Vec<AssetTotal> {
    const QUERY: &str = "WITH CALC_VALUE AS (
                SELECT
                    CASE 
                        WHEN ZDO_TYPE IN (0, 4, 7) THEN 1
                        WHEN ZDO_TYPE IN (1, 3) THEN -1
                        ELSE 0
                    END AS SIGN,
                    T.ZAMOUNTACCOUNT AS AMOUNT,
                    COALESCE(T.ZASSETUID, A.ZUID) AS asset_uid,
                    A.ZNICNAME AS asset_name,
                    C.ZSYMBOL AS currency_symbol,
                    A.ZGROUPUID as asset_group_uid
                FROM ZINOUTCOME AS T
                FULL OUTER JOIN ZASSET AS A ON T.ZASSETUID = A.ZUID
                JOIN ZCURRENCY AS C ON C.ZUID = COALESCE(A.ZCURRENCYUID, T.ZCURRENCYUID)
                WHERE T.ZISDEL IS NOT 1
            )
            SELECT SIGN * AMOUNT as amount, asset_uid, asset_name, currency_symbol, asset_group_uid
            FROM CALC_VALUE;";

    let rows = sqlx::query_as::<_, AssetTotal>(QUERY).fetch_all(pool).await.unwrap();
    AssetTotal::combine(rows)
}

impl ZASSET {
    /// Get asset totals.
    pub async fn get_totals(pool: &Pool<Sqlite>) -> Vec<AssetTotal> {
        let totals = sqlx::query_as::<_, AssetTotal>(
            "SELECT
                A.ZNICNAME AS asset_name,
                A.ZUID as asset_uid,
                C.ZSYMBOL as currency_symbol,
                A.ZGROUPUID as asset_group_uid,
                0.0 as amount
            FROM ZASSET AS A
            LEFT JOIN ZCURRENCY AS C ON C.ZUID = A.ZCURRENCYUID;",
        )
        .fetch_all(pool)
        .await
        .unwrap();

        let amounts = totals.iter().map(|a| Self::get_total(pool, &a.asset_uid));
        let amounts = future::join_all(amounts).await;

        totals
            .into_iter()
            .zip(amounts)
            .map(|(mut total, amount)| {
                total.amount = amount;
                total
            })
            .collect()
    }

    async fn get_total(pool: &Pool<Sqlite>, asset_uid: &str) -> Decimal {
        let amounts = sqlx::query_as::<_, (Decimal,)>(
            "SELECT CASE 
                WHEN ZDO_TYPE IN (0, 4, 7) THEN 1 
                WHEN ZDO_TYPE IN (1, 3) THEN -1 
                ELSE 0 
            END * ZAMOUNTACCOUNT 
            FROM ZINOUTCOME
            WHERE 
                ZASSETUID=? AND ZISDEL IS NOT 1;",
        )
        .bind(asset_uid)
        .fetch_all(pool)
        .await
        .unwrap();
        amounts.into_iter().map(|(v,)| v.round(2)).sum()
    }

    /// Get an ordering, based on the view order in the app. Key is ZUID, and
    /// the value is used for ordering.
    pub async fn get_view_order(pool: &Pool<Sqlite>) -> HashMap<String, usize> {
        let uids = sqlx::query_as(
            "SELECT
                A.ZUID
            FROM ZASSET AS A
            LEFT JOIN ZASSETGROUP AS G ON G.ZUID = A.ZGROUPUID
            ORDER BY
                G.ZORDER ASC,
                A.ZORDER ASC;",
        )
        .fetch_all(pool)
        .await
        .unwrap();
        uids.into_iter().enumerate().map(|(i, (uid,))| (uid, i)).collect()
    }

    /// Gets the asset group.
    pub async fn group(&self, pool: &Pool<Sqlite>) -> ZASSETGROUP {
        sqlx::query_as("SELECT * FROM ZASSETGROUP WHERE ZUID = ?;")
            .bind(self.group_uid())
            .fetch_one(pool)
            .await
            .unwrap()
    }
}
