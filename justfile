# Command runner for development tasks. See https://just.systems
# All required tools are preinstalled in the dev container (docker/Dockerfile).

# List available recipes
default:
    @just --list

# Format the source code
fmt:
    @cargo fmt -- --emit=files

# Run the tests
test:
    @cargo test

# Build a debug binary
build:
    @cargo build
    @ls -lh target/debug

# Build release binaries for the host, Windows and Linux (musl)
build-rel: clean
    @cargo build --release
    @ls -lh target/release
    @just build-targets

# Build release binaries for distribution and archive them into dist
build-publish: clean build-targets publish

# Cross-compile release binaries for Windows and Linux (musl)
[private]
build-targets:
    @cargo build --release --target x86_64-pc-windows-gnu
    @cargo build --release --target x86_64-unknown-linux-musl

# Remove build artifacts
clean:
    @rm -rf target
    @rm -rf dist

# Generate CREDITS from dependency licenses (requires cargo-about)
credits:
    @cargo about generate --fail --output-file CREDITS about.hbs

# Archive the built binaries into dist
publish:
    @bash scripts/publish.sh
