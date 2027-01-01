use super::*;

/// Just enough information to make a `ZINOUTCOME`.
#[allow(unused)]
pub struct TransactionBuilder<'a> {
    do_type: DoType,
    /// This amount can be manually edited, even in the iOS app.
    /// There is a default value but it can be overridden by the user.
    /// The currency of this value is always the user's main currency.
    amount: Option<Decimal>,
    /// Use this when calculating the total value of the account.
    /// Currency matches that of the **account**.
    amount_account: Option<Decimal>,
    /// Currency matches that of the **transaction**. May be different
    /// from the currency of the **account**.
    amount_sub: Option<Decimal>,
    currency_uid: Option<&'a str>,
    asset_uid: Option<&'a str>,
    to_asset_uid: Option<&'a str>,
    date: Option<Date>,
    category_uid: Option<&'a str>,
}

#[allow(unused)]
impl<'a> TransactionBuilder<'a> {
    pub fn into_mmgr(self) -> ZINOUTCOME {
        macro_rules! unwrap {
            ($attr:ident) => {
                self.$attr.expect(concat!(
                    "`",
                    stringify!($attr),
                    "` is not set yet. Can't build a ZINOUTCOME."
                ))
            };
        }
        if let DT::Transfer(_) = self.do_type {
            assert!(self.to_asset_uid.is_some(), "Transfers should have an asset pair.")
        }
        ZINOUTCOME::new(
            self.do_type,
            (
                unwrap!(amount),
                unwrap!(amount_account),
                unwrap!(amount_sub),
                unwrap!(currency_uid),
            ),
            unwrap!(asset_uid),
            self.to_asset_uid,
            unwrap!(date),
            self.category_uid,
        )
    }

    pub fn new(do_type: DoType) -> Self {
        Self {
            do_type,
            amount: None,
            amount_account: None,
            amount_sub: None,
            currency_uid: None,
            asset_uid: None,
            to_asset_uid: None,
            date: None,
            category_uid: None,
        }
    }

    /// Sets the date.
    pub fn date(mut self, date: Date) -> Self {
        self.date = Some(date);
        self
    }

    /// Sets the asset.
    pub fn asset(mut self, asset_uid: &'a str) -> Self {
        self.asset_uid = Some(asset_uid);
        self
    }

    /// Sets the category.
    pub fn category(mut self, category_uid: &'a str) -> Self {
        self.category_uid = Some(category_uid);
        self
    }

    /// Sets the currency.
    pub fn currency(mut self, currency_uid: &'a str) -> Self {
        self.currency_uid = Some(currency_uid);
        self
    }

    /// Sets the asset to transfer to.
    pub fn to_asset(mut self, asset_uid: &'a str) -> Self {
        self.to_asset_uid = Some(asset_uid);
        self
    }

    pub fn transfer_to(mut self, asset_uid: &'a str) -> Self {
        self.do_type = DT::Transfer(TD::Forward);
        self.to_asset_uid = Some(asset_uid);
        self
    }

    pub fn amount(mut self, v: Decimal) -> Self {
        self.amount = Some(v);
        self
    }

    pub fn amount_account(mut self, v: Decimal) -> Self {
        self.amount_account = Some(v);
        self
    }

    pub fn amount_sub(mut self, v: Decimal) -> Self {
        self.amount_sub = Some(v);
        self
    }

    pub fn amounts(mut self, v: Decimal) -> Self {
        self.amount = Some(v);
        self.amount_account = Some(v);
        self.amount_sub = Some(v);
        self
    }
}
