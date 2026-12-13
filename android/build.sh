#!/bin/sh
# Runs inside the rustpet-android container (see `make android`).
#
# cargo-quad-apk embeds a 2022 Cargo library that can't read edition 2024
# manifests or version 4 lockfiles, so build from a staging copy that says
# edition 2021 (the code needs nothing newer) and lockfile version 3 (the
# same as 4 for crates.io-only dependencies, so the same versions are used).
set -e
rm -rf /build
mkdir -p /build
cp -r /root/src/Cargo.toml /root/src/Cargo.lock /root/src/src /root/src/assets /build/
mkdir -p /build/android
cp -r /root/src/android/res /build/android/
cd /build
sed -i 's/^edition = "2024"/edition = "2021"/' Cargo.toml
sed -i 's/^version = 4$/version = 3/' Cargo.lock
cargo quad-apk build --release
mkdir -p /root/src/target/android
cp target/android-artifacts/release/apk/rustpet.apk /root/src/target/android/
