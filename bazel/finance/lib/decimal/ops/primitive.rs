use super::*;

/// Decimal operations with i64.
mod with_i64 {
    use super::*;

    impl Mul<i64> for Decimal {
        type Output = Self;
        fn mul(self, rhs: i64) -> Self::Output {
            Self(self.0 * rhs)
        }
    }

    impl Mul<Decimal> for i64 {
        type Output = Decimal;
        fn mul(self, rhs: Decimal) -> Self::Output {
            Decimal(self * rhs.0)
        }
    }

    impl Div<i64> for Decimal {
        type Output = Self;
        fn div(self, rhs: i64) -> Self::Output {
            Self(self.0 / rhs)
        }
    }
}

/// Decimal operations with f64.
mod with_f64 {
    use super::*;

    impl Mul<f64> for Decimal {
        type Output = Self;
        fn mul(self, rhs: f64) -> Self::Output {
            Self((self.0 as f64 * rhs) as i64)
        }
    }

    impl Mul<Decimal> for f64 {
        type Output = Decimal;
        fn mul(self, rhs: Decimal) -> Self::Output {
            Decimal((self * rhs.0 as f64) as i64)
        }
    }

    impl Div<f64> for Decimal {
        type Output = Self;
        fn div(self, rhs: f64) -> Self::Output {
            Self((self.0 as f64 / rhs) as i64)
        }
    }
}
