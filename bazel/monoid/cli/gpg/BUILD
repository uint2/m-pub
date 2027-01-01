load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "gpg-cli",
    srcs = glob(["*.rs"]),
    visibility = ["//visibility:public"],
    deps = [
        "//develop/log",
        "//monoid",
        "@crates//:normpath",
        "@crates//:rayon",
    ],
)
