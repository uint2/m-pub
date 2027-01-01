mod common_step_definitions;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use cucumber::World;

#[derive(Debug)]

pub struct ShellState {
    pub proc: tokio::process::Child,
    pub cwd: PathBuf,
}

#[derive(Debug, Default, World)]
pub struct Test {
    name: String,

    /// Root directory for the test files.
    root_dir: PathBuf,

    /// Whether or not to remove the test directory after we're done.
    cleanup: bool,

    shell_state: Option<ShellState>,
}

impl Test {
    /// Creates an empty directory in which to start a test.
    pub fn new<S: AsRef<str>>(name: S) -> Self {
        let name = name.as_ref();

        static TEST_NAMES: LazyLock<Mutex<HashSet<String>>> =
            LazyLock::new(|| Mutex::new(HashSet::new()));

        let mut lock = Mutex::lock(&TEST_NAMES).unwrap();
        assert!(lock.insert(name.to_string()), "Duplicate test name: {name}");
        drop(lock);

        let temp_dir = PathBuf::from(std::env::var("TEST_TMPDIR").unwrap()).join(name);
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let temp_dir = temp_dir.canonicalize().unwrap();

        Self {
            root_dir: temp_dir,
            cleanup: true,
            name: name.to_string(),
            shell_state: None,
        }
    }

    pub fn set_shell_state(&mut self, proc: tokio::process::Child, cwd: PathBuf) {
        self.shell_state = Some(ShellState { proc, cwd })
    }

    pub fn get_shell_state_mut(&mut self) -> Option<&mut ShellState> {
        self.shell_state.as_mut()
    }

    pub fn get_shell_state(&self) -> Option<&ShellState> {
        self.shell_state.as_ref()
    }

    /// Runs an arbitrary function `f` with the current directory set to a path
    /// (`relpath`) that is relative to the test's root directory.
    ///
    /// Returns the output of the `f` function.
    pub fn sh<T, P: AsRef<Path>, F: FnOnce() -> T>(&self, relpath: P, f: F) -> T {
        static CWD_MUTEX: Mutex<()> = Mutex::new(());
        let _lock = CWD_MUTEX.lock();
        let cwd = self.join(relpath);
        std::env::set_current_dir(&cwd).unwrap();
        let result = f();
        drop(_lock);
        result
    }

    /// Runs `Path::join` on the root directory of the test.
    pub fn join<P: AsRef<Path>>(&self, p: P) -> PathBuf {
        self.root_dir.join(p)
    }

    pub async fn cleanup(&mut self) {
        if self.cleanup {
            tracing::info!("Teardown test: {}", self.name);
            _ = fs::remove_dir_all(&self.root_dir);
        } else {
            tracing::info!("Skip teardown test: {}", self.name);
        }
        if let Some(shell_state) = self.shell_state.as_mut() {
            tokio::select! {
                _ = shell_state.proc.wait() => (),
                _ = tokio::time::sleep(Duration::from_millis(500)) => ()
            };
            tokio::select! {
                _ = shell_state.proc.kill() => (),
                _ = tokio::time::sleep(Duration::from_millis(500)) => ()
            };
        }
    }
}

impl AsRef<Path> for Test {
    fn as_ref(&self) -> &Path {
        self.root_dir.as_path()
    }
}
