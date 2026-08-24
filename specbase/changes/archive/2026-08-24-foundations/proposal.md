## Why

Talos is an agent harness built on strict ports-and-adapters (hexagonal) principles. No code exists yet, so this is the moment to fix the architectural ground rules before any layout hardens. The project also needs its language and toolchain declared as durable ops truth.

## What Changes

- Establish the hexagonal-core invariant as permanent architectural truth: dependencies point inward, every port is owned by core, and core performs no ambient I/O (no clock, filesystem, network, or process access outside injected ports).
- Establish Rust as the implementation language with a pinned toolchain as permanent ops truth.
- Establish dylint as the native custom-lint harness as permanent ops truth: repo-owned lint crates compile against the pinned toolchain and move with it.
- Establish the foundational Cargo workspace as permanent architectural truth: one workspace at repo root, a role manifest designating core crates, and a non-vacuous ring (at least one core crate and one adapter crate) so dependency-direction enforcement is exercised from day one.
- Explicitly NOT decided here: which capabilities are core vs adapters beyond the scaffold pair (agent loop, context management, tool dispatch, tool library, session store are all candidates to be settled by later changes).

## Planes

### Behavioral truth

- None. This change establishes structural and selection truth only; no user- or client-visible behavior exists yet.

### Architectural truth

- `architecture.hexagonal-core`: dependency direction, port ownership, and ambient-I/O prohibition for the core (new)
- `architecture.foundational-workspace`: single Cargo workspace, core role manifest, non-vacuous core/adapter ring (new)

### Ops

- `ops.toolchain-rust`: Rust language selection and pinned toolchain (new)
- `ops.native-lints`: dylint as the native custom-lint harness, coupled to the toolchain pin (new)

## Enforcement intent

| Covered truth | Planned type | Planned source | Intended proof |
|---|---|---|---|
| `inward-deps`, `ports-owned-by-core` | `lint` | `lints/talos-ring/src/lib.rs` | dylint diagnostic fires when core code names any extern-crate path outside the core allowlist (catches re-export laundering) |
| `no-ambient-effects` | `lint` | `lints/talos-purity/src/lib.rs` | dylint diagnostic fires on ambient clock/fs/net/env/process expressions in core crates |
| `single-workspace`, `core-role-manifest`, `non-vacuous-ring` | `command` | `tools/check-workspace` | conformance command over `cargo metadata` + role manifest fails on outside crates, hardcoded designations, or a vacuous ring |
| `pinned-toolchain` | `command` | `tools/check-pin` | committed pin resolves via rustup to the active toolchain |
| `rust-language` | `review` | `ops` lens | ops review confirms production code stays Rust until code volume justifies a scanner |
| `dylint-harness`, `lints-track-toolchain` | `command` | `tools/check-lints` | lint libraries build against the pin; discovery failure or build failure blocks merge |

## Impact

- No existing code is affected; the repo currently has no crates.
- Future code layout must satisfy both specs from the first commit (expected: a Cargo workspace where a core crate depends on no adapter crate).
- The open-source pi harness serves as study/reference material for learning semantics only; Talos owes pi nothing structurally, and no spec references it.
