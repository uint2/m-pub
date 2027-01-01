#![allow(non_snake_case)]

mod eq;
mod get_by_uid;
mod prelude;
mod pretty;
mod raw;
mod renumber;
mod z_primarykey;
mod zasset;
mod zinoutcome;

pub use raw::*;

pub use get_by_uid::GetByUid;
pub use renumber::renumber;
pub use zasset::get_asset_totals;
pub use zinoutcome::TransactionBuilder;

/// Method by which to identify an item.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IdMethod {
    /// Use the primary key.
    PK,
    /// Use the ZUID, usually a UUID v4.
    ZUID,
}

impl IdMethod {
    pub fn as_sql(&self) -> &'static str {
        match self {
            Self::PK => "Z_PK",
            Self::ZUID => "ZUID",
        }
    }
}
