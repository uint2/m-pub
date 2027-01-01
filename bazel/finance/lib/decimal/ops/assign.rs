//! Remaps for *-Assign operations.
//!
//! No raw computations to be done here. This purely calls the other existing
//! implementations of `ops` for `Decimal`.

use super::*;

impl AddAssign for Decimal {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Decimal {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl MulAssign for Decimal {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

/// Decimal *-Assign operations with f64.
mod with_f64 {
    use super::*;

    impl MulAssign<f64> for Decimal {
        fn mul_assign(&mut self, rhs: f64) {
            *self = *self * rhs;
        }
    }

    impl DivAssign<f64> for Decimal {
        fn div_assign(&mut self, rhs: f64) {
            *self = *self / rhs;
        }
    }
}

/// Decimal *-Assign operations with i64.
mod with_i64 {
    use super::*;

    impl MulAssign<i64> for Decimal {
        fn mul_assign(&mut self, rhs: i64) {
            *self = *self * rhs;
        }
    }

    impl DivAssign<i64> for Decimal {
        fn div_assign(&mut self, rhs: i64) {
            *self = *self / rhs;
        }
    }
}
