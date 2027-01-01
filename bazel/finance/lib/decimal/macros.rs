#[cfg(test)]
macro_rules! s {
    ($v:expr) => {
        Decimal::from_str_checked($v).unwrap()
    };
    ($v:expr, $round:expr) => {
        Decimal::from_str_checked($v).unwrap().round($round)
    };
}

#[cfg(test)]
macro_rules! f {
    ($v:expr) => {
        Decimal::from_f64($v)
    };
    ($v:expr, $round:expr) => {
        Decimal::from_f64($v).round($round)
    };
}
