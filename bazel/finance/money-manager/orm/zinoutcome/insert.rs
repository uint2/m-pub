use crate::prelude::*;

impl ZINOUTCOME {
    pub async fn insert(&self, pool: &Pool<Sqlite>) {
        Self::insert_all(&[self], pool).await
    }

    pub async fn insert_all<S: AsRef<Self>>(values: &[S], pool: &Pool<Sqlite>) {
        let base_query =
            format!("INSERT INTO ZINOUTCOME({}) ", ZINOUTCOME::fields_comma_sep());
        // Write in chunks of 64.
        for chunk in values.chunks(64) {
            QueryBuilder::new(&base_query)
                .push_values(chunk, |mut b, t| t.as_ref().bind(&mut b))
                .build()
                .execute(pool)
                .await
                .unwrap();
        }
    }

    /// Commit the changes to the database. Writes all the important values, and
    /// identifies by primary key.
    pub async fn save(&self, pool: &Pool<Sqlite>, id_method: IdMethod) {
        let id_col = id_method.as_sql();
        sqlx::query(&format!(
            r"
UPDATE ZINOUTCOME SET
    ZASSETUID=?,
    ZCATEGORYUID=?,
    ZCONTENT=?,
    ZCURRENCYUID=?,
    ZDATE=?,
    ZDO_TYPE=?,
    ZMEMO=?,
    ZTOASSETUID=?,
    ZTXDATESTR=?,
    ZTXUIDTRANS=?,
    Z_OPT=?,

    ZAMOUNT=?,
    ZAMOUNTACCOUNT=?,
    ZAMOUNTSUB=?
WHERE {id_col}=?;",
        ))
        .bind(self.asset_uid())
        .bind(self.category_uid())
        .bind(self.content())
        .bind(self.currency_uid())
        .bind(self.zdate())
        .bind(self.do_type())
        .bind(self.memo())
        .bind(self.to_asset_uid())
        .bind(self.tx_date_str())
        .bind(self.tx_uid_trans())
        .bind(self.opt())
        // Amounts
        .bind(self.amount().round(2))
        .bind(self.amount_account().round(2))
        .bind(self.amount_sub().round(2))
        .bind(match id_method {
            IdMethod::PK => self.pk().to_string(),
            IdMethod::ZUID => self.uid().to_string(),
        })
        .execute(pool)
        .await
        .unwrap();
    }

    /// Commit the changes to the database. Writes all the important values, and
    /// identifies by primary key.
    pub async fn delete(&self, pool: &Pool<Sqlite>, id_method: IdMethod) {
        let id_col = id_method.as_sql();
        sqlx::query(&format!("DELETE FROM ZINOUTCOME WHERE {id_col}=?;"))
            .bind(match id_method {
                IdMethod::PK => self.pk().to_string(),
                IdMethod::ZUID => self.uid().to_string(),
            })
            .execute(pool)
            .await
            .unwrap();
    }
}
