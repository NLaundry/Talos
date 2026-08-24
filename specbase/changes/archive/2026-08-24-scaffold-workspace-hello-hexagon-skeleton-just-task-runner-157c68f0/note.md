# scaffold-workspace: hello-hexagon skeleton + just task runner

Decided during foundations exploration. Scope slimmed 2026-08-23: foundations'
apply phase now builds everything its enforcement bindings demand (workspace
skeleton, pin file, both lint libraries, three conformance commands). What
remains HERE is contributor-facing operations polish:

## Scope

- justfile as thin front door: verb recipes only, zero logic; all assertions
  stay in tools/check-* and the dylint lints
- Recipes: default/check/lint/fmt/test/ci — CI runs the same recipes developers
  run locally (symmetry rule)
- New spec pair ops.task-runner ("project exposes its checks through a
  committed justfile; recipes wrap project-owned tools and contain no logic"),
  authored through this change's proposal flow
- Contributor polish: README build/run section pointing at `just --list`

## Context

Enforcement bindings these sources satisfy live in the foundations change:
specs/architecture/hexagonal-core, specs/architecture/foundational-workspace,
specs/ops/toolchain-rust, specs/ops/native-lints. Task-runner selection was
made during exploration: `just` over xtask (zero-install purism) and over
Make (culture fit); swap-test clean, owned by the ops plane alone.
