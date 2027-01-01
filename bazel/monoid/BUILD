load("@rules_rust//rust:defs.bzl", "rust_library", "rust_test")

rust_library(
    name = "monoid",
    srcs = glob(["**/*.rs"]),
    visibility = ["//visibility:public"],
    deps = [
        "//develop/dirs",
        "@crates//:cucumber",
        "@crates//:hex",
        "@crates//:rand",
        "@crates//:regex",
        "@crates//:strip-ansi-escapes",
        "@crates//:tokio",
        "@crates//:tracing",
    ],
)

rust_test(
    name = "monoid-test",
    size = "small",
    crate = ":monoid",
)
