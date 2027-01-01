from subprocess import run
from os import path, sep, makedirs

INSTALL_LIST = [
    ("//git/checkout4:git-checkout4", "git-checkout4"),
    ("//git/ln:git-ln", "git-ln"),
    ("//git/nu:git-nu", "git-nu"),
    ("//slope", "slope"),
    ("//pass", "pass"),
]
INSTALL_DIRS = ["/home/khang/.local/bin", "/Users/nvkhang/.local/bin"]
INSTALL_DIR = list(filter(path.isdir, INSTALL_DIRS))[0]
makedirs(INSTALL_DIR, exist_ok=True)

run(["bazel", "build", "-c", "opt"] + [t for t, _ in INSTALL_LIST])


def bazel_target_to_path(bazel_target: str):
    assert bazel_target.startswith("//"), (
        "Bazel targets should start with '//'\n" + bazel_target
    )
    bazel_target = bazel_target.removeprefix("//")
    if ":" in bazel_target:
        return bazel_target.replace(":", sep)
    else:
        return path.join(bazel_target, path.basename(bazel_target))


for bazel_target, binary_name in INSTALL_LIST:
    assert bazel_target.startswith("//"), (
        "Bazel targets should start with '//'\n" + bazel_target
    )
    output_bin = path.join("bazel-bin", bazel_target_to_path(bazel_target))
    run(("install", "-m", "0755", output_bin, path.join(INSTALL_DIR, binary_name)))
