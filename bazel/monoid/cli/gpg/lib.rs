use std::io::{Read, Write};
use std::process::Stdio;

use monoid::sh;

const NO_SPAWN: &str = "Failed to spawn gpg. Is gpg installed?";

/// Use the `gpg` binary to encrypt plaintext to bytes.
pub fn encrypt_bytes(plaintext: &[u8], recipients: &[&str]) -> Vec<u8> {
    let mut gpg = sh!("gpg", "--encrypt");
    for recipient in recipients {
        gpg.args(["--recipient", recipient]);
    }
    let mut proc =
        gpg.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect(NO_SPAWN);
    proc.stdin.take().unwrap().write(plaintext).unwrap();
    let mut stdout = proc.stdout.take().unwrap();
    _ = proc.wait().unwrap();
    let mut buffer = Vec::with_capacity(0x1000);
    stdout.read_to_end(&mut buffer).unwrap();
    buffer
}

/// Use the `gpg` binary to encrypt plaintext to ascii armor.
pub fn encrypt_ascii_armor(plaintext: &[u8], recipients: &[&str]) -> String {
    let mut gpg = sh!("gpg", "--encrypt", "--armor");
    for recipient in recipients {
        gpg.args(["--recipient", recipient]);
    }
    let mut proc =
        gpg.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect(NO_SPAWN);
    proc.stdin.take().unwrap().write(plaintext).unwrap();
    let mut stdout = proc.stdout.take().unwrap();
    _ = proc.wait().unwrap();
    let mut buffer = String::with_capacity(0x1000);
    stdout.read_to_string(&mut buffer).unwrap();
    buffer
}

/// Use the `gpg` binary to decrypt some bytes.
pub fn decrypt_bytes(data: &[u8]) -> Vec<u8> {
    let mut proc = sh!("gpg", "--decrypt")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect(NO_SPAWN);
    proc.stdin.take().unwrap().write(data).unwrap();
    let mut stdout = proc.stdout.take().unwrap();
    _ = proc.wait().unwrap();
    let mut buffer = Vec::with_capacity(0x1000);
    stdout.read_to_end(&mut buffer).unwrap();
    buffer
}

/// Use the `gpg` binary to decrypt an ascii armor message.
pub fn decrypt_ascii_armor(data: &str) -> Vec<u8> {
    decrypt_bytes(data.as_bytes())
}
