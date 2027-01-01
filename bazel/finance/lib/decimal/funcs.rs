use super::Decimal;

use core::iter::Sum;

#[derive(Debug)]
pub(crate) enum Parity {
    Positive,
    Negative,
    Zero,
}

impl Sum for Decimal {
    fn sum<I: Iterator<Item = Self>>(it: I) -> Self {
        it.fold(Self::zero(), |a, v| a + v)
    }
}

impl<'a> Sum<&'a Self> for Decimal {
    fn sum<I: Iterator<Item = &'a Self>>(it: I) -> Self {
        it.fold(Self::zero(), |a, v| a + *v)
    }
}

/// Const getters.
impl Decimal {
    pub const fn is_positive(self) -> bool {
        self.0.is_positive()
    }

    pub const fn is_negative(self) -> bool {
        self.0.is_negative()
    }

    pub const fn abs(&self) -> Self {
        Self(self.0.abs())
    }

    pub const fn abs_diff(&self, rhs: Self) -> Decimal {
        Self(self.0.abs_diff(rhs.0) as i64)
    }

    /// Convert to a None if `self` is zero.
    pub const fn zero_option(self) -> Option<Self> {
        if self.0 == 0 { None } else { Some(self) }
    }

    pub(crate) const fn parity(&self) -> Parity {
        if self.0 == 0 {
            return Parity::Zero;
        }
        match self.is_negative() {
            true => Parity::Negative,
            false => Parity::Positive,
        }
    }
}

/// Real logic.
impl Decimal {
    /// Go nearer to zero by `value.abs()`.
    pub fn reduce(&mut self, value: Self) {
        assert!(self.abs() >= value.abs(), "Tried to reduce past zero.");
        if self.is_positive() {
            self.0 -= value.0.abs();
        } else {
            self.0 += value.0.abs();
        }
    }
}
