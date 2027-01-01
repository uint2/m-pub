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

macro_rules! env {
    ([$var:expr], $($msg:expr),* $(,)?) => {
        std::env::var($var).expect(concat!(
                $($msg),*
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

/// Personal workspace setup.
pub mod nvk {
    use super::*;

    /// The path to the private monorepo directory.
    pub fn private_monorepo() -> &'static Path {
        static CACHE: OnceLock<String> = OnceLock::new();
        let path = CACHE
            .get_or_init(|| {
                env!(
                    ["KHANG_PRIV"],
                    "The $KHANG_PRIV environment variable ",
                    "should point to where the private monorepo is cloned."
                )
            })
            .as_str();
        Path::new(path)
    }

    /// The path to the public monorepo directory.
    pub fn public_monorepo() -> &'static Path {
        static CACHE: OnceLock<String> = OnceLock::new();
        let path = CACHE
            .get_or_init(|| {
                env!(
                    ["KHANG_MONO"],
                    "The $KHANG_MONO environment variable ",
                    "should point to where the public monorepo is cloned."
                )
            })
            .as_str();
        Path::new(path)
    }
}

/// Root of the monorepo project. Uses Bazel's BUILD_WORKSPACE_DIRECTORY as an
/// anchor.
pub fn monorepo_root() -> &'static Path {
    bzl::build_workspace_dir()
        .parent()
        .expect("The bazel's build workspace dir should not be root")
}
