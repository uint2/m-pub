use std::ffi::OsStr;

#[cfg(windows)]
const PATH_LIST_SEPARATOR: char = ';';

#[cfg(not(windows))]
const PATH_LIST_SEPARATOR: char = ':';

/// Gets an environment variable with a maximum of 100 retries.
pub fn var(key: &str, max_retries: usize) -> String {
    for _ in 0..max_retries {
        let Ok(value) = std::env::var(key) else { continue };
        if !value.trim_matches(char::from(0)).is_empty() {
            return value;
        }
    }
    panic!("Exceeded max retries while trying to get env: {key}");
}

/// Prepends something to the front of the $PATH environment variable.
pub fn prepend_path<S: AsRef<OsStr>>(value: S) {
    let value = value.as_ref();
    let old_path = var("PATH", 256);
    let new_path = format!("{}{}{}", value.display(), PATH_LIST_SEPARATOR, old_path);
    unsafe { std::env::set_var("PATH", new_path) };
}
