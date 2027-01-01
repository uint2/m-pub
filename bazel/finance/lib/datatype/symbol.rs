use core::{array, fmt};

/// Max length of stock ticker symbols.
const S: usize = 8;

/// Represents a stock ticker symbol, or just any string that is short.
/// Stores it left-aligned.
/// So "GOOGL" is stored as `['G', 'O', 'O', 'G', 'L', '0', '0', '0']`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Symbol([u8; S]);

impl PartialEq<&str> for Symbol {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

/// Some tickers got renamed over the years. Return the latest name.
fn symbol_aliases(value: &str) -> Option<&str> {
    match value {
        "FB" => Some("META"),
        _ => None,
    }
}

impl Symbol {
    pub fn new(value: &str) -> Self {
        if let Some(value) = symbol_aliases(value) {
            return Self::new(value);
        }
        let b = value.as_bytes();
        assert!(b.len() <= S);
        Self(array::from_fn(|i| *b.get(i).unwrap_or(&0)))
    }

    pub fn as_str(&self) -> &str {
        let mut value = self.0.as_slice();
        while let Some(0) = value.last() {
            value = &value[..value.len() - 1];
        }
        core::str::from_utf8(value).unwrap()
    }
}

impl Into<Symbol> for &str {
    fn into(self) -> Symbol {
        Symbol::new(self)
    }
}

impl Default for Symbol {
    fn default() -> Self {
        Self::new("")
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}
impl fmt::Debug for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

#[test]
fn convert() {
    assert_eq!(Symbol::new("GOOGL").as_str(), "GOOGL");
    assert_eq!(Symbol::new("NFLX").as_str(), "NFLX");
    assert_eq!(Symbol::new("D05.SI").as_str(), "D05.SI");
}
