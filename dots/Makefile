MAKEFILE_PATH := $(realpath $(lastword $(MAKEFILE_LIST)))
MAKEFILE_DIR  := $(realpath $(dir $(MAKEFILE_PATH)))

WALLPAPER_URL := https://raw.githubusercontent.com/uint2/photos/9ea5fdbd460b3b77cd50bc432169446ce5d58a31/b78e47dd63166dd1ec381951defb3a633521457e.jpg

all: install-symlinks download-wallpaper

download-wallpaper:
	curl -fsSL -o $(HOME)/.local/share/wall.jpg $(WALLPAPER_URL)

install-symlinks:
	python3 $(MAKEFILE_DIR)/attach.py
