load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_library", "rust_test")

rust_library(
    name = "git-checkout4-lib",
    srcs = glob([
        "src/data/*.rs",
        "src/*.rs",
    ]),
    crate_name = "git_checkout4",
    deps = [
        "//develop/log",
        "//monoid",
        "@crates//:normpath",
        "@crates//:rayon",
    ],
)

rust_binary(
    name = "git-checkout4",
    srcs = ["main.rs"],
    deps = [":git-checkout4-lib"],
)

rust_test(
    name = "git-checkout4-test",
    size = "small",
    srcs = ["tests/step_definitions.rs"],
    crate_root = "tests/step_definitions.rs",
    data = glob(["tests/features/**/*.feature"]) + [":git-checkout4"],
    use_libtest_harness = False,
    deps = [
        ":git-checkout4-lib",
        "//develop/dirs",
        "//develop/log",
        "//monoid",
        "@crates//:cucumber",
        "@crates//:regex",
        "@crates//:runfiles",
        "@crates//:strip-ansi-escapes",
        "@crates//:tokio",
        "@crates//:tracing",
        "@crates//:tracing-subscriber",
    ],
)
