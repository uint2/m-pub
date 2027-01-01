use std::process::{Command, ExitCode, ExitStatus, Output, Stdio};

/// A quick way to import only the traits, with no impact to namespacing.
pub mod traits {
    pub use super::CommandExt as _;
    pub use super::OutputExt as _;
}

#[derive(Debug)]
pub struct Output2 {
    pub stdout: String,
    pub stderr: String,
    pub status: ExitStatus,
}

pub trait CommandExt {
    fn run(&mut self) -> Output;
    fn get_stdout(&mut self) -> String;
    fn get(&mut self) -> Output2;
    /// Spawn and wait.
    fn snw(&mut self);
}

impl CommandExt for Command {
    fn run(&mut self) -> Output {
        self.output().unwrap()
    }

    fn snw(&mut self) {
        let output = self.get();
        if !output.stderr.trim().is_empty() {
            tracing::info!("[stderr]\n{}", output.stderr.trim());
        }
        if !output.stdout.trim().is_empty() {
            tracing::info!("[stdout]\n{}", output.stdout.trim());
        }
    }

    fn get_stdout(&mut self) -> String {
        let output = self.stdout(Stdio::piped()).output().unwrap();
        let stdout = core::str::from_utf8(&output.stdout).unwrap();
        stdout.trim().to_string()
    }

    fn get(&mut self) -> Output2 {
        let output = self.stdout(Stdio::piped()).stderr(Stdio::piped()).output().unwrap();
        let stdout = core::str::from_utf8(&output.stdout).unwrap();
        let stderr = core::str::from_utf8(&output.stderr).unwrap();
        Output2 {
            stdout: stdout.trim().to_string(),
            stderr: stderr.trim().to_string(),
            status: output.status,
        }
    }
}

pub trait OutputExt {
    fn stdout(&self) -> &str;
    fn stderr(&self) -> &str;
}

impl OutputExt for Output {
    fn stdout(&self) -> &str {
        core::str::from_utf8(&self.stdout).unwrap()
    }

    fn stderr(&self) -> &str {
        core::str::from_utf8(&self.stderr).unwrap()
    }
}

#[cfg(not(unix))]
fn run_exec_fallback(mut cmd: Command) -> Option<ExitCode> {
    let status = cmd.spawn().unwrap().wait().ok()?;
    status.code().map(|code| ExitCode::from(code as u8))
}

/// Runs a command with `exec` to the best of the system's ability. Falls back
/// on the subprocess' spawn capability.
pub fn run_exec(mut cmd: Command) -> ExitCode {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let err = cmd.exec();
        eprintln!("Failed execvp call: {err}");
        ExitCode::FAILURE
    }
    #[cfg(not(unix))]
    {
        run_exec_fallback(cmd).unwrap_or(ExitCode::FAILURE)
    }
}
