load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "sqlite-codegen",
    srcs = glob(["*.rs"]),
    visibility = ["//finance/money-manager/orm:__pkg__"],
    deps = [
        "@crates//:sqlx",
    ],
)
