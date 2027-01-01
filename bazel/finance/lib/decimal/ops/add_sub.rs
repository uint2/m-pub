use super::*;

impl Add for Decimal {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

#[test]
fn add() {
    assert_eq!((s!("10.7") + s!("6.3")).to_string(), "17.00");
    assert_eq!((s!("-4.7") + s!("6.3")).to_string(), "1.60");
    assert_eq!((s!("1.2") + s!("-6.3")).to_string(), "-5.10");
}

impl Sub for Decimal {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

#[test]
fn sub() {
    assert_eq!((s!("10.7") - s!("6.3")).to_string(), "4.40");
    assert_eq!((s!("-4.7") - s!("6.3")).to_string(), "-11.00");
    assert_eq!((s!("1.2") - s!("-6.3")).to_string(), "7.50");
}
