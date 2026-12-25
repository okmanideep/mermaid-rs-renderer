PROFILE ?= release
DARWIN_TARGETS ?= x86_64-apple-darwin aarch64-apple-darwin

.PHONY: build-darwin

build-darwin:
	PROFILE="$(PROFILE)" ./scripts/build-darwin.sh $(DARWIN_TARGETS)
