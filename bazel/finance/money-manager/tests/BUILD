load("@rules_rust//rust:defs.bzl", "rust_test_suite")

rust_test_suite(
    name = "integrated_tests_suite",
    size = "small",
    srcs = glob(["*.rs"]),
    data = ["//secrets:money-manager-sqlite"],
    env = {"SQLITE_FILES": "$(rootpaths //secrets:money-manager-sqlite)"},
    deps = [
        "//finance/lib/datatype",
        "//finance/lib/date",
        "//finance/lib/macros",
        "//finance/money-manager/orm",
        "//finance/money-manager/sqlite",
        "@crates//:chrono",
        "@crates//:sqlx",
        "@crates//:tokio",
    ],
)
