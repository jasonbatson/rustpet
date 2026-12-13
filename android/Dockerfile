# cargo-quad-apk's image with a current Rust: the image ships Rust 1.79, and
# RustPet needs 1.85+ (edition 2024). Built by `make android`.
FROM docker.io/notfl3/cargo-apk
RUN rustup toolchain install stable --profile minimal \
        --target aarch64-linux-android armv7-linux-androideabi \
    && rustup default stable
