# Design: Lint Budget

## Context

The workspace skeleton (`crates/talos-core`, `crates/talos-adapter-dummy`,
`lints/talos-*`) is specced and standing: toolchain pin, hexagonal core,
repo-owned dylint lints, just task runner. No code-writing practices exist
yet. The `talos-rust-conventions` idea ranks a tiered lint wall first because
it is pure configuration — no design debate blocks it — and because every
later practice (typed errors, panic-free API, property tests) is easier to
land against code that already cannot panic.

Constraint from the governed model: the lint *policy* lives in the
code-quality plane; the clippy/just wiring is its enforcement, not separate
truth. The existing `ops.native-lints` spec keeps owning the dylint library
mechanism.

## Goals / Non-Goals

**Goals:**
- Strictness as the default path: one `[workspace.lints]` block and one
  `[lints] workspace = true` marker in every member crate.
- Panic routes mechanically closed outside test code.
- Explicit, bounded escape hatches so suppressions are auditable.
- A gate that fails builds, not a linter that prints advice.

**Non-Goals:**
- Choosing rustfmt settings (separate formatting-policy candidate).
- Enabling the nursery group or per-member strictness tuning.
- Any dylint custom lint work (that belongs to later stack members if the
  clippy set proves insufficient).

## Decisions

### D1: Workspace `[workspace.lints]` with member opt-in
Cargo requires each member to set `[lints] workspace = true`. The root block
owns the complete policy. Member manifests contain only the inheritance
marker. The workspace check rejects a member that omits the marker or restates
the policy. Rejected alternative: a justfile-side clippy flag list. That list
can drift from the manifests.

### D2: Deny Tier 1, warn Tier 2, accrue Tier 3
Deny for the six panic-route lints gives hard failures where correctness is at
stake; warn for pedantic keeps signal high while the codebase is young, with
promotion to deny decided later per lint. Restriction lints beyond the panic
set are adopted per-crate with justification to avoid training `#[allow]`
spam. Rejected alternatives: everything-deny now (noise before code exists);
everything-warn (gates that don't fail are advice, and agents ignore advice).

### D3: `cfg_attr(test)` as the only blanket exemption
Test code legitimately uses `unwrap`/`expect`. The exemption must be a single
recognizable mechanism so review can distinguish sanctioned test ergonomics
from smuggled production panics. Production suppressions stay scoped
item-level with justification comments.

### D4: Add a canonical check path
The justfile has `clippy` and `ci` recipes, but it has no `check` recipe. Add a
`check` recipe that runs
`cargo clippy --workspace --all-targets -- -D warnings`. Make `ci` use `check`.
Keep `clippy` as a compatibility alias. A seeded violation must fail `check`.
This command is the conformance source for the gate-fails-build requirement.

### Source contracts for planned bindings

- **static-analysis → `tools/check-workspace`**: the tool reads workspace
  member manifests. It rejects a missing `[lints] workspace = true` marker or
  a member-level policy override. Failure signal: nonzero exit naming the
  member. Boundary: proves inheritance wiring, not lint behavior.
- **lint → `Cargo.toml`**: clippy/rustc read `[workspace.lints]` natively;
  running the native harness (`cargo clippy`) over the workspace executes the
  policy. Failure signal: nonzero exit naming the violated lint. Boundary:
  proves the config exists and fires on seeded violations; does not prove
  future code complies (the gate runs continuously).
- **command → `justfile` check recipe**: seeded-violation probe establishes
  the escalation actually fails the build. Boundary: proves the wiring once,
  not ongoing compliance.
- **review → code-quality lens**: escape-hatch pattern, undeclared pedantic
  relaxations, unjustified Tier 3 adoptions. Boundary: judgment strength; no
  automated check can assess justification quality.

## Enforcement design

- Assertions live in four sources: the workspace audit, the workspace
  manifest, the check recipe, and the review lens. Details stay here and in
  the sources per the compact-manifest rule.
- Harness: project-native cargo/clippy via the just runner; no new tooling.
- Known boundaries recorded above; no hollow bindings planned — every
  automated binding maps to a source that genuinely executes.

## Risks / Trade-offs

- [Skeleton crates may violate Tier 1 on landing] -> Fix forward; the crates
  are near-empty, and fixes land in this change's tasks.
- [Pedantic warnings may flood early development] -> Warnings do not block
  builds until promoted to deny; promotion is a deliberate per-lint decision.
- [Clippy lints shift between toolchain versions] -> Toolchain is pinned
  (`ops.toolchain-rust`); upgrades review the lint diff deliberately.
- [`missing_docs` noise on internal items] -> Scoped to public items by rustc
  semantics; private APIs unaffected.

## Migration Plan

1. Add `[workspace.lints]` to the root manifest and the inheritance marker to
   each member manifest. Run clippy and fix skeleton fallout.
2. Add the `check` recipe, update `ci`, and keep the `clippy` alias. Run the
   seed-and-fail probe.
3. Archive: spec delta merges to `specs/code-quality/lint-budget/`.

Rollback is trivial: revert the manifest block and the recipe line; no
dependencies or data involved.
