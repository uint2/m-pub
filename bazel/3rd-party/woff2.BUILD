load("@rules_cc//cc:defs.bzl", "cc_binary", "cc_library")

cc_library(
    name = "woff2common",
    srcs = [
        "src/table_tags.cc",
        "src/variable_length.cc",
        "src/woff2_common.cc",
    ],
    hdrs = [
        "src/buffer.h",
        "src/port.h",
        "src/table_tags.h",
        "src/variable_length.h",
        "src/woff2_common.h",
    ],
)

cc_library(
    name = "woff2dec",
    srcs = [
        "src/woff2_dec.cc",
        "src/woff2_out.cc",
    ],
    hdrs = [
        "include/woff2/decode.h",
        "include/woff2/output.h",
        "src/port.h",
        "src/round.h",
        "src/store_bytes.h",
        "src/woff2_common.h",
    ],
    includes = ["include"],
    deps = [
        ":woff2common",
        "@brotli//:brotlidec",
    ],
)

cc_library(
    name = "woff2enc",
    srcs = [
        "src/font.cc",
        "src/glyph.cc",
        "src/normalize.cc",
        "src/transform.cc",
        "src/woff2_enc.cc",
    ],
    hdrs = [
        "include/woff2/encode.h",
        "src/font.h",
        "src/glyph.h",
        "src/normalize.h",
        "src/port.h",
        "src/round.h",
        "src/store_bytes.h",
        "src/transform.h",
        "src/woff2_common.h",
    ],
    includes = ["include"],
    deps = [
        ":woff2common",
        "@brotli//:brotlienc",
    ],
)

cc_binary(
    name = "woff2_compress",
    srcs = [
        "src/file.h",
        "src/woff2_compress.cc",
    ],
    visibility = ["//visibility:public"],
    deps = [
        ":woff2enc",
    ],
)
