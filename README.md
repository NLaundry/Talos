# TALOS

Named after the ancient greek mythological character.
A bronze automaton who protected Crete from pirates and invaders.

Bronze Automaton, harness for a giant deep neural network, same diff.

## Build and check

Requires: rustup, cargo, `just` (one-line install), jq.

    just --list   # show all commands
    just ci       # everything CI runs

Individual gates: `just check-pin`, `just check-workspace`, `just check-lints`,
`just fmt-check`, `just clippy`, `just test`, `just test-lints`.

Architecture is governed by the spec tree under `specbase/specs/`
(hexagonal core, pinned Rust toolchain, dylint lint harness, task runner).
