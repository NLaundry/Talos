# Proposal: Lint Budget

## Why

AI-written (and human-written) Rust obeys mechanical gates far better than prose
conventions: every rule expressible as a failing build is a rule that gets
followed. The structural layer of this repo is specced, but no code-writing
practices exist yet — so each new crate starts from default strictness. A
tiered lint wall defined once at the workspace root makes strictness the
default path and is pure configuration, which is why it leads the
`talos-code-practices` stack.

## What Changes

- Add `[workspace.lints]` to the root `Cargo.toml`. Each workspace member opts in with `[lints] workspace = true`. The root policy defines three tiers:
  - Tier 1 (deny): panic-route lints — `unwrap_used`, `expect_used`, `panic`,
    `todo`, `unimplemented`, `indexing_slicing`; suppression hygiene via
    `allow_attributes_without_reason`; plus rustc-level
    `forbid(unsafe_code)` and `warn(missing_docs)`.
  - Tier 2 (warn): the whole `clippy::pedantic` group minus an explicit,
    enumerated set of re-relaxed members (`module_name_repetitions`,
    `must_use_candidate`, `missing_panics_doc`).
  - Tier 3 (accrue): targeted restrictions (`print_stdout`, `print_stderr`,
    `dbg_macro`, `as_conversions`, `rc_buffer`, `str_to_string`) adopted
    per-crate with justification over time.
- Define the sanctioned escape-hatch pattern: `#![cfg_attr(test, allow(...))]`
  blanket exemption for test code; elsewhere `#[allow(...)]` with a written
  justification.
- Add a canonical `check` recipe that runs clippy with `-D warnings`. Make the
  `ci` recipe use `check`. Keep `clippy` as a compatibility alias.
- Explicit non-goals recorded in the spec text: nursery group wholesale,
  noise lints (`min_ident_chars`, `absolute_paths`, `question_mark_used`).
- No breaking changes: current crates are near-empty skeletons; the wall
  lands before significant code exists.

## Planes

### Behavioral truth

- None. This change adds no user-visible capability.

### Architectural truth

- None. The dylint lint infrastructure remains owned by
  `ops.native-lints`; this change creates no package or boundary truths.

### Code-quality

- `code-quality.lint-budget`: the tiered lint policy — what must be denied,
  what must warn, how exemptions are granted, and that the workspace-level
  config is the single inheritance point for all members. (new)

## Enforcement intent

| Covered truth | Planned type | Planned source | Intended proof |
|---|---|---|---|
| Every member inherits the root lint policy | `static-analysis` | `tools/check-workspace` | Audit fails when a member omits `[lints] workspace = true` or restates the policy |
| Tier 1 panic-route lints denied at workspace level | `lint` | `Cargo.toml` (`[workspace.lints]`) | Clippy run over the workspace fails on `unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!`/slice-index panics outside exempted scopes |
| Rustc-level floors (`forbid(unsafe_code)`, `missing_docs`) | `lint` | `Cargo.toml` (`[workspace.lints]`) | Build fails on unsafe blocks or undocumented public items in member crates |
| Pedantic group active with only enumerated relaxations | `lint` + `review` | `Cargo.toml` + `code-quality` review lens | Config shows `pedantic` enabled; review confirms allow-list matches the spec enumeration |
| Violations fail the build (gate wired) | `command` | `justfile` check recipe | Running the check command exits nonzero when a seeded violation exists |
| Rustdoc links resolve | `lint` | `Cargo.toml` (`[workspace.lints]`) | Build fails on broken intra-doc links in public docs |
| Lint advice matches pinned toolchain floor | `review` | `code-quality` review lens | Clippy msrv equals the pinned toolchain version |
| Exemptions follow the sanctioned pattern | `lint` | `Cargo.toml` (`[workspace.lints]`) via `allow_attributes_without_reason` | Build fails on any non-test `#[allow]` lacking a reason attribute |

## Impact

- `Cargo.toml`: gains `[workspace.lints]` (rust + clippy sections).
- Member crates (`crates/*`, `lints/talos-*`): add
  `[lints] workspace = true`; may need small fixes if skeleton code violates
  Tier 1.
- `justfile`: gains the `check` recipe; `ci` uses it, and `clippy` remains an
  alias.
- `tools/check-workspace`: rejects a missing inheritance marker or a member
  lint-policy override.
- No new dependencies; no API changes; no runtime behavior changes.
