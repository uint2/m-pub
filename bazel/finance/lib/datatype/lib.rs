mod checker;
mod conid;
mod currency_wallet;
mod do_type;
mod printable;
mod symbol;

pub use checker::Checker;
pub use conid::ConId;
pub use currency_wallet::CurrencyWallet;
pub use do_type::{DoType, TransferDirection};
pub use printable::{AssetTotal, SqlIndex, Transaction};
pub use symbol::Symbol;

// TODO: eventually retire this??
pub use {DoType as DT, TransferDirection as TD};

use std::io::Write;

/// Makes a quick little finder over a `Vec<T>`.
pub fn finder<'a, U, T, F: Fn(&'a T, &U) -> bool + 'a>(
    vec: &'a Vec<T>,
    pred: F,
) -> impl Fn(&U) -> &'a T
where
    U: ?Sized,
{
    move |u| vec.iter().find(|&v| pred(v, u)).unwrap()
}

/// Asks the user for confirmation.
pub fn confirm(msg: &str) -> bool {
    print!("{msg} [Y/n] > ");
    std::io::stdout().flush().unwrap();
    let mut response = String::new();
    std::io::stdin().read_line(&mut response).unwrap();
    match response.trim() {
        "Y" | "y" => true,
        _ => false,
    }
}

/// Asks the user for input.
pub fn input(prompt: &str) -> String {
    print!("{prompt} > ");
    std::io::stdout().flush().unwrap();
    let mut response = String::new();
    std::io::stdin().read_line(&mut response).unwrap();
    response.trim_end_matches(|v: char| v.is_whitespace()).to_string()
}

/// Creates a random UUID (v4).
pub fn new_uuid() -> String {
    uuid::Uuid::new_v4().to_string().to_uppercase()
}

/// Usually, transfers really only come in two kinds. We consolidate it here
/// so that we don't have to keep recreating this.
#[derive(Debug, Clone, Copy)]
pub enum TransferKind {
    Deposit,
    Withdrawal,
}

impl TransferKind {
    pub const fn mmgr_memo(&self) -> &str {
        match self {
            Self::Deposit => "[IBKR Deposit]",
            Self::Withdrawal => "[IBKR Withdrawal]",
        }
    }
}

/// The two kinds of [Change in Dividend Accrual].
///
/// Quoted from the IBKR Reporting Guide: "The postings (with code Po) are done
/// for new accrual additions to the account. The reversals (with code Re) are
/// done for the following three reasons: correction in dividend accruals,
/// cancellation in dividend accrual, and reversal due to payout in cash."
#[derive(Debug, Clone, Copy)]
pub enum ChangeInDividendAccrualKind {
    /// New accrual additions to the account.
    Posting,
    /// Either a correction in dividend accruals, cancellation in dividend
    /// accrual, or a reversal due to payout in cash.
    Reversal,
}

#[derive(Debug, Clone, Copy)]
pub enum TradeKind {
    Open,
    Close,
    OpenPartial,
    ClosePartial,
    Uncategorized,
}

#[allow(unused)]
impl TradeKind {
    pub const fn is_open(&self) -> bool {
        match self {
            Self::Open | Self::OpenPartial => true,
            _ => false,
        }
    }

    pub const fn is_close(&self) -> bool {
        match self {
            Self::Close | Self::ClosePartial => true,
            _ => false,
        }
    }
}

mechrows::str_enum!(
    /// Currency. Either SGD or USD for now. We also include "Base" as in the
    /// base currency of the IBKR account.
    Currency;
    (SGD, "SGD"),
    (USD, "USD"),
    (Base, "Base Currency"),
);

impl Default for Currency {
    fn default() -> Self {
        Self::Base
    }
}

mechrows::str_enum!(
    /// The kind of trading instrument. Either "Stocks" or "Forex" for now.
    InstrumentKind;
    (Stocks, "Stocks"),
    (Forex, "Forex"),
);
