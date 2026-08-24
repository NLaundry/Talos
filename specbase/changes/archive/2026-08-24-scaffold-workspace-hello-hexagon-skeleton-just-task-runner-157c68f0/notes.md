Decided during foundations exploration, deferred from that change to keep it at four spec pairs.

Scope:
- Single Cargo workspace at repo root; role manifest in root Cargo.toml ([workspace.metadata.talos]) designating core crates
- crates/talos-core (zero deps beyond std) + one adapter-designated crate so ring enforcement is non-vacuous (architecture.foundational-workspace#non-vacuous-ring)
- rust-toolchain.toml pin governing product code AND lint crates (ops.toolchain-rust, ops.native-lints)
- lints/talos-ring + lints/talos-purity dylint libraries with ui_test fixtures (violating + clean mini-crates); declared via workspace.metadata.dylint.libraries so cargo dylint --all just works
- tools/check-pin, tools/check-workspace, tools/check-lints conformance commands
- justfile as thin front door: verbs only, no logic; all assertions live in tools/ and lints/. CI runs the same recipes developers run locally (just ci). Task runner is ops truth - capture ops.task-runner spec pair when this lands.

Enforcement bindings these sources satisfy live in the foundations change (specs/architecture/hexagonal-core, specs/architecture/foundational-workspace, specs/ops/toolchain-rust, specs/ops/native-lints).
