use sqlx::encode::IsNull;
use sqlx::{Database, Decode, Encode, Sqlite};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferDirection {
    /// Forwards. Or in other words, __out__ of the main account.
    Forward,
    /// Backwards. Or in other words, __in__ to the main account.
    Backward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoType {
    Income,
    Expenditure,
    Transfer(TransferDirection),
    ModifiedBalance,
}

use {DoType as DT, TransferDirection as TD};

impl DoType {
    /// The sign by which to apply to the ZAMOUNTACCOUNT to get the net addition
    /// to the current asset's total value.
    pub const fn sign_i64(&self) -> i64 {
        match self {
            DT::Income => 1,
            DT::Expenditure => -1,
            DT::Transfer(TD::Forward) => -1,
            DT::Transfer(TD::Backward) => 1,
            DT::ModifiedBalance => 1,
        }
    }

    /// Convert from the numeric enum in Money Manager's SQL database.
    pub const fn from_sql(value: &str) -> Option<Self> {
        let bytes = value.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        match bytes[0] {
            b'0' => Some(DT::Income),
            b'1' => Some(DT::Expenditure),
            b'3' => Some(DT::Transfer(TD::Forward)),
            b'4' => Some(DT::Transfer(TD::Backward)),
            b'7' => Some(DT::ModifiedBalance),
            _ => None,
        }
    }

    /// Convert to the numeric enum in Money Manager's SQL database.
    pub const fn to_sql(&self) -> i16 {
        match self {
            DT::Income => 0,
            DT::Expenditure => 1,
            DT::Transfer(TD::Forward) => 3,
            DT::Transfer(TD::Backward) => 4,
            DT::ModifiedBalance => 7,
        }
    }

    /// Obtain the corresponding Z_OPT value.
    pub const fn to_zopt(&self) -> u8 {
        match self {
            DT::Income => 3,
            DT::Expenditure => 3,
            DT::Transfer(TD::Forward) => 3,
            DT::Transfer(TD::Backward) => 2,
            DT::ModifiedBalance => 4,
        }
    }

    /// Get a pretty colored 3-char icon to display in CLI interfaces.
    pub const fn colored_icon(&self) -> &'static str {
        macro_rules! icon {
            ($color:expr, $icon:expr) => {
                concat!("\x1b[3", stringify!($color), "m", stringify!($icon), "\x1b[m")
            };
        }
        match self {
            DT::Income => icon!(2, INC),
            DT::Expenditure => icon!(1, EXP),
            DT::Transfer(_) => icon!(7, TRF),
            DT::ModifiedBalance => icon!(5, MOD),
        }
    }
}

impl<'r> Decode<'r, Sqlite> for DoType {
    fn decode(
        value: <Sqlite as Database>::ValueRef<'r>,
    ) -> Result<Self, sqlx::error::BoxDynError> {
        let value = <&str as Decode<Sqlite>>::decode(value)?;
        Ok(Self::from_sql(value).unwrap())
    }
}

impl<'r> Encode<'r, Sqlite> for DoType
where
    i16: sqlx::Encode<'r, Sqlite>,
{
    fn encode(
        self,
        buf: &mut <Sqlite as Database>::ArgumentBuffer<'r>,
    ) -> Result<IsNull, sqlx::error::BoxDynError>
    where
        Self: Sized,
    {
        let _ = self.to_sql().encode_by_ref(buf)?;
        Ok(IsNull::No)
    }

    fn encode_by_ref(
        &self,
        buf: &mut <Sqlite as Database>::ArgumentBuffer<'r>,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
        let _ = self.to_sql().encode_by_ref(buf)?;
        Ok(IsNull::No)
    }
}

impl sqlx::Type<Sqlite> for DoType {
    fn type_info() -> <Sqlite as Database>::TypeInfo {
        <&str as sqlx::Type<Sqlite>>::type_info()
    }
}
