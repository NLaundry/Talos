## 1. Truth implementation: workspace skeleton satisfying the spec pairs

- [x] 1.1 Install rustup and the pinned stable toolchain (with rustc-dev component) so the pin governs product code and lint crates alike
- [x] 1.2 Scaffold the Cargo workspace: root Cargo.toml (members, `[workspace.metadata.talos]` role manifest, dylint library discovery), `rust-toolchain.toml` pin, `crates/talos-core` (lib, zero deps beyond std), `crates/talos-adapter-dummy` (depends on talos-core)
- [x] 1.3 Implement `lints/talos-ring`: dylint library scoped to core-designated crates that fires when code names extern-crate paths outside the core allowlist; ui_test fixtures for violating and clean cases
- [x] 1.4 Implement `lints/talos-purity`: dylint library scoped to core-designated crates that fires on ambient clock/filesystem/network/environment/process expressions; ui_test fixtures for violating and clean cases

## 2. Evidence delivery: one block per planned source

### tools/check-pin (binding pin-conformance)

- [x] 2.1 Implement source tools/check-pin through its native harness (executable conformance command asserting committed pin resolves via the toolchain manager)
- [x] 2.2 Link binding pin-conformance in enforcement.yaml with type, requirement covers, and source
- [x] 2.3 Execute source tools/check-pin through the project-native harness
- [x] 2.4 Record the command/procedure and result in change progress

### tools/check-workspace (binding workspace-conformance)

- [x] 2.5 Implement source tools/check-workspace through its native harness (conformance command over cargo metadata + role manifest: single workspace, designation read from manifest, non-vacuous ring)
- [x] 2.6 Link binding workspace-conformance in enforcement.yaml with type, requirement covers, and source
- [x] 2.7 Execute source tools/check-workspace through the project-native harness
- [x] 2.8 Record the command/procedure and result in change progress

### tools/check-lints (binding lint-build)

- [x] 2.9 Implement source tools/check-lints through its native harness (build lint libraries against the pinned toolchain; fail on build failure or zero discovered libraries)
- [x] 2.10 Link binding lint-build in enforcement.yaml with type, requirement covers, and source
- [x] 2.11 Execute source tools/check-lints through the project-native harness
- [x] 2.12 Record the command/procedure and result in change progress

### lints/talos-ring + lints/talos-purity (bindings ring-lint, ambient-io-lint)

- [x] 2.13 Implement sources through their native harness (cargo dylint over the workspace plus fixture suites); built in tasks 1.3/1.4, verified end-to-end here
- [x] 2.14 Link bindings ring-lint and ambient-io-lint in enforcement.yaml with type, requirement covers, and source
- [x] 2.15 Execute sources through the project-native harness (cargo dylint --all clean over workspace; fixtures assert expected diagnostics)
- [x] 2.16 Record the command/procedure and result in change progress

## 3. Cleanup

- [x] 3.1 No retired sources; nothing to remove

## Evidence log

| Command | Result |
|---|---|
| `tools/check-pin` | OK — active toolchain resolves to pinned 1.98.0 |
| `tools/check-workspace` | OK — single workspace, roles from manifest, ring non-vacuous (1 core / 1 adapter); negative tested by emptying the adapter role (fails) |
| `tools/check-lints` | OK — 2 libraries built against the nightly lint pin and run over the workspace |
| Negative probe: ambient `SystemTime::now` + `env::var` in talos-core | check-lints FAILS with `reads ambient state` diagnostics (architecture.hexagonal-core#no-ambient-effects) |
| Negative probe: foreign-crate import (`serde`) in talos-core | check-lints FAILS with `core names external crate` diagnostics (inward-deps / ports-owned-by-core), caught through re-export paths |
| `cargo test` in lints/talos-purity | fixtures pass: violates_purity flagged per snapshot, respects_purity clean |
| `cargo test` in lints/talos-ring | fixtures pass: violate example flagged per snapshot, clean example clean |
| Plain `cargo build && cargo test` on stable pin | product crates build and test clean |

## Implementation notes (transitional, for the archive)

- rustup installed via Homebrew; stable 1.98.0 pinned at root, nightly-2026-08-10 pinned under `lints/` (dylint compatibility gates are nightly-date based; a stable toolchain cannot compile lint libraries).
- `dylint_linting` vendored under `lints/vendor/dylint-linting` with two local patches (published 6.0.4 lacks 2026+ rustc API gates; recent nightlies renamed `register_late_pass` → `register_late_lint_pass`). Delete vendor dir when upstream releases both fixes.
- Diagnostics are emitted via `dcx().span_err`, bypassing lint-level machinery (no `#[allow]`); acceptable boundary until upstream stabilizes.
- Library name keys in `dylint.toml` use dashed package names (`[talos-ring]`).
