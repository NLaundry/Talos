# Tasks: Lint Budget

## 1. Truth implementation

- [ ] 1.1 Add `[workspace.lints]` to root `Cargo.toml`: rust section sets `unsafe_code = "forbid"` and `missing_docs = "warn"`; clippy section denies `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `indexing_slicing`, `rustdoc::broken_intra_doc_links`, and `allow_attributes_without_reason`; enables `pedantic` as warnings with exactly the three enumerated re-relaxations (`module_name_repetitions`, `must_use_candidate`, `missing_panics_doc`); sets clippy `msrv` to match the pinned toolchain version
- [ ] 1.2 Add `[lints] workspace = true` to every member manifest under `crates/*` and `lints/talos-*`
- [ ] 1.3 Add the sanctioned test-code exemption pattern (`#![cfg_attr(test, allow(...))]`) where tests exist and fix any Tier-1 fallout in all workspace members
- [ ] 1.4 Add a `check` recipe that runs `cargo clippy --workspace --all-targets -- -D warnings`; make `ci` use `check`; keep `clippy` as a compatibility alias

## 2. Evidence delivery

### Source: `Cargo.toml#workspace-lints` (bindings: workspace-lint-policy)

- [ ] 2.1 Implement the lint policy through its native harness (clippy reads `[workspace.lints]` directly)
- [ ] 2.2 Confirm binding `workspace-lint-policy` in enforcement.yaml links type `lint`, covers the three requirements, source `Cargo.toml#workspace-lints`
- [ ] 2.3 Execute `just check` (clippy pass) over the whole workspace and confirm zero violations
- [ ] 2.4 Record command and result in change progress notes

### Source: `tools/check-workspace` (binding: workspace-lint-inheritance)

- [ ] 2.5 Extend the workspace check tool to reject a member that omits `[lints] workspace = true` or declares a member-level lint policy
- [ ] 2.6 Confirm binding `workspace-lint-inheritance` links type `static-analysis`, covers `workspace-single-source`, source `tools/check-workspace`
- [ ] 2.7 Remove one inheritance marker, run `just check-workspace`, verify nonzero exit naming the member, then restore the marker
- [ ] 2.8 Record command and probe result in change progress notes

### Source: `justfile#check` (binding: check-gate)

- [ ] 2.9 Implement the escalation in the check recipe through its native harness (just runner)
- [ ] 2.10 Confirm binding `check-gate` links type `command`, covers `gate-fails-build`, source `justfile#check`
- [ ] 2.11 Seed a temporary Tier-1 violation in non-test code, run `just check`, verify nonzero exit naming the lint, then revert the seed
- [ ] 2.12 Record probe result in change progress notes

### Lens: `code-quality` (bindings: msrv-sync-review, suppression-review)

- [ ] 2.13 Confirm the review bindings cover `msrv-synced` and `tier3-accrual`, with source `code-quality`
- [ ] 2.14 Run the review-panel code-quality lens over the change residue; record findings for Tier-3 accrual and MSRV sync

## 3. Cleanup

- None: no sources are retired by this change.
