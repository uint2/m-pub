MAKEFILE_PATH := $(realpath $(lastword $(MAKEFILE_LIST)))
MAKEFILE_DIR  := $(realpath $(dir $(MAKEFILE_PATH)))

# private data dir.
PV := /home/khang/priv

# decrypted secrets dir.
SD := $(MAKEFILE_DIR)/data

lock:
	rm -rf $(SD)

unlock:
	mkdir -p $(SD)
	@pass batch --decrypt \
	$(PV)/financial-data/stable.sqlite    $(SD)/stable.sqlite  \
	$(PV)/financial-data/correct.sqlite   $(SD)/correct.sqlite \
	$(PV)/financial-data/schema.sqlite    $(SD)/schema.sqlite
