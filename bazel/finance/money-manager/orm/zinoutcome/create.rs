use crate::prelude::*;

impl ZINOUTCOME {
    /// Obtain the backward half of a transfer.
    pub fn backward(&self, amount_account: Option<Decimal>) -> Self {
        assert_eq!(self.do_type(), DT::Transfer(TD::Forward));
        let mut t = self.clone_with_new_uuid();
        t.set_do_type(DT::Transfer(TD::Backward));
        t.swap_assets();
        if let Some(value) = amount_account {
            t.set_amount_account(value);
        }
        t
    }

    /// Obtain the forward half of a transfer.
    pub fn forward(&self, amount_account: Option<Decimal>) -> Self {
        assert_eq!(self.do_type(), DT::Transfer(TD::Backward));
        let mut t = self.clone_with_new_uuid();
        t.set_do_type(DT::Transfer(TD::Forward));
        t.swap_assets();
        if let Some(value) = amount_account {
            t.set_amount_account(value);
        }
        t
    }
}
