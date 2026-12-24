MMDR_NODE_DIR ?= ../mmdr-node
PROFILE ?= release

.PHONY: update-mmdr-node

update-mmdr-node:
	MMDR_NODE_DIR="$(MMDR_NODE_DIR)" PROFILE="$(PROFILE)" ./scripts/update-mmdr-node.sh
