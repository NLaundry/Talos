## Why

The enforcement sources delivered by `foundations` need a single, discoverable front door. Developers and CI must invoke the same verbs, or local and CI truth drift. The task-runner decision (`just`) was made during foundations exploration and deliberately deferred to this change.

## What Changes

- Add a committed `justfile` exposing thin verb recipes (check, lint, fmt, test, ci) that wrap the project-owned conformance commands and standard cargo invocations.
- Recipes contain no logic; all assertions stay in `tools/check-*` and the dylint lint libraries.
- CI symmetry: `just ci` runs exactly what CI runs.
- README gains a build/run section pointing at `just --list`.
- Establish `ops.task-runner` as permanent ops truth so the convention survives tooling turnover.

## Planes

### Behavioral truth

- None. No user- or client-visible behavior changes.

### Architectural truth

- None. Workspace structure is already governed by `architecture.foundational-workspace`.

### Ops

- `ops.task-runner`: justfile as the committed task runner; recipes are thin wrappers with no logic (new)

## Enforcement intent

| Covered truth | Planned type | Planned source | Intended proof |
|---|---|---|---|
| `justfile-committed`, `recipes-without-logic` | `command` | `tools/check-justfile` | conformance command asserts a committed justfile exists, every declared recipe body only invokes project tools/cargo/other recipes (no inline assertions), and `just ci` exists |

## Impact

- New files: `justfile`, `tools/check-justfile`.
- README.md gains a usage section.
- No product code changes.
