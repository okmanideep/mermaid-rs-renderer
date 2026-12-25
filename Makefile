MMDR_NODE_DIR ?= ../mmdr-node
PROFILE ?= release
DARWIN_TARGETS ?= x86_64-apple-darwin aarch64-apple-darwin

.PHONY: update-mmdr-node build-darwin

update-mmdr-node:
	MMDR_NODE_DIR="$(MMDR_NODE_DIR)" PROFILE="$(PROFILE)" ./scripts/update-mmdr-node.sh

build-darwin:
	PROFILE="$(PROFILE)" ./scripts/build-darwin.sh $(DARWIN_TARGETS)
