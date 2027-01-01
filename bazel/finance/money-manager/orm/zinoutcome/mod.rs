mod builder;
mod create;
mod get;
mod insert;
mod maintenance;

use crate::prelude::*;

pub use builder::TransactionBuilder;

impl AsRef<ZINOUTCOME> for ZINOUTCOME {
    fn as_ref(&self) -> &ZINOUTCOME {
        self
    }
}

impl ZINOUTCOME {
    /// Convert a full-blown ZINOUTCOME to a pretty-print-enabled struct.
    pub async fn pretty(&self, pool: &Pool<Sqlite>) -> datatype::Transaction {
        let (asset, to_asset, category, currency) = future::join4(
            self.get_asset(pool),
            self.get_to_asset(pool),
            self.get_category(pool),
            self.get_currency(pool),
        )
        .await;
        let (pcategory, category) = match category {
            Some(category) => {
                if let Some(parent_uid) = category.puid() {
                    let parent = ZCATEGORY::get_by_uid(pool, parent_uid).await.unwrap();
                    (parent.name().ascii_only(), category.name().ascii_only())
                } else {
                    (String::new(), category.name().ascii_only())
                }
            }
            None => (String::new(), String::new()),
        };
        datatype::Transaction {
            pk: self.pk(),
            uid: self.uid().to_string(),
            date: self.tx_date_str().to_string(),
            do_type: self.do_type(),
            amount: self.amount(),
            amount_account: self.amount_account(),
            amount_sub: self.amount_sub(),
            asset: asset.name().to_string(),
            to_asset: to_asset.map(|v| v.name().to_string()).unwrap_or_default(),
            currency: currency.symbol().to_string(),
            pcategory,
            category,
            summary: self.content().to_string(),
            details: self.memo().map(|v| v.to_string()).unwrap_or_default(),
        }
    }
}
