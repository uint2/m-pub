load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "datatype",
    srcs = glob(["*.rs"]),
    visibility = ["//visibility:public"],
    deps = [
        "//finance/lib/decimal",
        "//finance/lib/macros",
        "@crates//:serde",
        "@crates//:serde_json",
        "@crates//:sqlx",
        "@crates//:uuid",
    ],
)
