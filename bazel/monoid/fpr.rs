//! Fingerprinting utility. Generate unique values using the `rand` crate.

use rand::Rng;

/// Generates a random hex string of a particular length.
pub fn hex(len: usize) -> String {
    let mut bytes = vec![0; len / 2 + 1];
    rand::rng().fill_bytes(&mut bytes);
    let mut value = hex::encode(bytes);
    value.truncate(len);
    value
}

#[test]
fn fingerprint_odd_len() {
    assert_eq!(hex(15).len(), 15);
}

#[test]
fn fingerprint_even_len() {
    assert_eq!(hex(16).len(), 16);
}
