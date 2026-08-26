---
id: architecture.foundational-workspace
---

## Purpose

A single Cargo workspace with an explicit core-role manifest gives every
structural check a stable substrate, so ring enforcement is exercised rather
than vacuous from the first commit.

## ADDED Requirements

### Requirement: Single workspace root
**ID:** `single-workspace`
All first-party Rust code SHALL live in one Cargo workspace rooted at the repository root.

#### Scenario: Crate outside the workspace
**ID:** `crate-outside-workspace`
- **WHEN** a first-party crate exists outside the workspace membership
- **THEN** architectural enforcement reports it

### Requirement: Core role manifest
**ID:** `core-role-manifest`
The workspace root manifest SHALL designate which members are core crates, and ring enforcement SHALL read that designation instead of hardcoding crate names.

#### Scenario: New core crate registered
**ID:** `new-core-crate`
- **WHEN** a new crate is designated core in the role manifest
- **THEN** ring enforcement applies inward-dependency and purity rules to it without code changes

### Requirement: Non-vacuous ring
**ID:** `non-vacuous-ring`
The workspace SHALL contain at least one core-designated crate and at least one adapter-designated crate, so dependency-direction enforcement always has a real edge to police.

#### Scenario: Adapter removed leaving no edge
**ID:** `no-adapter-left`
- **WHEN** the last adapter-designated crate is removed from the workspace
- **THEN** architectural enforcement fails until a replacement adapter exists
