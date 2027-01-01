load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "date",
    srcs = glob(["*.rs"]),
    visibility = ["//finance:__subpackages__"],
    deps = [
        "@crates//:chrono",
        "@crates//:chrono-tz",
        "@crates//:serde",
    ],
)
