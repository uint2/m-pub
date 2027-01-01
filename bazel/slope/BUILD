load("@rules_rust//rust:defs.bzl", "rust_binary")

rust_binary(
    name = "slope",
    srcs = glob(["*.rs"]),
    visibility = ["//visibility:public"],
    deps = [
        "@crates//:argh",
        "@crates//:thiserror",
        "@crates//:walkdir",
    ],
)
