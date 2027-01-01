use super::*;

impl Parity {
    /// Parses a &str value into its parity, returning the parity and its
    /// absolute value.
    pub fn parse(value: &str) -> (Self, &str) {
        match value.strip_prefix('-') {
            Some(value) => (Self::Negative, value),
            None => (Self::Positive, value),
        }
    }
}

/// Obtain the dollars and cents part of a string value, but in &str form first.
fn to_dollars_and_cents_str(value: &str) -> Result<(Parity, &str, &str)> {
    if let Some((dollars, cents)) = value.split_once('.') {
        let dollars = dollars.trim();
        let cents = cents.trim();
        let dollars = if dollars.is_empty() { "0" } else { dollars };
        let (parity, dollars) = Parity::parse(dollars);
        return Ok((parity, dollars, cents));
    }
    let (parity, dollars) = Parity::parse(value.trim());
    // Assume it's dollars by default.
    Ok((parity, dollars, "0"))
}

impl Decimal {
    pub fn from_str_checked(value: &str) -> Result<Self, DecimalParseError> {
        if value.contains(',') {
            let value = value.replace(',', "");
            return Self::from_str_checked(&value);
        }
        use DecimalParseError as E;
        let (parity, dollars, cents) = to_dollars_and_cents_str(value)?;
        let dollars =
            dollars.parse::<i64>().map_err(|_| E::InvalidChars(value.to_string()))?;
        if !cents.is_ascii() {
            return Err(E::InvalidChars(value.to_string()));
        }

        let cents: i64 = {
            // We round the cents using truncation.
            let n = DP.min(cents.len());
            let r = cents.as_bytes().get(n);
            let cents = &cents[..n];
            let mut cents =
                cents.parse::<i64>().map_err(|_| E::InvalidChars(value.to_string()))?;
            assert!(cents >= 0);
            if let Some(b'5'..=b'9') = r {
                cents += 1;
            }
            if let Some(d) = DP.checked_sub(n) {
                cents *= 10i64.checked_pow(d as u32).unwrap();
            }
            cents
        };

        let value = dollars.checked_mul(TENS).ok_or(E::Overflow)? + cents;
        match parity {
            Parity::Zero => Ok(Self::zero()),
            Parity::Positive => Ok(Self(value)),
            Parity::Negative => Ok(Self(-value)),
        }
    }

    /// Parses a string.
    pub fn from_str(value: &str) -> Self {
        Self::from_str_checked(value).unwrap()
    }

    pub fn from_f64(value: f64) -> Self {
        let value = value * TENS_F;
        Self(value as i64)
    }

    pub fn as_f64(&self) -> f64 {
        self.to_string().parse().unwrap()
    }
}

impl From<f64> for Decimal {
    fn from(value: f64) -> Self {
        Self::from_f64(value)
    }
}

impl From<i64> for Decimal {
    fn from(value: i64) -> Self {
        Self::from_f64(value as f64)
    }
}

impl From<&str> for Decimal {
    fn from(value: &str) -> Self {
        Self::from_str(value)
    }
}

impl Default for Decimal {
    fn default() -> Self {
        Self::zero()
    }
}

#[test]
fn basic() {
    assert_eq!(s!("10.6").to_string(), "10.60");
    assert_eq!(s!("-10.6").to_string(), "-10.60");
    assert_eq!(s!("-10.6780").to_string(), "-10.678");

    assert_eq!(s!("92.10").to_string(), "92.10");
}

#[test]
fn negative_fraction() {
    assert_eq!(s!("-0.12").to_string(), "-0.12");
}

#[test]
fn from_f64() {
    assert_eq!(s!("20.000000019"), f!(20.00000002));
    assert_eq!(s!("20.000000015"), f!(20.00000002));
    assert_eq!(s!("20.000000014"), f!(20.00000001));
    assert_eq!(s!("20.000000010"), f!(20.00000001));
}
