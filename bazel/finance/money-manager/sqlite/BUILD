load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "sqlite",
    srcs = ["lib.rs"],
    crate_name = "mmgr_sqlite",
    visibility = ["//finance/money-manager:__subpackages__"],
    deps = [
        "//finance/money-manager/orm",
        "@crates//:sqlx",
    ],
)
