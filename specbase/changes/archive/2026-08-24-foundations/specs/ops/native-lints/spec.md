---
id: ops.native-lints
---

## Purpose

The repo lints itself with dylint, so architectural rules surface as compiler
diagnostics in editor and CI instead of ad-hoc scripts.

## ADDED Requirements

### Requirement: Dylint harness
**ID:** `dylint-harness`
The project's custom lint rules SHALL be dylint libraries under `lints/`, and the workspace SHALL declare them so `cargo dylint --all` discovers and runs them without extra wiring.

#### Scenario: Lint library discovered
**ID:** `lint-discovered`
- **WHEN** a lint library is added under `lints/` and declared in workspace metadata
- **THEN** `cargo dylint --all` runs its rules over the workspace

### Requirement: Lints track the toolchain pin
**ID:** `lints-track-toolchain`
Lint crates SHALL compile against the committed toolchain pin; a toolchain change that breaks the lint build SHALL block the toolchain change until fixed.

#### Scenario: Toolchain bump breaks lints
**ID:** `bump-breaks-lints`
- **WHEN** the pinned toolchain is changed and a lint crate no longer compiles
- **THEN** CI fails on the lint build, surfacing the coupling before merge
