---
id: ops.toolchain-rust
---

## Purpose

The project fixes Rust and an exact toolchain as durable selection truth, so
every clone builds reproducibly without tribal knowledge.

## ADDED Requirements

### Requirement: Rust implementation
**ID:** `rust-language`
The project SHALL be implemented in Rust. All production code and first-party tooling SHALL build with the project toolchain.

#### Scenario: Non-Rust production code
**ID:** `non-rust-production`
- **WHEN** a commit introduces production code in another language
- **THEN** the change is rejected in review as an ops violation

### Requirement: Pinned toolchain
**ID:** `pinned-toolchain`
The project SHALL declare its exact toolchain (stable channel, edition) in a committed toolchain pin file, and all builds and checks SHALL resolve through that pin.

#### Scenario: Fresh clone builds reproducibly
**ID:** `fresh-clone-build`
- **WHEN** a contributor clones the repository on a machine with only rustup installed
- **THEN** rustup resolves the pinned toolchain from the committed pin file and the build succeeds without manual version selection
