use std::path::{Path, PathBuf};
use std::sync::OnceLock;

macro_rules! bazel_env {
    ($var:expr) => {
        std::env::var($var).expect(concat!(
            "Bazel should set the environment variable \"",
            $var,
            "\" at runtime"
        ))
    };
}

pub mod bzl {
    use super::*;

    /// The path to the directory that contains the "MODULE.bazel" file.
    /// Uses the `BUILD_WORKSPACE_DIRECTORY` environment variable. Should be set
    /// at runtime for `bazel run`.
    pub fn build_workspace_dir() -> &'static Path {
        static CACHE: OnceLock<String> = OnceLock::new();
        Path::new(CACHE.get_or_init(|| bazel_env!("BUILD_WORKSPACE_DIRECTORY")))
    }

    /// The path to the `bazel-out` (symlinked) directory.
    pub fn out_dir() -> &'static Path {
        static CACHE: OnceLock<PathBuf> = OnceLock::new();
        CACHE.get_or_init(|| build_workspace_dir().join("bazel-out"))
    }

    /// The path to the `bazel-out/_tmp` directory.
    pub fn tmp_dir() -> &'static Path {
        static CACHE: OnceLock<PathBuf> = OnceLock::new();
        CACHE.get_or_init(|| build_workspace_dir().join("bazel-out/tmp"))
    }
}

/// Root of the monorepo project. Uses Bazel's BUILD_WORKSPACE_DIRECTORY as an
/// anchor.
pub fn monorepo_root() -> &'static Path {
    bzl::build_workspace_dir()
        .parent()
        .expect("The bazel's build workspace dir should not be root")
}
