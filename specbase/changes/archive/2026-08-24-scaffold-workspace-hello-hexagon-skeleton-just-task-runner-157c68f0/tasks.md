## 1. Truth implementation

- [x] 1.1 Implement the ops.task-runner truth: committed `justfile` with thin verb recipes and a `ci` recipe running all gates

## 2. Evidence delivery: tools/check-justfile (binding justfile-conformance)

- [x] 2.1 Implement source tools/check-justfile through its native harness
- [x] 2.2 Link binding justfile-conformance in enforcement.yaml with type, requirement covers, and source
- [x] 2.3 Execute source tools/check-justfile through the project-native harness
- [x] 2.4 Record the command/procedure and result in change progress

## 3. Cleanup

- [x] 3.1 No retired sources; nothing to remove

## Evidence log

| Command | Result |
|---|---|
| `tools/check-justfile` | OK — committed justfile, recipes without logic, ci runs all gates |
| Negative probe: recipe with inline `if ... then ... fi` | check-justfile FAILS naming recipe 'smug' and line |
| `just ci` | full pipeline green: pin → workspace → lints → fmt-check → clippy → test → test-lints |
