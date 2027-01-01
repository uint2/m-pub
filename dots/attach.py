from os import path
from urllib.request import urlretrieve

CWD = path.dirname(__file__)


def run_and_display(*args: str):
    from subprocess import run

    print(" ".join(args))
    run(args)


def main():
    with open("map.conf", "r") as f:
        text = f.read()
    for line in text.splitlines():
        c = line.split("->", maxsplit=1)
        if len(c) != 2:
            continue
        target, source = map(str.strip, c)
        target = path.normpath(path.expanduser(target))
        source = path.normpath(path.join(CWD, source))
        assert path.isdir(source) or path.isfile(
            source
        ), "Symlink should be a file or a directory."
        run_and_display("rm", "-f", target)
        run_and_display("ln", "-sf", source, target)


if __name__ == "__main__":
    main()
