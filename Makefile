NAME    := rustpet
VERSION := $(shell sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)
ARCH    := $(shell uname -m)
BIN     := target/release/$(NAME)
DIST    := dist
PKG     := $(NAME)-$(VERSION)-$(ARCH)-linux

.PHONY: build test run publish clean

build:
	cargo build --release

test:
	cargo test --release

run:
	cargo run --release

# Package a release build (tests must pass) into dist/<name>-<version>-<arch>-linux.tar.gz
publish: test build
	rm -rf $(DIST)/$(PKG)
	mkdir -p $(DIST)/$(PKG)
	cp $(BIN) README.md LICENSE $(DIST)/$(PKG)/
	strip $(DIST)/$(PKG)/$(NAME)
	tar -C $(DIST) -czf $(DIST)/$(PKG).tar.gz $(PKG)
	rm -rf $(DIST)/$(PKG)
	@echo "Published $(DIST)/$(PKG).tar.gz"

clean:
	cargo clean
	rm -rf $(DIST)
