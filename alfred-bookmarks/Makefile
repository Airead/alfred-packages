.PHONY: build release test clean package

BINARY_NAME = alfred-bookmarks
WORKFLOW_DIR = workflow
BUILD_DIR = build

build:
	cargo build

release:
	cargo build --release

test:
	cargo test

clean:
	cargo clean
	rm -rf $(BUILD_DIR)
	rm -f *.alfredworkflow

package: release
	mkdir -p $(BUILD_DIR)
	cp target/release/$(BINARY_NAME) $(BUILD_DIR)/
	cp $(WORKFLOW_DIR)/info.plist $(BUILD_DIR)/
	@for icon in $(WORKFLOW_DIR)/*.png; do \
		[ -f "$$icon" ] && cp "$$icon" $(BUILD_DIR)/ || true; \
	done
	cd $(BUILD_DIR) && zip -r ../$(BINARY_NAME).alfredworkflow .
	@echo "Created $(BINARY_NAME).alfredworkflow"
