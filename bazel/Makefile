current: woff2

build: # (active building)
	bazel run //maguro/server:maguro-server_load-image
	docker run -p 3000:3000 --rm maguro-server:latest

checkhealth:
	bazel run //checkhealth:monorepo-checkhealth

lsp:
	bazel run @rules_rust//tools/rust_analyzer:setup -- neovim

install:
	python3 scripts/install.py

test: # (active testing)
	bazel run //git/nu:git-nu-test

build-all:
	bazel build //...

test-all:
	bazel test //...

woff2:
	bazel build @woff2//:woff2_compress

.PHONY: checkhealth

