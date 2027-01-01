load("@rules_oci//oci:defs.bzl", "oci_image", "oci_load")
load("@rules_rust//rust:defs.bzl", "rust_binary")
load("@tar.bzl", "tar")

rust_binary(
    name = "maguro-server",
    srcs = glob(["src/**/*.rs"]),
    edition = "2024",
    deps = [
        "//develop/dirs",
        "//develop/log",
        "//monoid",
        "@crates//:axum",
        "@crates//:firestore",
        "@crates//:serde",
        "@crates//:serde_json",
        "@crates//:tokio",
        "@crates//:url",
        "@crates//:uuid",
        "@crates//:webauthn-rs",
        "@crates//:webauthn-rs-core",
    ],
)

tar(
    name = "maguro-server_layer",
    srcs = [":maguro-server"],
    compress = "gzip",
)

oci_image(
    name = "maguro-server_image",
    base = "@distroless_cc",
    entrypoint = ["/maguro/server/maguro-server"],
    tars = [":maguro-server_layer"],
)

oci_load(
    name = "maguro-server_load-image",
    image = ":maguro-server_image",
    repo_tags = ["maguro-server:latest"],
)
