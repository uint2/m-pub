MAKEFILE_PATH := $(realpath $(lastword $(MAKEFILE_LIST)))
MAKEFILE_DIR  := $(realpath $(dir $(MAKEFILE_PATH)))

SECRETS_ENCRYPTED := $(MAKEFILE_DIR)/secret.gpg
SECRETS_DECRYPTED := $(MAKEFILE_DIR)/google-cloud-secrets.json

current: dev

docker-build:
	docker build -t maguro .

docker-run:
	docker run -d -p 3000:3000 -p 2999:2999 maguro

install:
	cargo install --locked --force --path .

encrypt:
	gpg --output $(SECRETS_ENCRYPTED) --armor --encrypt --recipient brew4k@gmail.com $(SECRETS_DECRYPTED)

decrypt:
	gpg --yes --output $(SECRETS_DECRYPTED) --decrypt $(SECRETS_ENCRYPTED)

$(SECRETS_DECRYPTED): decrypt

dev: $(SECRETS_DECRYPTED)
	bazel run //maguro/server:maguro-server_load-image
	docker run \
		-p 3000:3000 \
		-v '$(SECRETS_DECRYPTED):/google-cloud-secrets.json:ro' \
		--rm maguro-server:latest
