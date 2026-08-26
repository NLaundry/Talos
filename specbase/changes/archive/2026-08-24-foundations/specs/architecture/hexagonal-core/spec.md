---
id: architecture.hexagonal-core
---

## Purpose

Talos keeps its harness logic in a core that owns every port it consumes, so
outer rings stay replaceable details and core behavior stays deterministic and
replayable.

## ADDED Requirements

### Requirement: Inward dependency direction
**ID:** `inward-deps`
Core SHALL depend only on itself and its own definitions. No core code SHALL depend on an adapter, a frontend, or any outer ring.

#### Scenario: Adapter dependency rejected
**ID:** `adapter-dep-rejected`
- **WHEN** a core crate declares a dependency on an adapter crate
- **THEN** architectural enforcement fails the build

#### Scenario: Frontend builds without UI
**ID:** `frontend-without-ui`
- **WHEN** the workspace graph is resolved with all frontend crates excluded
- **THEN** core and its tests still compile

### Requirement: Ports owned by core
**ID:** `ports-owned-by-core`
Every port that core consumes SHALL be defined by core. Adapters SHALL implement ports defined in core and SHALL NOT define interfaces core depends on.

#### Scenario: Core consumes foreign interface
**ID:** `foreign-interface`
- **WHEN** core references a trait or interface defined outside core
- **THEN** architectural enforcement reports the violation

### Requirement: No ambient effects in core
**ID:** `no-ambient-effects`
Core SHALL perform no ambient I/O. Reading the clock, randomness, the filesystem, the network, environment variables, or spawning processes SHALL enter core only through injected ports.

#### Scenario: Ambient clock rejected
**ID:** `ambient-clock`
- **WHEN** core code reads ambient time directly instead of through an injected clock port
- **THEN** architectural enforcement reports the violation

#### Scenario: Deterministic replay of a recorded run
**ID:** `deterministic-replay`
- **WHEN** a recorded run is replayed against fixed port implementations (fake clock, scripted provider)
- **THEN** the run reproduces the same observable sequence of core decisions
