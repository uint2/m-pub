use super::{DP, Decimal};

impl Decimal {
    /// Round to nearest cent at `dp`, and round away from zero. So, 0.5 -> 1,
    /// and -0.5 -> -1.
    pub fn round(&self, dp: usize) -> Self {
        let Some(n) = DP.checked_sub(dp) else { return *self };
        let tens = 10i64.pow(n as u32);
        let remainder = self.0 % tens;
        let last_digit = remainder.abs() / (tens / 10);
        let output = self.0 - remainder;
        if last_digit >= 5 {
            // Round away from zero.
            if self.0.is_negative() { Self(output - tens) } else { Self(output + tens) }
        } else {
            // Round to zero.
            Self(output)
        }
    }

    /// Round towards zero on nearest cent at `dp`.
    pub fn round_to_zero(&self, dp: usize) -> Self {
        let Some(n) = DP.checked_sub(dp) else { return *self };
        let tens = 10i64.pow(n as u32);
        Self(self.0 - self.0 % tens)
    }
}

#[test]
fn round_t0() {
    assert_eq!(s!("20.000000019", 2), s!("20"));
}

#[test]
fn round_t1() {
    assert_eq!(s!("20.123", 2), s!("20.12"));
}

#[test]
fn round_t2() {
    assert_eq!(s!("20.127", 2), s!("20.13"));
}

#[test]
fn round_t3() {
    assert_eq!(s!("-20.127", 2), s!("-20.13"));
}

#[test]
fn round_t4() {
    assert_eq!(s!("-1.07", 0), s!("-1"));
}

#[test]
fn round_t5() {
    assert_eq!(s!("-0.00538493", 2), s!("-0.01"));
}

#[test]
fn round_t6() {
    assert_eq!(s!("1.00", 2), s!("1"));
}

#[test]
fn round_zero() {
    assert_eq!(s!("20.000000019", 0), s!("20"));
    assert_eq!(s!("20.123", 0), s!("20"));
    assert_eq!(s!("20.127", 0), s!("20"));
    assert_eq!(s!("-20.527", 0), s!("-21"));
    assert_eq!(s!("-20.5001", 0), s!("-21"));
}

#[test]
fn round_positive() {
    assert_eq!(s!("20.000000019").to_string(), "20.00000002");
    assert_eq!(s!("20.000000015").to_string(), "20.00000002");
    assert_eq!(s!("20.000000014").to_string(), "20.00000001");
    assert_eq!(s!("20.000000010").to_string(), "20.00000001");
}

#[test]
fn round_negative() {
    assert_eq!(s!("-20.000000019").to_string(), "-20.00000002");
    assert_eq!(s!("-20.000000015").to_string(), "-20.00000002");
    assert_eq!(s!("-20.000000014").to_string(), "-20.00000001");
    assert_eq!(s!("-20.000000010").to_string(), "-20.00000001");
}
