## Context

`foundations` delivered four governed pairs and their enforcement sources: two dylint lint libraries, three conformance commands under `tools/`, and a stable/nightly dual toolchain pin. Nothing names these gates uniformly yet.

## Goals / Non-Goals

**Goals:**
- One committed entry point for all operational commands.
- CI symmetry by construction: `just ci` IS the CI pipeline definition.

**Non-Goals:**
- Installing CI infrastructure (a later change wires `just ci` into a runner).
- Moving any assertion logic out of `tools/` and lints.
- Revisiting workspace structure (governed elsewhere).

## Decisions

1. **`just` over Make and xtask.** Single static binary, argument support, no tab/phony baggage, dominant convention in modern Rust repos. xtask's zero-install property was weighed and declined: Talos already requires cargo/rustup, and one more small install is cheaper than maintaining a Rust task binary. Swap test clean — replacing `just` touches this change's outputs only.
2. **Thin recipes, fat tools.** The justfile maps verbs to calls; every assertion stays in an enforcement source that a spec binding points at. This keeps the swap test trivial and avoids a second place where truth hides.
3. **`ci` runs everything.** pin → workspace → lints → clippy/fmt/tests, in dependency order.

## Enforcement design

- **`justfile-committed` + `recipes-without-logic` — `tools/check-justfile`:**
  asserts the justfile exists at root, parses recipe bodies, fails on bodies
  containing shell conditionals/assertions (`if`, `test `, `[ `, `&&` chains
  beyond simple sequencing) rather than tool invocations, and requires a `ci`
  recipe whose body invokes the owned gates (check-pin, check-workspace,
  check-lints).
  - Failure signal: non-zero exit naming the offending recipe and line.
  - Boundary: heuristic textual scan of recipe bodies; a sufficiently oblique
    logic smuggle needs human review. The architectural review lens covers the
    residue if this ever becomes a real pattern.
- **Scenario `just-list`:** covered implicitly — the check runs `just --list`
  and requires `ci` in its output as part of the same command source.

## Risks / Trade-offs

- [Contributors without `just`] -> README documents the one-line install; recipes are readable shell for anyone who refuses.
- [Heuristic logic detector false-positives on legitimate sequencing] -> The check flags only known assertion patterns; sequencing with `&&` remains allowed.

## Migration Plan

Greenfield addition: add justfile + checker + README section; archive. Rollback is deleting three files.
