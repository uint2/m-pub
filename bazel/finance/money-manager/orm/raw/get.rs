use super::*;

macro_rules! get {
    ($(#[$smashed:meta])* $fn:ident, $field:ident -> &str) => {
        $(#[$smashed])*
        pub const fn $fn(&self) -> &str {
            self.$field.as_str()
        }
    };
    ($(#[$smashed:meta])* $fn:ident, $field:ident -> Option<&str>) => {
        $(#[$smashed])*
        pub const fn $fn(&self) -> Option<&str> {
            let Some(ref uid) = self.$field else { return None };
            Some(uid.as_str())
        }
    };
    ($(#[$smashed:meta])* $fn:ident, $field:ident -> $ty:ty) => {
        $(#[$smashed])*
        pub const fn $fn(&self) -> $ty {
            self.$field
        }
    };
}

/// Getters.
impl ZINOUTCOME {
    get!( /// Get ZDO_TYPE.
    do_type, ZDO_TYPE -> DoType);

    get!( /// Get Z_OPT.
    opt, Z_OPT -> u8);

    get!( /// Get ZAMOUNT.
    amount, ZAMOUNT -> Decimal);

    get!( /// Get ZAMOUNTACCOUNT.
    amount_account, ZAMOUNTACCOUNT -> Decimal);

    get!( /// Get ZAMOUNTSUB.
    amount_sub, ZAMOUNTSUB -> Decimal);

    get!( /// Get ZASSETUID.
    asset_uid, ZASSETUID -> &str);

    get!( /// Get ZCURRENCYUID.
    currency_uid, ZCURRENCYUID -> &str);

    get!( /// Gets the summary based on `ZCONTENT`.
    content, ZCONTENT -> &str);

    get!( /// Gets the details based on `ZMEMO`.
    memo, ZMEMO -> Option<&str>);

    get!( /// Get ZTOASSETUID.
    to_asset_uid, ZTOASSETUID -> Option<&str>);

    get!( /// Get ZCATEGORYUID.
    category_uid, ZCATEGORYUID -> Option<&str>);

    get!( /// Get ZTXDATESTR.
    tx_date_str, ZTXDATESTR -> &str);

    get!( /// Get ZTXUIDTRANS.
    tx_uid_trans, ZTXUIDTRANS -> Option<&str>);

    get!( /// Get ZDATE.
    zdate, ZDATE -> f64);

    /// Gets the exact datetime based on `ZDATE`.
    pub fn date(&self) -> Date {
        Date::from_money_manager_zdate(self.ZDATE)
    }
}

impl ZASSETGROUP {
    get!( /// Get ZASSETGROUPNAME.
    name, ZASSETGROUPNAME -> &str);

    get!( /// Get ZORDER.
    order, ZORDER -> u32);
}

impl ZASSET {
    get!( /// Get ZCURRENCYUID.
    currency_uid, ZCURRENCYUID -> &str);

    get!( /// Get ZGROUPUID.
    group_uid, ZGROUPUID -> &str);

    get!( /// Get ZNICNAME.
    name, ZNICNAME -> &str);

    get!( /// Get ZORDER.
    order, ZORDER -> u32);
}

impl ZCURRENCY {
    get!( /// Get ZSYMBOL.
    symbol, ZSYMBOL -> &str);

    get!( /// Get ZISO.
    iso, ZISO -> Option<&str>);

    get!( /// Get ZISO.
    main_iso, ZMAINISO -> &str);
}

impl ZCATEGORY {
    get!( /// Get ZPUID (Parent's UID).
    puid, ZPUID -> Option<&str>);

    get!( /// Get ZNAME.
    name, ZNAME -> &str);
}
