use super::*;

impl ZINOUTCOME {
    /// Here, amount is (ZAMOUNT, ZAMOUNTACCOUNT, ZAMOUNTSUB, ZCURRENCYUID).
    /// Note that if `do_type` is `ModifiedBalance`, then the `category_uid`
    /// will be ignored (and set to "-4").
    pub fn new(
        do_type: DoType,
        amount: (Decimal, Decimal, Decimal, &str),
        asset_uid: &str,
        to_asset_uid: Option<&str>,
        date: Date,
        category_uid: Option<&str>,
    ) -> Self {
        let (ZAMOUNT, ZAMOUNTACCOUNT, ZAMOUNTSUB, ZCURRENCYUID) = amount;
        Self {
            // Fixed information.
            Z_ENT: Self::entity_number(),
            ZISDEL: Some(0),
            ZISSYNCED: 1,

            // Optional information.
            ZCONTENT: String::new(),
            ZMEMO: Some("AUTO_GENERATED".to_string()),

            // Important information.
            Z_PK: None,
            ZUID: new_uuid(),
            ZAMOUNT,
            ZAMOUNTACCOUNT,
            ZAMOUNTSUB,

            // Do Type.
            Z_OPT: do_type.to_zopt(),
            ZDO_TYPE: do_type,

            // Related Assets.
            ZASSETUID: asset_uid.to_string(),
            ZTOASSETUID: to_asset_uid.map(String::from),

            // Date.
            ZDATE: date.to_money_manager_zdate(),
            ZTXDATESTR: date.to_yyyy_mm_dd(),

            // Others.
            ZCATEGORYUID: match do_type {
                DT::ModifiedBalance => Some("-4".to_string()),
                _ => category_uid.map(String::from),
            },
            ZCURRENCYUID: ZCURRENCYUID.to_string(),
            ZTXUIDTRANS: match do_type {
                DT::Transfer(_) => Some(new_uuid()),
                _ => None,
            },
        }
    }

    pub fn clone_with_new_uuid(&self) -> Self {
        let mut t = self.clone();
        t.ZUID = new_uuid();
        t
    }
}

impl ZCATEGORY {
    /// The modified balance category, with an UID of "-4". Note that this
    /// doesn't exist as a row in the ZCATEGORY table. This struct only serves
    /// to be returned on Read operations in-code.
    pub fn modified_balance() -> Self {
        Self {
            Z_PK: None,
            Z_ENT: ZCATEGORY::entity_number(),
            Z_OPT: 0,
            ZORDER: 0,
            ZSTATUS: 0,
            ZAID: 0,
            ZDOTYPE: 0,
            ZISDEL: Some(0),
            ZISSYNCED: 1,
            ZSYNCCHECK: 0,
            ZSYNCVERSION: 0,
            ZUTIME: 0,
            ZNAME: "Modified Balance".to_string(),
            ZPUID: None,
            ZUID: String::new(),
        }
    }
}
