use crate::prelude::*;

/// Async getters.
impl ZINOUTCOME {
    /// Gets the full ZASSET of this ZINOUTCOME.
    pub async fn get_asset(&self, pool: &Pool<Sqlite>) -> ZASSET {
        ZASSET::get_by_uid(pool, self.asset_uid()).await.unwrap()
    }

    /// Gets the full ZTOASSET of this ZINOUTCOME.
    pub async fn get_to_asset(&self, pool: &Pool<Sqlite>) -> Option<ZASSET> {
        let Some(uid) = self.to_asset_uid() else { return None };
        Some(ZASSET::get_by_uid(pool, uid).await.unwrap())
    }

    /// Gets the full ZCURRENCY of this ZINOUTCOME.
    pub async fn get_currency(&self, pool: &Pool<Sqlite>) -> ZCURRENCY {
        ZCURRENCY::get_by_uid(pool, self.currency_uid()).await.unwrap()
    }

    /// Gets the full ZCATEGORY of this ZINOUTCOME.
    pub async fn get_category(&self, pool: &Pool<Sqlite>) -> Option<ZCATEGORY> {
        let Some(uid) = self.category_uid() else { return None };
        Some(ZCATEGORY::get_by_uid(pool, uid).await.unwrap())
    }
}

/// Checkers. "is-*".
impl ZINOUTCOME {
    /// Checks if this transfer has anything to do with the asset of UID `uid`.
    pub fn is_related_to_asset_uid(&self, uid: &str) -> bool {
        if self.asset_uid() == uid {
            return true;
        } else if let Some(toassetuid) = self.to_asset_uid() {
            return toassetuid == uid;
        }
        false
    }

    /// Checks if the entire transfer is contained within a set of asset uids.
    pub fn is_contained_in_asset_uids(&self, uids: &[&str]) -> bool {
        uids.contains(&self.asset_uid())
            && self
                .to_asset_uid()
                .map_or(true, |to_asset_uid| uids.contains(&to_asset_uid))
    }

    /// Checks for match with ZASSETUID.
    pub fn asset_eq(&self, asset: &ZASSET) -> bool {
        self.asset_uid() == asset.uid()
    }

    /// Checks for match with ZTOASSETUID.
    pub fn to_asset_eq(&self, asset: &ZASSET) -> bool {
        self.to_asset_uid() == Some(asset.uid())
    }

    /// Checks for match with ZCURRENCYUID.
    pub fn currency_eq(&self, currency: &ZCURRENCY) -> bool {
        self.currency_uid() == currency.uid()
    }

    /// Returns a transfer pair as `(FORWARD, BACKWARD)`, if it's a transfer
    /// pair by DoType alone.
    pub fn transfer_pair_by_do_type<'a>(
        &'a self,
        rhs: &'a Self,
    ) -> Option<(&'a Self, &'a Self)> {
        use DT::Transfer;
        match (self.do_type(), rhs.do_type()) {
            (Transfer(TD::Forward), Transfer(TD::Backward)) => Some((self, rhs)),
            (Transfer(TD::Backward), Transfer(TD::Forward)) => Some((rhs, self)),
            _ => None,
        }
    }

    /// Checks if two ZINOUTCOMEs are a transfer pair.
    pub fn is_transfer_pair(&self, rhs: &Self) -> bool {
        let Some((f, b)) = self.transfer_pair_by_do_type(rhs) else { return false };
        let f_2asset = f
            .to_asset_uid()
            .expect("Transfer transactions are expected to have a ZTOASSETUID field.");
        let b_2asset = b
            .to_asset_uid()
            .expect("Transfer transactions are expected to have a ZTOASSETUID field.");
        f.date().timestamp() == b.date().timestamp()
            && f.amount_sub() == b.amount_sub()
            && f.amount() == b.amount()
            && f.asset_uid() == b_2asset
            && b.asset_uid() == f_2asset
            && f.category_uid() == b.category_uid()
    }

    /// Checks if two ZINOUTCOMEs are likely to be a transfer pair by checking
    /// their dates (not datetime) and asset pairs.
    pub fn is_likely_transfer_pair(&self, rhs: &Self) -> bool {
        let Some((f, b)) = self.transfer_pair_by_do_type(rhs) else { return false };
        let f_2asset = f
            .to_asset_uid()
            .expect("Transfer transactions are expected to have a ZTOASSETUID field.");
        let b_2asset = b
            .to_asset_uid()
            .expect("Transfer transactions are expected to have a ZTOASSETUID field.");
        f.date() == b.date() && f.asset_uid() == b_2asset && b.asset_uid() == f_2asset
    }

    /// Checks if this transaction is a transfer of funds out of a particular
    /// asset.
    pub fn is_funds_out_of(&self, asset_uid: &str) -> bool {
        let DT::Transfer(TD::Forward) = self.do_type() else { return false };
        self.asset_uid() == asset_uid
    }

    /// Checks if this transaction is a transfer of funds into of a particular
    /// asset.
    pub fn is_funds_into(&self, asset_uid: &str) -> bool {
        let DT::Transfer(TD::Backward) = self.do_type() else { return false };
        self.asset_uid() == asset_uid
    }

    pub fn contrib_to_asset_total(&self) -> Decimal {
        self.amount_account() * self.do_type().sign_i64()
    }
}
