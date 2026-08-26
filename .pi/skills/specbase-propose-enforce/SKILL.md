---
name: specbase-propose-enforce
description: Complete enforcement for a proposed feature: fill enforcement.yaml, the Enforcement intent and design sections, and the evidence tasks. Run AFTER explore-enforce, on the same change.
allowed-tools: Bash(specbase:*)
license: MIT
compatibility: Requires specbase CLI.
metadata:
  author: specbase
  version: "1.0"
  generatedBy: "1.6.0"
---

Complete enforcement for a feature that is already proposed.

This is the **second phase** of the two-phase proposal workflow. The feature pass
(`/spcb-propose`) wrote the proposal, the spec deltas, and the design, and left
the enforcement/testing sections as TO-BE-FILLED with no `enforcement.yaml`.
`/spcb-explore-enforce` has already explored how each requirement is verified.
This step turns that strategy into the governed artifacts, on the SAME change.

**What to fill:**

- **`enforcement.yaml`** beside every governed spec delta: a `bindings` map
  keyed by stable binding ID; each value is exactly `type`, `covers`, and
  `source`. `covers` names requirement IDs only (scenarios inherit). Choose
  `type` from the resolved roster (`test`, `lint`, `static-analysis`,
  `command`, `review`, `manual`); `source` is a project-relative file or
  a configured lens. Bind at the requirement level, not per scenario.
- **The proposal's `Enforcement intent`** table: covered truth | planned type |
  planned source | intended proof.
- **The design's `Enforcement design`** source contracts: assertions or
  observations, fixtures and harness, failure signal, known boundary.
- **`tasks.md` evidence-delivery steps**: say "Implement each source through
  its native harness, link it, execute it, record the result."

**You MAY emit `MODIFIED` deltas** into the existing spec or design when
`explore-enforce` flagged a requirement too vague to observe or a design too
coupled to test. Restate that requirement so a check can fail it. Such revisions
SHALL be limited to what verifiability requires and SHALL NOT broaden the
feature's scope.

**Store selection:** If the user names a store (a store is a standalone Specbase repo registered on this machine) or the work lives in one, run `specbase store list --json` to discover registered store ids, then pass `--store <id>` on the commands that read or write specs and changes (`new change`, `status`, `instructions`, `list`, `show`, `validate`, `archive`, `doctor`, `context`, `ideas add`, `ideas list`, `ideas show`, `ideas delete`, `stack create`, `stack list`, `stack show`, `stack validate`). Other commands do not take the flag. Hints printed by commands already carry the flag; keep it on follow-ups. Without a store, commands act on the nearest local `specbase/` root.

## Governed spec model

This project uses the governed spec model (6 permanent truth planes with paired enforcement). Do NOT assume the flat `specs/<capability>/spec.md` layout.

**Confirm the model from the CLI, do not guess:**
- Run `specbase status --change "<name>" --json` and read `specModel`.
- The governed model reports `specModel.kind == "governed"` with
  `planes: [behavior, architecture, ops, code-quality, design-system, agents]` and `pairedEnforcement: true`.
- If `specModel.kind` is `legacy` (or absent), follow the flat-spec guidance
  above unchanged.

**Under the governed model, derive concrete paths from CLI output** (`status`
`artifactPaths` and `specbase instructions <artifact> --change ... --json`),
never hardcode them. Durable truth lives in the declared planes:
- behavior: User/client-visible outcomes that must remain true (enforcement: tests / property tests) → `specs/behavior/<locator>/{spec.md,enforcement.yaml}`
- architecture: Package responsibilities, boundaries, and structural invariants (enforcement: lint / static-analysis / conformance) → `specs/architecture/<locator>/{spec.md,enforcement.yaml}`
- ops: What we use and how it runs: packages, dev env, IaC, deployment (enforcement: lockfile audit / plan validate / drift detect) → `specs/ops/<locator>/{spec.md,enforcement.yaml}`
- code-quality: What good code looks like: smells, qualities, and rules (enforcement: smell-lint + review) → `specs/code-quality/<locator>/{spec.md,enforcement.yaml}`
- design-system: The product's expressed identity: visual design tokens (color, type, spacing, radius, motion), design principles, and the voice/tone of user-facing copy. Governs HOW outcomes are presented, orthogonal to behavior (WHAT they do). Token truths DESCRIBE the token artifact (tailwind.config / tokens.json), which stays the runtime source of truth, and bind lint/contrast/a11y checks against it; principle and voice truths bind the design review lens for the judgment a linter cannot make. (enforcement: token-lint / contrast + a11y checks + design review) → `specs/design-system/<locator>/{spec.md,enforcement.yaml}`
- agents: The repo's own agentic instruments: review panel, repo-specific skills, subagents, and hooks it builds. Members are instruments the repo owns, NOT behavioral guardrails on agents (those ride on the plane whose subject they constrain). Each spec DESCRIBES an agent-operational artifact (config.yaml, DEFAULT_LENSES, a SKILL.md, a hook) and its enforcement binds a conformance/drift check to that artifact. (enforcement: instrument conforms to its spec (config / lens / frontmatter / hook checks)) → `specs/agents/<locator>/{spec.md,enforcement.yaml}`

Every governed `spec.md` is PAIRED with an `enforcement.yaml`. Its binding values contain exactly `type`, requirement-level `covers`, and one `source`; the binding map key is its stable identity. Scenarios inherit coverage from their requirement. The resolved enforcement types are:
- test: Executable tests run by the project native test harness. (strength: automated; source: file)
- lint: Static lint rules run by the project native lint harness. (strength: automated; source: file)
- static-analysis: Deterministic structural analysis run by project tooling. (strength: automated; source: file)
- command: A project-owned executable conformance source. (strength: automated; source: file)
- review: Judgment performed through a configured review lens. (strength: review; source: lens)
- manual: A project-owned manual verification procedure. (strength: manual; source: file)

Stable identity is
scoped narrowly: the frontmatter `id` (e.g. `behavior.<locator>`) is the only project-unique governed ID; requirement, scenario, and binding `**ID:**` slugs are unique only within their pair, and stay fixed when titles or locators move.

**Plane classification:** match each proposed claim to the plane whose declared
purpose best fits the claim's nature. The shipped defaults are behavior, architecture, ops, code-quality, design-system, agents; a single initiative may touch several planes — list one spec per plane touched, never mix planes in one spec.

**Structure conventions (governed):**
- Locators may nest to arbitrary safe depth (e.g. `behavior/platforms/desktop`);
  JSON reports normalized slash-separated locators, filesystem access is native.
- A directory that only GROUPS child pairs is a **namespace** and needs no pair of
  its own. Only a directory that contains `spec.md` must also contain
  `enforcement.yaml`; ancestry provides navigation, never inherited requirements.
- A change stores its `spec.md` and `enforcement.yaml` deltas under the SAME
  plane-qualified locator as the target current pair, so both members move together.

**Agents plane (this project declares it):** its members are the repo's OWN
agentic instruments (review panel, repo-specific skills, subagents, hooks), NOT
guardrails on agent behavior — those ride on the plane whose subject they
constrain. Each agents `spec.md` **describes** an agent-operational artifact
(`config.yaml`, the lens set, a `SKILL.md`, a hook) and its `enforcement.yaml`
binds a **conformance/drift source** to that artifact using a type from the
resolved project roster — no agents-only type, and the spec never generates the
artifact (the runtime keeps the artifact as its source of truth). `specbase
init` may PLANT baseline agents specs (`agents/spec-driven`, `agents/review-panel`)
directly as scaffolding — the one exception to the proposal→spec→archive flow;
edit a planted baseline through a change, never by re-running init.

### Authoring rules (governed)

These rules travel with this skill; apply them whenever you place or write a
governed pair. They are the current text of this project's clean manifestos.

**Placement - where a pair belongs:**

Placing a governed pair in the spec tree:

- Treat planes as peers, never as layers. Each plane answers to a different
  actor, on its own clock.
- Apply the actor test: put two requirements in the same plane only if the same
  actor would demand their revision. When the plane is ambiguous, ask who shows
  up angry when the requirement breaks.
- Give every fact exactly one home locator. Let other planes reference it by
  locator; never let them restate it.
- Expect co-change: one feature may legitimately land deltas in several planes.
- Forbid coupled change: editing one plane's text must never force an edit to
  another's.
- Apply the swap test: swapping a vendor, a CI system, or a runtime pin must
  touch ops specs only.
- Treat depth as volatility. A leaf refines its ancestors; a parent never
  depends on a leaf.
- Let ripple flow leafward. A parent edit may ripple to its leaves; a leaf edit
  must never force an ancestor edit.
- Keep every node open-closed. Adding a leaf must touch nothing above it. A
  parent that lists its children has a reverse dependency.
- Inherit nothing. Ancestry provides navigation only; parent and leaf bind
  independently, and a conflict between them is a defect, not a precedence
  question.
- Place each requirement at the depth that matches how far you intend its
  changes to ripple.
- Hoist on duplication. Promote a requirement to the parent only when two or
  more siblings would otherwise duplicate it. Leave specifics at the leaf.
- Quantify to place. "Every X SHALL…" is a parent claim; enforce it by one
  conformance test over the registry, not by per-child assertions.
- Grant no leaf exemptions. If one leaf cannot satisfy a parent invariant,
  narrow the parent; never special-case the leaf.
- Earn parents. Default an intermediate directory to a pure namespace with no
  `spec.md`, and create the pair only when siblings actually share invariants.
- Earn depth. Flatten an intermediate node that has no pair and no plausible
  one.

Reject these placement smells: leaked fact, restated truth across planes, churny
parent, enumerating parent, speculative parent, leaf exemption.

**Writing - what one pair says:**

Writing one governed spec pair (`spec.md` + `enforcement.yaml`):

- State only current, verifiable truth. Write WHAT the system promises, never
  HOW the code delivers it. Delete mechanism narration.
- Give every candidate requirement a verdict: keep durable truth, promote a real
  structural invariant to the architecture plane, demote code narration to
  design docs, drop what is superseded.
- Make one claim per requirement. Split a compound requirement.
- Use SHALL, name the actor, and state an observable outcome in active voice.
- Write every claim so a check could fail it. If no check can fail the claim,
  rewrite it or demote it.
- Put a universal claim ("every command SHALL…") at a parent locator.
- Write scenarios as examples, not enumeration. The requirement owns the claim;
  cover the representative case, the edge case, and the risky case.
- Keep foreign facts out. Name the role ("the telemetry backend"), never the
  vendor another plane owns.
- Reference a foreign truth by its locator and never restate its content. A
  restated truth is a future lie.
- Bind checks at the requirement level, not per scenario.
- Prefer the highest-leverage check. One fitness function or property test beats
  many example tests.
- Select a type from the resolved project roster and keep each binding to exactly
  `type`, requirement-level `covers`, and one `source`.
- Keep source behavior, harness details, failure signals, and known boundaries in
  planning artifacts and the source itself.
- Report structural linkage, native-harness execution, and semantic
  correspondence separately.
- Never write a test to inflate coverage. `degraded` is a fact, not a failure.

Reject these writing smells: mechanism narration, untestable claim, compound
claim, enumerated scenarios, foreign fact, restated truth, hollow binding,
per-scenario binding.

## Enforcement quality stance

Coverage is a mirror, not a target. A passing check proves it ran, not that it verifies the claim. Prefer the highest-leverage check; use review/manual strength openly rather than faking automation; never write a hollow test to inflate coverage. `degraded` is a legitimate, visible state.
