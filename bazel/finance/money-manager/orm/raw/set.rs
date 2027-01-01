use super::*;

impl ZINOUTCOME {
    /// Updates the date of the transaction (both ZTXDATESTR and ZDATE).
    pub fn set_date(&mut self, date: Date) {
        self.ZTXDATESTR = date.to_yyyy_mm_dd();
        self.ZDATE = date.to_money_manager_zdate();
    }

    pub fn set_do_type(&mut self, do_type: DoType) {
        self.ZDO_TYPE = do_type;
        self.Z_OPT = do_type.to_zopt();
    }

    pub fn set_amount(&mut self, ZAMOUNT: Decimal) {
        self.ZAMOUNT = ZAMOUNT;
    }

    pub fn set_amount_account(&mut self, ZAMOUNTACCOUNT: Decimal) {
        self.ZAMOUNTACCOUNT = ZAMOUNTACCOUNT;
    }

    pub fn set_amount_sub(&mut self, ZAMOUNTSUB: Decimal) {
        self.ZAMOUNTSUB = ZAMOUNTSUB;
    }

    /// Updates ZCONTENT.
    pub fn set_content(&mut self, content: &str) {
        self.ZCONTENT = content.trim().to_string()
    }

    /// Updates ZMEMO.
    pub fn set_memo(&mut self, memo: &str) {
        self.ZMEMO = Some(memo.trim().to_string())
    }

    /// Updates ZCATEGORYUID.
    pub fn set_category_uid(&mut self, category_uid: &str) {
        self.ZCATEGORYUID = Some(category_uid.to_string())
    }

    /// Updates ZASSETUID.
    pub fn set_asset_uid(&mut self, asset_uid: &str) {
        self.ZASSETUID = asset_uid.to_string()
    }

    /// Updates ZTOASSETUID.
    pub fn set_to_asset_uid(&mut self, to_asset_uid: &str) {
        self.ZTOASSETUID = Some(to_asset_uid.to_string())
    }

    /// Updates ZTXUIDTRANS.
    pub fn set_tx_uid_trans(&mut self, tx_uid: &str) {
        self.ZTXUIDTRANS = Some(tx_uid.to_string())
    }

    /// Swaps ZASSETUID with ZTOASSETUID.
    pub fn swap_assets(&mut self) {
        let to_asset_uid = self
            .ZTOASSETUID
            .as_mut()
            .expect("Tried to swap assset UIDs on a transaction without a ZTOASSETUID.");
        core::mem::swap(to_asset_uid, &mut self.ZASSETUID);
    }
}
