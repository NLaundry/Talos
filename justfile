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

# Verify the exact lint policy and sanctioned suppression shapes
check-lint-policy:
    tools/check-lint-policy

# Clippy and Rustdoc over the workspace, with warnings denied
check: check-lint-policy
    PATH="$(dirname "$(rustup which --toolchain nightly-2026-08-10 cargo)"):$PATH" RUSTUP_TOOLCHAIN=nightly-2026-08-10 CARGO_TARGET_DIR=target/clippy-check cargo clippy --workspace --all-targets -- -D warnings
    PATH="$(dirname "$(rustup which --toolchain nightly-2026-08-10 cargo)"):$PATH" RUSTUP_TOOLCHAIN=nightly-2026-08-10 CARGO_TARGET_DIR=target/doc-check RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# Compatibility alias for the previous command name
clippy: check

# Unit and integration tests (product crates)
test:
    cargo test -p talos-core -p talos-adapter-dummy

# Lint library fixture suites
test-lints:
    cd lints/talos-ring && PATH="$PWD/../../tools/rustup-shims:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-08-10 cargo test --release --test ui
    cd lints/talos-purity && PATH="$PWD/../../tools/rustup-shims:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-08-10 cargo test --release --test ui

# Everything CI runs, in order
ci: check-pin check-workspace check-lints fmt-check check test test-lints
