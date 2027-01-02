use std::process::{Command, Stdio};

macro_rules! spacer {
    () => {
        "\u{2}"
    };
}

/// Git log PRETTY FORMATS options.
/// %h  : abbreviated commit hash
/// %ar : author date, relative
/// %s  : subject
/// %D  : ref names without the " (", ")" wrapping.
const GIT_LOG_ARGS: [&str; 6] = [
    "-c",
    "color.diff.commit=241", // Colors the parentheses around the refs.
    "log",
    "--graph",
    "--color=always",
    concat!(
        "--format=",
        "%C(yellow)%h",                                        // commit SHA
        "%C(auto)",                                            // ref colors
        "%(decorate:prefix= {,suffix=},pointer= \x1b[33m-> )", // refs
        " %s ",                                                // commit subject (message)
        "%C(240)(%C(246)",
        spacer!(),
        "%G?",
        "%ar", // relative author time
    ),
];

pub fn parse_log_line<'a>(text: &'a str) -> Option<LogLine<'a>> {
    let Some((text, sig_and_timestamp)) = text.rsplit_once(spacer!()) else {
        return None;
    };
    let (signature, timestamp) = sig_and_timestamp.split_at(1);
    Some(LogLine { text, signature, timestamp })
}

pub struct LogLine<'a> {
    pub text: &'a str,
    /// show "G" for a good (valid) signature, "B" for a bad signature, "U" for
    /// a good signature with unknown validity, "X" for a good signature that
    /// has expired, "Y" for a good signature made by an expired key, "R" for a
    /// good signature made by a revoked key, "E" if the signature cannot be
    /// checked (e.g. missing key) and "N" for no signature
    pub signature: &'a str,
    pub timestamp: &'a str,
}

/// Gets the base `git log` command.
pub fn git_log() -> Command {
    let mut git = Command::new("git");
    git.args(GIT_LOG_ARGS);
    git
}

/// Gets the `less` command. The `-R` flag to support color in the
/// output it scrolls. The `-F` flag tells `less` to quit if the
/// content is less than that of one screen.
pub fn less() -> Command {
    let mut less = Command::new("less");
    less.arg("-RF");
    #[cfg(feature = "less_cmd")]
    less.arg("--cmd=/smash\nkkkkkkkkkk");
    less.stdin(Stdio::piped());
    less
}
