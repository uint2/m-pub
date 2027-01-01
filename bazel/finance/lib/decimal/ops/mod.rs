mod add_sub;
mod assign;
mod primitive;

use super::*;

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

impl Neg for Decimal {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self(-self.0)
    }
}

// The most big brain operation among all these.
impl Mul for Decimal {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        let a1 = self.0 / TENS;
        let a2 = self.0 % TENS;
        let b1 = rhs.0 / TENS;
        let b2 = rhs.0 % TENS;
        Self(a1 * b1 * TENS + a1 * b2 + a2 * b1 + (a2 * b2) / TENS)
    }
}

#[test]
fn mul() {
    assert_eq!((s!("10.7") * s!("6.3")).to_string(), "67.41");
    assert_eq!((s!("-4.7") * s!("6.3")).to_string(), "-29.61");
    assert_eq!((s!("1.2") * s!("-6.3")).to_string(), "-7.56");
}

#[test]
fn mul_i64() {
    assert_eq!((s!("10.7") * 2).to_string(), "21.40");
    assert_eq!((2 * s!("10.7")).to_string(), "21.40");

    assert_eq!((s!("-3.5") * -2).to_string(), "7.00");
    assert_eq!((-2 * s!("-3.5")).to_string(), "7.00");
}

#[test]
fn mul_f64() {
    assert_eq!((s!("10.7") * 3.2).to_string(), "34.24");
    assert_eq!((s!("4.9") * -0.33).to_string(), "-1.617");
}

#[test]
fn div_f64() {
    assert_eq!((s!("10.7") / 3.2).to_string(), "3.34375");
    assert_eq!((s!("4.9") / -0.33).to_string(), "-14.84848484"); // rounded towards zero
}
