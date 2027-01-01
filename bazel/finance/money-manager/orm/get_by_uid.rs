use crate::prelude::*;

pub trait GetByUid {
    fn get_by_uid(
        pool: &Pool<Sqlite>,
        uid: &str,
    ) -> impl std::future::Future<Output = sqlx::Result<Self>>
    where
        Self: Sized;
}

macro_rules! uid_getter {
    ($type:ident) => {
        impl GetByUid for $type {
            async fn get_by_uid(pool: &Pool<Sqlite>, uid: &str) -> sqlx::Result<$type> {
                sqlx::query_as(concat!(
                    "SELECT * FROM ",
                    stringify!($type),
                    " WHERE ZUID=? LIMIT 1;"
                ))
                .bind(uid)
                .fetch_one(pool)
                .await
            }
        }
    };
}

uid_getter!(ZASSET);
uid_getter!(ZASSETGROUP);
uid_getter!(ZCURRENCY);
uid_getter!(ZINOUTCOME);

impl GetByUid for ZCATEGORY {
    async fn get_by_uid(pool: &Pool<Sqlite>, uid: &str) -> sqlx::Result<ZCATEGORY> {
        if uid == "-4" {
            return Ok(ZCATEGORY::modified_balance());
        }
        sqlx::query_as("SELECT * FROM ZCATEGORY WHERE ZUID=? LIMIT 1;")
            .bind(uid)
            .fetch_one(pool)
            .await
    }
}
