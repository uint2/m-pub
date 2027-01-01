#[macro_use]
mod macros;

mod consts;
mod convert;
mod display;
mod funcs;
mod ops;
mod round;
mod serialize;

pub(crate) use consts::*;
pub(crate) use funcs::Parity;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Decimal(i64);

#[derive(thiserror::Error, Debug)]
pub enum DecimalParseError {
    #[error("Invalid chars found in Decimal string: {0}")]
    InvalidChars(String),
    #[error("Overflow detected")]
    Overflow,
}

pub type Result<T, E = DecimalParseError> = core::result::Result<T, E>;

#[macro_export]
macro_rules! assert_eq_decimal {
    ($a:expr, $b:expr, $tol:expr) => {{
        let diff = Decimal::from($a).abs_diff(Decimal::from($b));
        if diff > Decimal::from($tol) {
            panic!("  left: {}\n right: {}\n  diff: {}\n   tol: {}", $a, $b, diff, $tol);
        }
    }};
    ($a:expr, $b:expr, $tol:expr, $($arg:tt)*) => {{
        let diff = Decimal::from($a).abs_diff(Decimal::from($b));
        if diff > Decimal::from($tol) {
            let message = format!($($arg)*);
            panic!("{message}\n  left: {}\n right: {}\n  diff: {}\n   tol: {}", $a, $b, diff, $tol);
        }
    }};
}

#[macro_export]
macro_rules! assert_ne_decimal {
    ($a:expr, $b:expr, $tol:expr) => {{
        let diff = Decimal::from($a).abs_diff(Decimal::from($b));
        if diff <= Decimal::from($tol) {
            panic!("  left: {}\n right: {}\n  diff: {}\n   tol: {}", $a, $b, diff, $tol);
        }
    }};
    ($a:expr, $b:expr, $tol:expr, $($arg:tt)*) => {{
        let diff = Decimal::from($a).abs_diff(Decimal::from($b));
        if diff <= Decimal::from($tol) {
            let message = format!($($arg)*);
            panic!("{message}\n  left: {}\n right: {}\n  diff: {}\n   tol: {}", $a, $b, diff, $tol);
        }
    }};
}
