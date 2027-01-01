use crate::prelude::*;

macro_rules! execute {
    ($pool:expr, $query:expr) => {
        sqlx::query($query).execute($pool).await.unwrap();
    };
}

impl ZINOUTCOME {
    /// Pertube the ZDATE so that sqlx is convinced that it is a SQL REAL, not
    /// an INTEGER.
    pub async fn pertube_zdate(pool: &Pool<Sqlite>) {
        execute!(pool, "UPDATE ZINOUTCOME SET ZDATE = ROUND(ZDATE) + 0.1;");
    }

    /// Update the NULLs in the ZISDEL column to be a 0 outright.
    pub async fn zero_null_zisdel(pool: &Pool<Sqlite>) {
        execute!(pool, "UPDATE ZINOUTCOME SET ZISDEL = 0 WHERE ZISDEL IS NULL;");
    }

    /// Update the empty strings in the ZMEMO column NULLs;
    pub async fn nullify_zmemo(pool: &Pool<Sqlite>) {
        execute!(pool, "UPDATE ZINOUTCOME SET ZMEMO = NULL WHERE ZMEMO = '';");
    }

    /// Remove deleted transactions. Each ZISDEL is one of [0, 1, NULL].
    pub async fn remove_deleted(pool: &Pool<Sqlite>) {
        execute!(pool, "DELETE FROM ZINOUTCOME WHERE ZISDEL IS 1;");
    }

    pub async fn nullify_useless_columns(pool: &Pool<Sqlite>) {
        execute!(
            pool,
            "UPDATE ZINOUTCOME SET
                ZAID=NULL,
                ZASSET_GROUP=NULL,
                ZASSET_ID=NULL,
                ZCARDDIVIDEMONTH='0',
                ZCARDTIMESTAMPSTR=NULL,
                ZCATEGORYID=NULL,
                ZCATEGORY_ID=NULL,
                ZCURRENCYID=NULL,
                ZFEE_ID=NULL,
                ZMARK=NULL,
                ZOPPOSITEAID=NULL,
                ZSYNCCHECK=NULL,
                ZSYNCVERSION=NULL,
                ZTXUIDFEE=NULL,
                ZUTIME=NULL;"
        );
    }

    /// Refresh the values one by one in the ZINOUTCOME table. This includes
    ///   1. Rounding amounts to 2 d.p.
    ///   2. Resetting the Z_OPT value.
    pub async fn refresh(pool: &Pool<Sqlite>) {
        let transactions = ZINOUTCOME::query_all().fetch_all(pool).await.unwrap();
        for t in transactions {
            sqlx_query!(
                "UPDATE ZINOUTCOME SET
                ZAMOUNT=?, ZAMOUNTACCOUNT=?, ZAMOUNTSUB=?, Z_OPT=?
                WHERE ZUID=?;"
            )
            .bind(t.amount().round(2))
            .bind(t.amount_account().round(2))
            .bind(t.amount_sub().round(2))
            .bind(t.opt())
            .bind(t.uid())
            .execute(pool)
            .await
            .unwrap();
        }
    }

    /// Make sure that categories and ZTXUIDTRANS match for transfers. If a
    /// forward transfer has data but a backward transfer doesn't, propagate the
    /// data. Same for the reverse direction.
    pub async fn sync_transfer_pairs(pool: &Pool<Sqlite>) {
        let query = "SELECT * FROM ZINOUTCOME ORDER BY Z_PK;";
        let mut transactions: Vec<ZINOUTCOME> =
            sqlx::query_as(query).fetch_all(pool).await.unwrap();
        let n = transactions.len();

        // Sync the Category UID.
        for t in &transactions {
            let DT::Transfer(_) = t.do_type() else { continue };
            let Some(category_uid) = t.category_uid() else { continue };
            let mut candidates: Vec<_> = transactions
                .iter()
                .filter_map(|s| s.transfer_pair_by_do_type(t))
                .filter(|(a, b)| a.date() == b.date())
                .filter(|(a, b)| a.amount() == b.amount())
                .collect();
            let 1 = candidates.len() else { continue };
            let (a, b) = candidates.pop().unwrap();
            let mut a = a.clone();
            let mut b = b.clone();
            a.set_category_uid(category_uid);
            b.set_category_uid(category_uid);
            future::join(a.save(pool, IdMethod::ZUID), b.save(pool, IdMethod::ZUID))
                .await;
        }

        // Sync the ZTXUIDTRANS.
        for t in &transactions {
            let DT::Transfer(_) = t.do_type() else { continue };
            let Some(tx_uid) = t.tx_uid_trans() else { continue };
            let mut candidates: Vec<_> = transactions
                .iter()
                .filter_map(|s| s.transfer_pair_by_do_type(t))
                .filter(|(a, b)| a.date() == b.date())
                .filter(|(a, b)| a.amount() == b.amount())
                .collect();
            let 1 = candidates.len() else { continue };
            let (a, b) = candidates.pop().unwrap();
            let mut a = a.clone();
            let mut b = b.clone();
            a.set_tx_uid_trans(tx_uid);
            b.set_tx_uid_trans(tx_uid);
            future::join(a.save(pool, IdMethod::ZUID), b.save(pool, IdMethod::ZUID))
                .await;
        }

        let mut i = 0;

        // sqlx::query_as(query).fetch_all(pool).await.unwrap();

        // Set new ZTXUIDTRANS for those that didn't get paired up.
        while i < n {
            let t = &transactions[i];
            match (t.do_type(), t.tx_uid_trans()) {
                (DT::Transfer(_), None) => {}
                _ => {
                    i += 1;
                    continue;
                }
            }
            let candidates: Vec<_> = transactions
                .iter()
                .filter(|t| t.tx_uid_trans().is_none())
                .filter_map(|s| s.transfer_pair_by_do_type(t))
                .filter(|(a, b)| a.date() == b.date())
                .filter(|(a, b)| Some(a.asset_uid()) == b.to_asset_uid())
                .filter(|(a, b)| a.to_asset_uid() == Some(b.asset_uid()))
                .filter(|(a, b)| a.amount() == b.amount())
                .filter(|(a, b)| a.content() == b.content())
                .collect();
            let (a, b) = candidates.get(0).unwrap();
            let mut a = (*a).clone();
            let mut b = (*b).clone();
            let tx_uid = new_uuid();
            a.set_tx_uid_trans(&tx_uid);
            b.set_tx_uid_trans(&tx_uid);
            future::join(a.save(pool, IdMethod::ZUID), b.save(pool, IdMethod::ZUID))
                .await;
            // Reload the transactions.
            transactions = sqlx::query_as(query).fetch_all(pool).await.unwrap();
        }
    }
}
