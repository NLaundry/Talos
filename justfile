# Talos: run everything through just (https://github.com/casey/just).
# Thin verbs only — assertions live in tools/check-* and the dylint lints.

default:
    @just --list

# Verify the committed toolchain pin resolves
check-pin:
    tools/check-pin

# Verify workspace structure and role manifest
check-workspace:
    tools/check-workspace

# Build lint libraries against the nightly lint pin and run them over the workspace
check-lints:
    tools/check-lints

# Check formatting (no writes)
fmt-check:
    cargo fmt --all -- --check

# Write formatting
fmt:
    cargo fmt --all

# Clippy, warnings denied
clippy:
    cargo clippy -p talos-core -p talos-adapter-dummy --all-targets -- -D warnings

# Unit and integration tests (product crates)
test:
    cargo test -p talos-core -p talos-adapter-dummy

# Lint library fixture suites
test-lints:
    cd lints/talos-ring && cargo test --release --test ui
    cd lints/talos-purity && cargo test --release --test ui

# Everything CI runs, in order
ci: check-pin check-workspace check-lints fmt-check clippy test test-lints
