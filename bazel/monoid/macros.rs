/// Creates a `std::process::Command` instance with arguments.
#[macro_export]
macro_rules! sh {
    ($bin:expr) => {
        std::process::Command::new($bin)
    };
    ($bin:expr, $($arg:expr),* $(,)?) => {{
        let mut cmd = std::process::Command::new($bin);
        cmd$(.arg($arg))*;
        cmd
    }};
}

/// Creates a `std::process::Command` instance with "git" as the binary.
#[macro_export]
macro_rules! git {
    ($($arg:expr),* $(,)?) => {{
        let mut cmd = std::process::Command::new("git");
        cmd$(.arg($arg))*;
        cmd
    }};
}

// Gets an environment variable with maximum retries.
// #[macro_export]
// macro_rules! get_env {
//     ($key:expr, $max_retries:expr) => {{
//         // const MAX_RETRIES: u8 = 100;
//         let mut j = $max_retries;
//         const MSG: &str = concat!(
//             "Exceeded ",
//             stringify!($max_retries),
//             " retries while trying to get env var: ",
//             $key
//         );
//         '__get_env_loop__: loop {
//             if j == 0 { panic!("{MSG}") }
//             j -= 1;
//             let Ok(value) = std::env::var($key) else { continue };
//             if !value.trim_matches(char::from(0)).is_empty() {
//                 break '__get_env_loop__ value;
//             }
//         }
//     }};
// }

/// Requires the `regex` crate.
#[macro_export]
macro_rules! assert_regex {
    ($text:expr, $regex:expr $(,)?) => {{
        let text: &str = &$text;
        let r = regex::Regex::new($regex).unwrap();
        match r.find(text) {
            Some(m) if m.len() == ($text).len() => {}
            _ => panic!(
                "Regex mismatch:\nregex: \x1b[36m[\x1b[m{}\x1b[36m]\x1b[m\ntext:  \x1b[36m[\x1b[m{}\x1b[36m]\x1b[m",
                $regex, $text
            ),
        }
    }};
}
