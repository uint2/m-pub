load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_library")

rust_binary(
    name = "pass",
    srcs = ["main.rs"],
    visibility = ["//visibility:public"],
    deps = [
        ":pass-lib",
        "//develop/dirs",
        "@crates//:clap",
        "@crates//:ignore",
        "@crates//:xaes-256-gcm",
    ],
)

rust_library(
    name = "pass-lib",
    srcs = ["lib.rs"],
    crate_name = "pass",
    visibility = ["//visibility:public"],
    deps = [
        "//develop/dirs",
        "//monoid/cli/gpg:gpg-cli",
        "@crates//:xaes-256-gcm",
    ],
)
