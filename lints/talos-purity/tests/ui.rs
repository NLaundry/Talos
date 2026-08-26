#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::indexing_slicing,
        missing_docs,
        reason = "test harnesses may use panicking setup and omit public documentation"
    )
)]

use std::path::Path;
use std::process::Command;

/// Builds this lint library and places the @toolchain-suffixed dylib where
/// `dylint_testing`'s driver expects it (the repo does not use `dylint-link` as
/// its global linker).
fn ensure_built_library() {
    let name = env!("CARGO_PKG_NAME");
    let crate_name = name.replace('-', "_");
    let status = Command::new("cargo")
        .args(["build"])
        .status()
        .expect("cargo build");
    assert!(status.success());

    let output = Command::new("rustc")
        .args(["--version", "--verbose"])
        .output()
        .expect("rustc -vV");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let host = stdout
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .expect("host line")
        .trim()
        .to_owned();
    let toolchain = std::env::var("RUSTUP_TOOLCHAIN").unwrap_or_else(|_| format!("nightly-{host}"));

    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("workspace root")
        .to_owned();
    let src = root
        .join("target/debug")
        .join(format!("lib{crate_name}.dylib"));
    let dst = root
        .join("target/debug")
        .join(format!("lib{crate_name}@{toolchain}.dylib"));
    if src.exists() {
        std::fs::copy(&src, &dst).expect("copy dylib");
    }
}

#[test]
fn fixtures() {
    ensure_built_library();
    dylint_testing::ui::Test::src_base(env!("CARGO_PKG_NAME"), "ui")
        .dylint_toml("[talos-purity]\ncore_crates = [\"violates_purity\", \"respects_purity\"]")
        .run();
}
