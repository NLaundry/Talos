---
id: ops.task-runner
---

## Purpose

The repo exposes every operational command through one committed task runner,
so developers and CI invoke identical verbs and no gate is forgotten.

## ADDED Requirements

### Requirement: Committed justfile
**ID:** `justfile-committed`
The project SHALL expose its operational commands through a committed `justfile` at the repository root, including a `ci` recipe that runs every owned gate (check-pin, check-workspace, check-lints) plus format, clippy, and tests.

#### Scenario: Just list shows ci
**ID:** `just-list`
- **WHEN** a contributor runs `just --list` from a fresh clone
- **THEN** the output includes the `ci` recipe alongside the individual gates

### Requirement: Recipes without logic
**ID:** `recipes-without-logic`
Recipe bodies SHALL only invoke project-owned tools, cargo, or other recipes; assertions and conditional logic SHALL live in the tools a spec binding points at, never inline in the justfile.

#### Scenario: Logic smuggled into a recipe
**ID:** `logic-smuggled`
- **WHEN** a recipe body contains an inline assertion or branch instead of a tool invocation
- **THEN** conformance enforcement reports the offending recipe
