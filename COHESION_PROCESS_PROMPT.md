# Repository Cohesion Process — Executable Engineering Prompt

## Mission

Perform a repository-wide cohesion audit and correction pass for **Create: Bureaucracy (Minecraft 1.20.1 Forge)**. The goal is not to make every planned feature magically complete. The goal is to make every repository layer agree about what exists, what is canonical, what is generated, what is merely planned, and what has actually been verified.

Treat this as a systems-integration review. A feature is not coherent merely because one source file exists. Trace each feature through its specification, implementation, data, generated artifacts, localization, quest progression, documentation, validation, and release packaging.

## Mandatory source-of-truth hierarchy

Resolve conflicts in this order; never silently weaken a higher-level rule:

1. **Platform/API boundary and immutable syntax reference:** Minecraft 1.20.1 Forge and `kubejs/server_scripts/00_syntax_reference.js`. Never invent APIs, IDs, events, or NBT structures.
2. **`_RULES.md`:** normative gameplay, performance, safety, chapter, blueprint, and architecture constraints.
3. **`MASTER_SPEC_V1.md`:** implementation requirements, subordinate to `_RULES.md` where they conflict. Record every conflict and the chosen authority.
4. **Canonical data sources:** `config/bureaucracy/recipes_manifest.json` for custom Create processing recipes; `config/bureaucracy/Quests.md` for quest definitions; `kubejs/startup_scripts/01_custom_items.js` for custom item registration.
5. **Implementation and generated outputs:** KubeJS consumers, Rust compilers/auditors, FTB Quests SNBT/localization, structural NBT templates and their generated manifest. Generated files must be reproducible from their canonical inputs.
6. **Current project status:** `COHESION_MATRIX.md` and the current summary at the top of `WIP.md`.
7. **Human-facing overview:** `README.md`.
8. **Historical record:** `_AI_SYNC.md`. Treat dated entries as history, not as current status unless the top summary explicitly says otherwise.

Do not change a higher-level source merely to make a lower-level file pass. If two normative sources conflict, preserve the stricter/safety-preserving rule, document the decision in the cohesion report, and update lower-level descriptions.

## Required status vocabulary

Every significant feature must be classified exactly as one of:

- **Implemented + statically verified:** implementation and deterministic static checks exist and pass.
- **Implemented, runtime validation pending:** source/config exists, but the exact Forge/mod runtime has not confirmed behavior.
- **Partially implemented:** only a subset of the specified behavior exists.
- **Not implemented:** no implementation exists.
- **Blocked by missing evidence/environment:** cannot be truthfully completed without installed mod JARs, verified project IDs, exact mod APIs, or a running Forge instance.
- **Intentionally excluded:** prohibited by a higher-priority project rule; state the rule.

Never equate generated files, a passing compiler, or CI success with Minecraft runtime correctness. Never call the pack release-ready while any required runtime acceptance remains open.

## Audit procedure

### A. Inventory and dependency graph

1. Enumerate every tracked file and classify it: normative spec, canonical data, runtime code, generated artifact, documentation, tooling, CI, packaging, optional infrastructure, or asset.
2. Build a dependency graph from specification -> canonical source -> implementation/compiler -> generated artifact -> localization/UI -> quests/rewards -> docs -> audit/CI -> release.
3. Identify orphaned files, duplicate authorities, dead code, stale paths, stale comments/TODOs, duplicate implementations, and files changed without their dependent layers being updated.
4. Check all README/WIP/AI Sync statements that imply implementation or completion against actual source and current validation evidence.

### B. Gameplay and data traceability

Audit Chapters 1–9, Governance & Recovery, and all seven corporate rungs.

For each feature, trace:
- requirement and chapter ownership;
- recipe/item/event implementation;
- manifest registration or chapter gate ownership;
- item registry and localization;
- tooltips/player guidance where required;
- canonical quest tasks, dependencies, rewards, repeatability and commands;
- generated FTB Quests chapter/group/localization;
- tests/static checks;
- runtime acceptance and documented residuals.

Specific checks:
- No duplicate custom Create processing recipe ownership between the manifest loader and chapter scripts.
- Every manifest recipe has a supported machine, valid chapter, non-empty inputs/outputs, valid counts/namespaces, and valid sequence metadata where required.
- Every referenced `kubejs:` item is registered. Every registered custom item has a language key and required tooltip coverage.
- Catalyst items are returned where specified and every required promotion/permit has its repeatable paper recovery path gated behind the awarding quest.
- Quest slugs, task/reward/command IDs, chapter IDs, dependencies, item namespaces, counts, repeatability, groups and localization are coherent.
- Generated quest SNBT must match canonical quest counts per chapter; generated quest title keys must correspond to current FNV IDs. Remove obsolete localization entries for retired quest IDs unless a canonical source still owns them.
- FTB Chunks commands, recipe serializers, event signatures and mod-specific item IDs remain runtime-pending until validated against the exact installed mod build.
- Do not add extra pathfinding NPCs or script Villager Workers' native Battery Mode.
- Do not add a global item-despawn sweeper. Respect the explicit allowlist-only trash safety rule.
- Smart Halt presence in a template is not proof of working filters, thresholds, wiring or physics.
- A structural NBT template is not a functioning Create contraption.
- Check the chapter arc against `_RULES.md`; explicitly track missing ore depletion, agriculture, cakes/books, digital storage, multi-train scheduling, large-scale deployment, and monument physics if they are not implemented.

### C. Documentation coherence

1. `README.md` must describe actual current behavior, identify design intent separately from implementation, and never overstate validation.
2. `WIP.md` must distinguish completed source work from pending runtime tests. Historical checklist entries may remain, but stale paths, obsolete counts, contradictory checkboxes, and false current-status claims must be corrected or explicitly marked historical.
3. `_AI_SYNC.md` is chronological. Add a current top summary and label older entries historical; do not rewrite history to imply old claims are current.
4. `MASTER_SPEC_V1.md` remains normative. Do not edit its requirements just to match incomplete code.
5. `_RULES.md` remains normative. Record any conflict with the master spec, and do not violate its safety constraints.
6. Keep one current feature-status matrix and one audit report. Cross-link them from README/WIP so the next contributor can identify canonical owners and gaps quickly.

### D. Tooling and release coherence

1. Ensure the Rust Meta-Chain runs compiler and audit in a deterministic order and does not claim a check it does not perform.
2. Ensure CI runs when any file affecting the audit changes, including specs, docs, canonical data, KubeJS, generated quest data, schematics, tooling and workflows.
3. Ensure the local PowerShell runner and CI workflow perform equivalent required checks; optional local tools may be clearly marked as skipped.
4. Ensure release packaging includes the generated assets it claims to include. Do not fabricate mod lockfiles, CurseForge project/file IDs, Modrinth records, or installed-mod inventories.
5. Keep optional infrastructure and experimental native tooling clearly separated from mandatory gameplay runtime.

### E. Correction policy

- Fix all objective contradictions, missing localization, stale generated metadata, orphaned references, and incomplete static checks that can be fixed without guessing.
- Add deterministic tests/audits for recurring cross-file failure modes.
- Keep the manifest and Markdown quest source canonical; regenerate dependent files through the compiler rather than hand-editing generated output.
- Do not introduce unsupported KubeJS/Forge/Create/FTB APIs. If the exact API cannot be proven from local syntax references or installed-version evidence, leave the feature blocked and document the exact validation needed.
- Do not change balance/costs, quest design, or intended mechanics merely to make checks pass.
- Update README, WIP, AI Sync, cohesion matrix and audit report in the same pass as implementation changes.
- Preserve TODO resume markers on active gameplay KubeJS files; the immutable syntax reference is exempt.

### F. Validation and completion gate

Run, in order:
1. Run the runtime-evidence tool checks with Python 3.11+: `python -m py_compile tools/runtime_inventory.py tools/test_runtime_inventory.py` and `python -m unittest discover -s tools -p "test_*.py" -v`. On Windows, `tools/run_python_tests.ps1` resolves `py -3` first; `tools/audit_all.ps1` invokes that shared runner. These tests use synthetic JARs/logs and do not claim a real game launch.
2. Run non-mutating formatting checks for all Rust crates:
   - `cargo fmt --manifest-path tools/meta_chain/Cargo.toml -- --check`
   - `cargo fmt --manifest-path tools/validator/Cargo.toml -- --check`
   - `cargo fmt --manifest-path tools/native_kernel/Cargo.toml -- --check`
3. Run Clippy with warnings denied for all Rust crates:
   - `cargo clippy --manifest-path tools/meta_chain/Cargo.toml --all-targets -- -D warnings`
   - `cargo clippy --manifest-path tools/validator/Cargo.toml --all-targets -- -D warnings`
   - `cargo clippy --manifest-path tools/native_kernel/Cargo.toml --all-targets -- -D warnings`
4. Run tests for all three Rust crates with their explicit manifests:
   - `cargo test --manifest-path tools/meta_chain/Cargo.toml`
   - `cargo test --manifest-path tools/validator/Cargo.toml`
   - `cargo test --manifest-path tools/native_kernel/Cargo.toml`
5. `cargo run --release --manifest-path tools/meta_chain/Cargo.toml -- --audit` (read-only).
6. `cargo run --manifest-path tools/validator/Cargo.toml`.
7. `npx --yes @biomejs/biome@2.6.10 check kubejs/ config/` (match the pinned CI version).
8. `taplo check`.
9. Release staging only when a real installed mods directory containing at least one JAR is supplied. The release command must fail closed for a missing or empty mods directory; CI must skip staging and artifact upload when no installed mod JARs are available. Test both rejection paths. When a real directory is supplied, inspect generated outputs and package metadata.
10. In-game Forge acceptance is a separate gate and must remain marked pending until actually performed.

Do not report completion while any deterministic static check fails. Do not claim runtime validation without a real Minecraft 1.20.1 Forge instance and the exact mod versions. Record exact commit, workflow run, job results, and any environment blockers.

## Required deliverables

- `COHESION_PROCESS_PROMPT.md`: this reusable prompt, maintained as the procedure for future repo-wide cohesion passes.
- `COHESION_MATRIX.md`: current feature-by-feature status and canonical file ownership.
- `COHESION_AUDIT_REPORT.md`: findings, severity, corrections, validation evidence, unresolved gaps and decisions.
- Code/data/docs/tests/CI changes needed to make the repository internally coherent.
- A concise final summary that distinguishes corrected cohesion defects from outstanding gameplay/runtime implementation.

## Final acceptance question

For every significant feature, can a new contributor answer without guessing:
1. What is the requirement?
2. Which file is canonical?
3. Where is it implemented?
4. Which files are generated from it?
5. Where is it localized/documented?
6. What static test proves internal consistency?
7. What runtime test remains?
8. What is deliberately not implemented, and why?

If any answer is unclear or contradictory, the cohesion pass is not complete.
