load("@bazel_skylib//rules:run_binary.bzl", "run_binary")
load("@rules_rust//cargo:defs.bzl", "cargo_build_script")
load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_library")

rust_library(
    name = "orm",
    srcs = glob(
        include = ["**/*.rs"],
        exclude = ["build.rs"],
    ),
    compile_data = [":codegen"],
    crate_name = "mmgr_orm",
    rustc_env = {"GENERATED_FILE": "$(execpath :codegen)"},
    visibility = ["//finance/money-manager:__subpackages__"],
    deps = [
        "//finance/lib/datatype",
        "//finance/lib/date",
        "//finance/lib/decimal",
        "//finance/lib/macros",
        "@crates//:chrono",
        "@crates//:futures",
        "@crates//:sqlx",
        "@crates//:tokio",
        "@crates//:uuid",
    ],
)

rust_binary(
    name = "builder",
    srcs = ["build.rs"],
    deps = [
        "//develop/dirs",
        "//finance/lib/sqlite-codegen",
        "@crates//:runfiles",
        "@crates//:tokio",
        "@crates//:walkdir",
    ],
)

run_binary(
    name = "codegen",
    srcs = ["//secrets:money-manager-sqlite"],
    outs = ["generated.rs"],
    args = ["$(execpath :generated.rs)"],
    env = {"SQLITE_FILES": "$(execpaths //secrets:money-manager-sqlite)"},
    tool = ":builder",
)
