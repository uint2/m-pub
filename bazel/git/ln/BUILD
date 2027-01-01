load("@rules_rust//rust:defs.bzl", "rust_binary")

config_setting(
    name = "opt_mode",
    values = {"compilation_mode": "opt"},
)

rust_binary(
    name = "git-ln",
    srcs = [
        "cmd.rs",
        "main.rs",
    ],
    crate_features = [
        # enable the "less_cmd" flag this if the "--cmd" flag is available in
        # the installed version of less.
        "less_cmd",
    ],
    rustc_flags = select({
        ":opt_mode": [
            "-Copt-level=z",
            "-Cstrip=symbols",
            "-Ccodegen-units=1",
        ],
        "//conditions:default": [],
    }),
    visibility = ["//visibility:public"],
    deps = [
        "@crates//:crossterm",
        "@crates//:signal-hook",
    ],
)
