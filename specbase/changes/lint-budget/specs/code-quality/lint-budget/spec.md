---
id: code-quality.lint-budget
---

## Purpose

This spec defines the workspace lint wall: the tiered clippy/rustc policy that
every workspace member inherits, so mechanical gates — not prose conventions —
shape all code written in this repo.

## ADDED Requirements

### Requirement: Workspace-level single inheritance point
**ID:** `workspace-single-source`
The root `Cargo.toml` SHALL declare the complete lint policy under
`[workspace.lints]`. Every workspace member SHALL declare
`[lints] workspace = true`, including tooling-role members (`lints/talos-*`).
No member crate MAY restate or weaken a workspace-level lint binding except
through the sanctioned escape-hatch pattern (see `escape-hatch-pattern`).
There are no role-based blanket exemptions.

#### Scenario: New crate inherits the wall
**ID:** `new-crate-inherits`
- **WHEN** a new member crate is added
- **THEN** its manifest declares `[lints] workspace = true` before the workspace
  check and clippy gates pass

#### Scenario: Member cannot weaken the wall
**ID:** `member-cannot-weaken`
- **WHEN** the workspace check inspects member crate manifests
- **THEN** it reports a missing inheritance marker or a member-level policy
  override as a violation

### Requirement: Rustdoc integrity lints are denied
**ID:** `docs-lints-denied`
Rustdoc lints SHALL deny broken intra-doc links (`rustdoc::broken_intra_doc_links`)
at the workspace level, so public documentation cannot reference items that
no longer exist.

#### Scenario: Stale doc link fails the build
**ID:** `stale-doc-link-fails`
- **WHEN** a doc comment links to an item that was renamed or removed
- **THEN** the check gate fails on `broken_intra_doc_links`

### Requirement: Lint advice matches the pinned toolchain floor
**ID:** `msrv-synced`
Clippy's `msrv` configuration SHALL be set to match the pinned toolchain's
version, so lint suggestions never recommend features newer than the compiler
floor accepts.

#### Scenario: MSRV mismatch flagged
**ID:** `msrv-mismatch-flagged`
- **WHEN** the clippy msrv setting diverges from the pinned toolchain version
- **THEN** review reports the drift

### Requirement: Tier 1 panic-route lints are denied
**ID:** `tier1-denied`
Clippy SHALL deny `unwrap_used`, `expect_used`, `panic`, `todo`,
`unimplemented`, and `indexing_slicing` at the workspace level, and rustc
SHALL forbid `unsafe_code` and warn on `missing_docs` for public items. No
panic route through these constructs may survive compilation of shipped code.

#### Scenario: Panic construct fails the build
**ID:** `panic-fails-build`
- **WHEN** non-test code calls `.unwrap()`, `.expect()`, `panic!`, `todo!`,
  `unimplemented!`, or indexes a slice/vec directly
- **THEN** the check gate fails, naming the violated lint

#### Scenario: Test code is exempt by mechanism
**ID:** `test-exemption`
- **WHEN** test code needs ergonomic panicking constructors
- **THEN** it opts out via the blanket `cfg_attr(test)` exemption pattern,
  not per-call-site allows

### Requirement: Pedantic group active with enumerated relaxations
**ID:** `pedantic-enumerated`
Clippy's `pedantic` group SHALL be enabled as warnings at the workspace level,
and only lints explicitly enumerated in the workspace config
(`module_name_repetitions`, `must_use_candidate`, `missing_panics_doc`) MAY be
re-relaxed from it. The allow-list in the config and this enumeration MUST stay
identical.

#### Scenario: Relaxation without enumeration is a violation
**ID:** `undeclared-relaxation`
- **WHEN** the workspace config relaxes a pedantic member not named in this spec
- **THEN** review reports the undeclared relaxation

### Requirement: Tiered accrual for restriction lints
**ID:** `tier3-accrual`
Additional restriction lints (`print_stdout`, `print_stderr`, `dbg_macro`,
`as_conversions`, `rc_buffer`, `str_to_string` and successors) MAY be adopted
per-crate over time; each adoption MUST carry a written justification at the
adoption site. The nursery group and noise lints (`min_ident_chars`,
`absolute_paths`, `question_mark_used`) SHALL NOT be enabled wholesale.

#### Scenario: Justified adoption
**ID:** `justified-adoption`
- **WHEN** a crate adopts a Tier 3 restriction lint
- **THEN** the adopting `[lints]` entry carries a comment stating why

### Requirement: Violations fail the build
**ID:** `gate-fails-build`
The project check command SHALL run clippy over all workspace members with
warnings escalated to errors (`-D warnings`), so any lint violation fails the
gate rather than printing advice.

#### Scenario: Seeded violation fails the gate
**ID:** `seeded-violation`
- **WHEN** a violation of any denied lint exists in non-test code and the check
  command runs
- **THEN** the command exits nonzero and names the violated lint

### Requirement: Sanctioned escape-hatch pattern
**ID:** `escape-hatch-pattern`
Any lint suppression outside test code MUST be a scoped `#[allow(...)]`
carrying a justification on the same item, enforced mechanically by denying
`allow_attributes_without_reason`; blanket suppressions are permitted only
through `#![cfg_attr(test, allow(...))]` at module roots of test code.

#### Scenario: Bare suppression is rejected
**ID:** `bare-suppression-rejected`
- **WHEN** non-test code contains an `#[allow]` without a reason attribute
  or adjacent justification
- **THEN** the check gate fails on `allow_attributes_without_reason`, naming
  the suppression
