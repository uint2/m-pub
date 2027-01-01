load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_test")

rust_binary(
    name = "git-nu",
    srcs = glob(["src/*.rs"]),
    deps = [
        "//develop/log",
        "@crates//:tracing",
    ],
)

rust_test(
    name = "git-nu-test",
    size = "small",
    srcs = ["tests/step_definitions.rs"],
    crate_root = "tests/step_definitions.rs",
    data = glob(["tests/features/**/*.feature"]) + [":git-nu"],
    use_libtest_harness = False,
    deps = [
        ":git-nu",
        "//develop/dirs",
        "//develop/log",
        "//monoid",
        "@crates//:cucumber",
        "@crates//:futures",
        "@crates//:regex",
        "@crates//:runfiles",
        "@crates//:strip-ansi-escapes",
        "@crates//:tokio",
        "@crates//:tracing",
        "@crates//:tracing-subscriber",
        "@crates//:walkdir",
    ],
)
