load("@rules_rust//rust:defs.bzl", "rust_binary")

rust_binary(
    name = "pass",
    srcs = glob(["*.rs"]),
    deps = [
        "//develop/dirs",
        "//monoid/cli/gpg:gpg-cli",
        "@crates//:aead",
        "@crates//:clap",
        "@crates//:rand",
        "@crates//:rand_core",
        "@crates//:xaes-256-gcm",
    ],
)
