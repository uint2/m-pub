use super::Decimal;

/// Number of places used for cents in a `Decimal`.
pub(crate) const DP: usize = 8;
pub(crate) const TENS: i64 = 10usize.pow(DP as u32) as i64;
pub(crate) const TENS_F: f64 = 100_000_000.;

#[test]
fn tens_overflow() {
    assert!(10i64.checked_pow(DP as u32).unwrap() < i64::MAX);
}

#[test]
fn tens_f_value() {
    let lhs = 10f64.powi(DP as i32);
    let rhs = TENS_F;
    let diff = (lhs - rhs).abs();
    assert!(diff < 1e-10);
}

impl Decimal {
    pub const fn zero() -> Self {
        Self(0)
    }

    pub const fn one() -> Self {
        Self(TENS)
    }

    pub const fn one_cent() -> Self {
        Self(TENS / 100)
    }
}

#[test]
fn mul_one() {
    let v = s!("1.64");
    assert_eq!(v * Decimal::one(), v);
    assert_eq!(Decimal::one() * v, v);

    let v = s!("-2.99");
    assert_eq!(v * Decimal::one(), v);
    assert_eq!(Decimal::one() * v, v);
}

#[test]
fn accurate_init_for_point_ones() {
    let pt = [
        1.,
        0.1,
        0.01,
        0.001,
        0.0001,
        0.00001,
        0.000001,
        0.0000001,
        0.00000001,
        0.000000001,
        0.0000000001,
    ];
    let mut tens = TENS;
    for i in 0..DP {
        let f = pt[i];
        assert_eq!(Decimal::from_f64(f), Decimal(tens));
        tens /= 10;
    }
}
