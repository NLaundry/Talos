# Vendored copy of Trail of Bits `dylint_linting` (rev d090163, 2026-08-15)

Talos pins this locally because two upstream drifts hit us during the
foundations change:

1. crates.io `dylint_linting` 6.0.4 predates rustc's 2026-03 internal API
   changes (`Session::parse_sess` -> `psess`, `early_error` move). Upstream
   master carries gates for those; the published crate does not.
2. Nightlies after ~2026-08-10 renamed `LintStore::register_late_pass` ->
   `register_late_lint_pass` (and the early/pre-expansion siblings), breaking
   even upstream master's macro.

Local patches applied to `src/lib.rs`:
- the three `register_*_pass` identifiers renamed to their `*_lint_pass`
  forms inside the registration macros

Everything else is byte-for-byte from rev d090163. When upstream publishes a
release carrying both fixes, delete this vendor directory and depend on the
published version again.
