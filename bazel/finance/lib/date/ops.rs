use super::Date;

use chrono::{Days, Months, TimeDelta};

use core::ops;

// Days

impl ops::Add<Days> for Date {
    type Output = Self;
    fn add(self, rhs: Days) -> Self::Output {
        Self(self.0 + rhs)
    }
}

impl ops::Sub<Days> for Date {
    type Output = Self;
    fn sub(self, rhs: Days) -> Self::Output {
        Self(self.0 - rhs)
    }
}

impl ops::AddAssign<Days> for Date {
    fn add_assign(&mut self, rhs: Days) {
        self.0 = self.0 + rhs;
    }
}

impl ops::SubAssign<Days> for Date {
    fn sub_assign(&mut self, rhs: Days) {
        self.0 = self.0 - rhs;
    }
}

// Months

impl ops::Add<Months> for Date {
    type Output = Self;
    fn add(self, rhs: Months) -> Self::Output {
        Self(self.0 + rhs)
    }
}

impl ops::Sub<Months> for Date {
    type Output = Self;
    fn sub(self, rhs: Months) -> Self::Output {
        Self(self.0 - rhs)
    }
}

impl ops::AddAssign<Months> for Date {
    fn add_assign(&mut self, rhs: Months) {
        self.0 = self.0 + rhs;
    }
}

impl ops::SubAssign<Months> for Date {
    fn sub_assign(&mut self, rhs: Months) {
        self.0 = self.0 - rhs;
    }
}

// Sub self for TimeDelta.

impl ops::Sub for Date {
    type Output = TimeDelta;
    fn sub(self, rhs: Self) -> Self::Output {
        self.0 - rhs.0
    }
}
