load("@rules_rust//rust:defs.bzl", "rust_binary")

rust_binary(
    name = "monorepo-checkhealth",
    srcs = glob(["**/*.rs"]),
    deps = [
        "//develop/dirs",
        "@crates//:ignore",
        "@crates//:lazy_static",
        "@crates//:walkdir",
        "@crates//:yaml-rust2",
    ],
)
