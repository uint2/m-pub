load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "decimal",
    srcs = glob([
        "*.rs",
        "ops/*.rs",
    ]),
    visibility = ["//visibility:public"],
    deps = [
        "@crates//:serde",
        "@crates//:sqlx",
        "@crates//:thiserror",
    ],
)
