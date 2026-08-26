## Context

Talos is a greenfield agent harness. The repo has no crates yet — only planning scaffolding. The architectural ground rules must exist before the first commit so no early code hardens into accidental structure.

## Goals / Non-Goals

**Goals:**
- Fix the hexagonal invariants (inward deps, core-owned ports, no ambient effects) as permanent truth.
- Declare Rust and a pinned toolchain as permanent ops truth.
- Keep the spec layout-agnostic so any outcome of later experiments fits without editing these specs.

**Non-Goals:**
- Deciding which capabilities are core vs adapters (agent loop, context management, tool dispatch, tool library, session store are all open).
- Any concrete workspace layout, crate roster, or dependency choices.
- Committing to structural or behavioral fidelity to the pi harness; pi is study material for semantics only.

## Decisions

1. **Principle over layout.** The architecture spec names no port and no crate. It states only the invariant (deps point inward, ports owned by core, no ambient I/O). Rationale: the core/adapter boundary for specific capabilities is unknown and will be discovered by experiment (e.g., context management may become a port with swappable adapters). An enumerating spec would rot on the first experiment.
2. **No ambient I/O/clock is absolute.** Determinism of core given its port inputs buys replayable sessions and instant tests — a development superpower for a harness project. No exemptions.
3. **Rust with a committed toolchain pin.** Language selection passes the swap test cleanly (ops plane owns it alone). A pin file (`rust-toolchain.toml` shape) makes fresh clones reproducible without tribal knowledge.
4. **Dylint as the native lint harness.** Custom rules (ambient-I/O ban, ring enforcement) ship as dylint libraries under `lints/`, discovered via workspace metadata and surfaced as compiler diagnostics in rust-analyzer and CI. Chosen over shell-script conformance scans (false positives, no editor integration) and over clippy's global disallow lists (wrong scoping — adapters legitimately use std I/O). Known coupling: dylint lints compile against rustc internal APIs, so lint crates marry the toolchain pin; that coupling is codified in `ops.native-lints`, not left tribal.
5. **Scaffold the workspace in the same change.** A hello-hexagon skeleton (core crate + dummy adapter + role manifest) makes the ring checks non-vacuous from the first commit; without an adapter edge, "core depends on no adapters" proves nothing. The dummy adapter is scaffolding and may die when a real adapter arrives — but some adapter must always exist (`non-vacuous-ring`).
6. **Pi is rationale, not truth.** Study of pi's harness informs semantics but appears nowhere in permanent specs. This avoids Talos owing pi anything structurally forever.

## Enforcement design

Verification strategy per requirement, now fixed against concrete sources.
Two custom dylint libraries carry the architectural plane; one command carries
the pin; review carries language selection until there is code volume to scan.
Every automated check MUST pass vacuously (or skip with a stated limitation)
while the repo has no workspace.

### architecture.hexagonal-core

- **`inward-deps` + `ports-owned-by-core` — ring lint (dylint):** a lint
  scoped to crates designated core in the role manifest; fires when compiled
  code names any extern-crate path outside the core allowlist. Because it sees
  resolved name paths, it catches re-export laundering that a manifest walk
  cannot. One check proves both claims: no external dependency edges, and
  every trait core names is necessarily core-defined.
  - Fixtures: a violating mini-crate (core naming an adapter type) asserted
    to fail via ui_test; the real workspace asserted clean.
  - Failure signal: compiler diagnostic naming the forbidden path and the
    spec requirement.
  - Boundary: applies to name resolution within compiled targets; it does not
    audit build scripts' own dependencies.
- **`no-ambient-effects` — ambient-I/O lint (dylint):** a lint scoped to core
  crates matching ambient-effect expressions (clock reads, filesystem,
  network, environment, process spawn) at the AST level.
  - Fixtures: violating mini-crate per banned family asserted to fail;
    legitimate injected-port usage asserted clean.
  - Failure signal: compiler diagnostic pointing at the expression, help text
    naming the port to inject.
  - Boundary: AST-level detection of known families only; exotic ambient
    effects reached through permitted dependencies need case-by-case lint
    growth. That growth is ordinary spec-tree evolution, not a binding change.

### architecture.foundational-workspace

- **`single-workspace` + `core-role-manifest` + `non-vacuous-ring` — one
  conformance command:** a project-owned command reading `cargo metadata` plus
  the root manifest's role table; fails when first-party crates sit outside
  the workspace, when enforcement-relevant designations are hardcoded instead
  of read from the manifest, or when fewer than one core and one adapter crate
  exist.
  - Failure signal: non-zero exit naming the violated invariant.
  - Boundary: validates structure and designation plumbing, not the semantic
    correctness of who is called core — mis-designating an obvious adapter as
    core would satisfy this command while gutting the ring lint's scope; the
    architectural review lens covers that residue.

### ops.toolchain-rust

- **`pinned-toolchain` — pin-file conformance command:** asserts a committed
  toolchain pin exists, declares channel and version, and that
  `rustup show active-toolchain` resolves to exactly it in a clean
  environment.
  - Boundary: does not prove CI uses the pin; that arrives with CI as a later
    change.
- **`rust-language` — honest review, deliberately degraded:** no automated
  check meaningfully exercises "all production code is Rust" against a
  near-empty repo; a file-extension scanner would be theater. Bound to the ops
  review lens. Hardening trigger: once production layout exists, promote to a
  conformance command over tracked production paths.

### ops.native-lints

- **`dylint-harness` + `lints-track-toolchain` — lint-build command:** the
  same CI step that builds the lint libraries doubles as the check — it fails
  when declared lint libraries fail to compile against the pinned toolchain,
  and `cargo dylint --all` discovery failing (library added under `lints/`
  but not declared) surfaces as zero-libraries-loaded, which the step treats
  as failure once any library exists.
  - Boundary: proves buildability and discovery, not that each lint's logic is
    correct — that lives in each library's own ui_test fixtures.

### Vagueness flags

None. Every requirement above has at least one check that could fail it today
or names its concrete hardening trigger.

## Risks / Trade-offs

- [Dylint lints break on toolchain bumps (rustc internal APIs)] -> Coupling codified in `ops.native-lints`: lint crates compile against the pin and move with it; a bump that breaks lints blocks the bump.
- [Principle-level spec feels abstract to new contributors] -> Pair each requirement with a concrete scenario; the scenarios carry the intuition.
- [Toolchain pin ages] -> Pin bumps are ordinary ops changes; nothing else moves.

## Migration Plan

Greenfield: the first code commit establishes the workspace already satisfying both specs. No migration needed; rollback is deleting the change.
