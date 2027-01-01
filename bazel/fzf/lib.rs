use core::fmt::{Display, Formatter, Result};
use std::io::Write;
use std::process::{Child, Stdio};

use monoid::sh;

fn spawn_fzf() -> Child {
    sh!("fzf", "--delimiter=:", "--accept-nth={1}", "--with-nth={2..}")
        .stdout(Stdio::piped())
        .stdin(Stdio::piped())
        .spawn()
        .expect("Unable to spawn fzf. Is fzf installed?")
}

fn parse_index(proc: Child) -> Option<usize> {
    let output = proc.wait_with_output().unwrap();
    let stdout = core::str::from_utf8(&output.stdout).unwrap();
    let stdout = stdout.trim();
    if stdout.is_empty() {
        return None;
    }
    stdout.parse::<usize>().ok()
}

/// Launches the locally installed `fzf`, displaying `choices` using their
/// `Display` trait. It is up to the user to make sure that the `Display`
/// function is injective.
pub fn fzf<T: Display>(choices: &[T]) -> Option<&T> {
    let mut proc = spawn_fzf();
    {
        let mut stdin = proc.stdin.take().unwrap();
        for (i, choice) in choices.iter().enumerate() {
            writeln!(stdin, "{i}:{choice}").unwrap();
        }
    }
    parse_index(proc).and_then(|index| choices.get(index))
}

struct Wrapper<'a, T, F: Fn(&T, &mut Formatter) -> Result>(&'a T, &'a F);

impl<T, F: Fn(&T, &mut Formatter) -> Result> Display for Wrapper<'_, T, F> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let Wrapper(value, formatter) = self;
        formatter(value, f)
    }
}

/// Launches the locally installed `fzf`, displaying `choices` using the
/// `formatter` input function. It is up to the user to make sure that the
/// `formatter` function is injective.
pub fn fzf2<T, F>(choices: &[T], formatter: F) -> Option<&T>
where
    F: Fn(&T, &mut Formatter) -> Result,
{
    let mut proc = spawn_fzf();
    {
        let mut stdin = proc.stdin.take().unwrap();
        for (i, choice) in choices.iter().enumerate() {
            writeln!(stdin, "{i}:{}", Wrapper(choice, &formatter)).unwrap();
        }
    }
    parse_index(proc).and_then(|index| choices.get(index))
}
