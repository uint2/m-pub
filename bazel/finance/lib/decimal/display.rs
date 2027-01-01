use super::*;

use core::fmt;

impl Decimal {
    /// Obtain the dollars, the cents, and the number of decimal places to print.
    fn display_values(&self) -> (i64, i64, usize) {
        let value = self.0.abs();
        let dollars = value / TENS;
        let mut cents = value % TENS;
        if cents == 0 {
            return (dollars, 0, 0);
        }
        let mut width = DP;
        while cents % 10 == 0 {
            cents /= 10;
            width -= 1;
        }
        (dollars, cents, width)
    }

    /// Pretty-print the money value. Always prints at least 2 decimal places.
    pub fn pretty(&self) -> String {
        let (dollars, cents, width) = self.display_values();
        if cents == 0 {
            return match self.parity() {
                Parity::Zero => "0.00".to_string(),
                Parity::Positive => format!("{dollars}.00"),
                Parity::Negative => format!("-{dollars}.00"),
            };
        }
        let (cents, width) = match width {
            1 => (cents * 10, 2), // Special treatment for dollars.
            _ => (cents, width),
        };
        match self.parity() {
            Parity::Zero => panic!("Impossible"),
            Parity::Positive => format!("{dollars}.{cents:0>width$}"),
            Parity::Negative => format!("-{dollars}.{cents:0>width$}"),
        }
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.pretty())
    }
}

impl fmt::Debug for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.pretty())
    }
}
