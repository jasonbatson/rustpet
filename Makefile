NAME    := rustpet
VERSION := $(shell sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)
ARCH    := $(shell uname -m)
BIN     := target/release/$(NAME)
DIST    := dist
PKG     := $(NAME)-$(VERSION)-$(ARCH)-linux

# Container runtime for the Android build: docker, or podman if that is all there is.
CONTAINER ?= $(shell command -v docker 2>/dev/null || command -v podman 2>/dev/null)
APK_IMAGE := rustpet-android
APK       := target/android/$(NAME).apk

.PHONY: build test lint run publish android android-install clean

build:
	cargo build --release

test:
	cargo test --release

# Clippy, with warnings as errors (as CI runs it).
lint:
	cargo clippy --release --all-targets -- -D warnings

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

# Build a release APK with cargo-quad-apk, in a container (android/Dockerfile).
# Crates are cached in target/, and the debug signing key in ~/.android so
# every build can be installed over the last one.
android:
	@test -n "$(CONTAINER)" || { echo "android: needs docker or podman"; exit 1; }
	$(CONTAINER) build -t $(APK_IMAGE) android
	mkdir -p target/android-cargo-registry $(HOME)/.android
	$(CONTAINER) run --rm \
		-v $(CURDIR):/root/src:z \
		-v $(CURDIR)/target/android-cargo-registry:/root/.cargo/registry:z \
		-v $(HOME)/.android:/root/.android:z \
		$(APK_IMAGE) sh /root/src/android/build.sh
	@echo "Built $(APK)"

# Install the APK on a device connected over USB (needs adb).
android-install: android
	adb install -r $(APK)

clean:
	cargo clean
	rm -rf $(DIST)
