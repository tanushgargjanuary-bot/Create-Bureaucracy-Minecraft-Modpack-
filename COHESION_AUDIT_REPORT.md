# Latest repository status update — 2026-12-13

**Checked upstream main:** `25c452cec216a59c33f1526ffbed8f4f681b8dda`. PR #5 added agent/repository standards; PRs #6–#9 updated GitHub Actions dependencies. The repository was rechecked after those merges.

## Current findings

- **Latest observed Full Static Audit:** run [48853807274](https://github.com/tanushgargjanuary-bot/Create-Bureaucracy-Minecraft-Modpack-/actions/runs/48853807274) failed at Meta-Chain audit because README did not include the implemented 60-minute Civic Edicts description. The documentation correction is included in the handoff refresh branch; verify the resulting PR CI before merging.
- **Latest observed Security and Code Review:** run [48853807130](https://github.com/tanushgargjanuary-bot/Create-Bureaucracy-Minecraft-Modpack-/actions/runs/48853807130) failed because Semgrep reported two blocking findings. CodeQL Actions, Rust, Python and JavaScript/TypeScript scans passed. The SARIF artifact was inspected: both findings were missing `cooldown` blocks in `.github/dependabot.yml`, one for pip and one for GitHub Actions. This branch adds `cooldown.default-days: 7` to both ecosystems; PR #10 CI is the verification gate.
- **Build Bureaucracy Sync EXE:** run [48853807396](https://github.com/tanushgargjanuary-bot/Create-Bureaucracy-Minecraft-Modpack-/actions/runs/48853807396) passed.
- **Repository contents:** 143 tracked paths at the audit snapshot; no tracked `mods/` directory or JAR files; no complete verified mod-version lockfile or CurseForge project/file ID manifest.
- **Quests:** 227 canonical quest definitions and generated FTB Quests SNBT are present. No clean Forge client/server launch, FTB Quests Edit Mode, chapter visibility, rewards, progression or save migration has been verified.
- **Recipes:** 65 manifest entries are source/static audited; exact installed Create/KubeJS reload and machine outputs remain runtime-pending.
- **Visuals:** no committed item texture PNGs; the tracked resource pack currently contains only `pack.mcmeta`; KubeJS assets contain localization; FancyMenu has a text layout file whose syntax/rendering remains runtime-pending. A custom icon generator exists, but its output must be generated, packaged and visually inspected.
- **Packaging:** release staging requires a real non-empty installed mod JAR directory and refuses to fabricate a complete mod list. CurseForge identifiers remain unverified. The repository alone is not a self-contained playable modpack.

The checklist snapshot remains 280 checked / 82 unchecked / 362 total (77.3%). This is not gameplay, runtime or release completion. Continue from [`AGENT_HANDOFF.md`](AGENT_HANDOFF.md); do not use historical CI results as evidence for the current main head.

---

# Repository Cohesion Audit Report

**Audit procedure:** `COHESION_PROCESS_PROMPT.md`  
**Default branch:** `main`  
**Latest implementation baseline:** `fe20210a251cd0cdfbe2518c3ae48a0af25fef96` (PR #4 merged 2026-12-04). Earlier audit sections below are historical snapshots; see the dated handoff addendum for the latest implementation and check evidence.  
**Historical audit status:** Implementation head `e29da4ba5684640a85276d27e78def7098f890b9` passed all seven PR workflows: Full Static Audit (run `47301860173`), Meta-Chain Rust QA (`47301860097`), Windows Tooling Tests (`47301860175`), Build Bureaucracy Sync EXE (`47301860557`), Native Kernel Release Build (`47301860091`), Meta-Chain Disposable Generation Review (`47301860166`), and Security and Code Review (`47301860120`). Full Static Audit passed Rust formatting/check/Clippy/tests, Meta-Chain audit, offline validator formatting/tests/repository validation, native-kernel formatting/tests/Clippy, Biome 2.6.10 and Taplo. Windows PowerShell 5.1 tests and self-contained EXE build passed; native Linux/Windows x86-64 builds passed; disposable generation and structural quest/schematic audits passed. Semgrep 1.188.0 and CodeQL Actions, JavaScript/TypeScript, and Rust all passed. Release staging/artifact upload was correctly skipped without a verified non-empty installed mod JAR inventory; Forge runtime acceptance remains open. Four post-merge push workflows also passed on the merged baseline: Full Static Audit (run `47306058648`), Meta-Chain Rust QA (`47306058792`), Build Bureaucracy Sync EXE (`47306058606`), and Security and Code Review (`47306060190`).

## Findings from baseline inspection

| ID | Severity | Finding | Correction |
|---|---|---|---|
| C-001 | High | README decision engine said `_AI_SYNC.md` identifies the current chapter, although the file is a chronological history and the project has partial implementation across all nine chapters. | Make WIP/current matrix authoritative for status; mark AI Sync historical. |
| C-002 | Medium | README referred to 3-hour QoL Edicts while implementation, tooltips and project rules specify 72,000 ticks / 60 minutes. | Correct README to 60-minute effects; retain the instant Saturation caveat. |
| C-003 | Medium | Seven corporate custom items were registered but lacked explicit `en_us.json` localization keys. | Add language entries and audit registry-to-language parity. |
| C-004 | Medium | Quest compiler retained old `quest.<legacy-id>.quest_subtitle` entries while regenerating title keys from current FNV slug IDs. Baseline contained orphan legacy subtitle entries. | Filter obsolete quest subtitle keys by current quest IDs during generation; audit title-key parity. |
| C-005 | High | Static audit validated unique SNBT IDs but did not verify per-chapter generated quest counts against canonical Markdown. | Add canonical-to-generated chapter count and group checks. |
| C-006 | Medium | Static audit did not require every registered custom item to have localization and tooltip coverage. | Add explicit language/tooltip parity checks. |
| C-007 | Medium | Manifest audit checked namespaces and catalysts but did not fully validate supported machine types, required fields, counts, or sequenced-assembly step metadata. | Add deterministic manifest schema validation. |
| C-008 | Medium | The audit scanned only selected files for unregistered custom item references and did not enforce single ownership of Create processing registrations. | Scan active KubeJS scripts and require manifest ownership for custom Create processing registrations. |
| C-009 | High | WIP and AI Sync contained older implementation-era progress records that could be mistaken for current status. | Add this current matrix, refresh WIP summary, and label AI Sync history explicitly. |
| C-010 | Medium | The full audit workflow exercised Meta-Chain but did not run the standalone offline validator or the experimental native-kernel tests. | Add validator format/test/run and native-kernel format/test steps to both CI and the local PowerShell audit runner. |
| C-011 | High | Meta-Chain and sync tooling exempted `entity_sweeper.js` from tick-polling checks even though `_RULES.md` prohibits gameplay tick polling and global entity sweeping. | Remove the filename exception from Meta-Chain, the offline validator, and sync integrity checks; reject tick polling in all gameplay scripts. |
| C-012 | Medium | Audit triggers did not cover all packaged/operational source paths, including resource packs and the Windows sync engine; sync executable builds were not run on pull requests. | Expand Full Static Audit triggers and build the sync executable on PRs, publishing only on main pushes. |
| C-013 | High | The zero-custom-pathfinding-NPC rule was documented but not enforced by the static/offline validators. | Add banned pathfinding API patterns to Meta-Chain and offline validator; document the policy in the matrix. |
| C-014 | Medium | WIP described Chapter 1 Create cutting recipe ownership as belonging to `chapter1_2_gates.js`, while processing registrations are canonical in the manifest loader. | Correct WIP ownership: chapter script removes/gates vanilla recipes; manifest + loader own Create processing registrations. |
| C-015 | Medium | README wording implied first-login kit delivery and Villager Workers' food-strike behavior were runtime-confirmed. | Qualify both as source/design behavior awaiting exact Forge and installed-mod validation. |
| C-016 | Medium | WIP's latest-looking CI evidence referred to pre-cohesion runs and a main head that was no longer current. | Label those runs as historical baseline evidence and point to the current cohesion PR checks. |
| C-017 | High | Adding native-kernel tests exposed an unsupported derived `Default` implementation for a struct containing a 60-byte array. | Replace the derive with an explicit zero-initialized `Default` implementation and add a regression test. |
| C-018 | High | Release staging and CI could produce/upload platform layout packages with zero installed mod JARs, making an empty dependency manifest look like a release artifact. | Require an existing installed mods directory with at least one JAR, test missing/empty rejection, and skip CI staging/upload when no JARs are present. |

## Canonical architecture confirmed

- Recipe source: `config/bureaucracy/recipes_manifest.json` (65 entries).
- Quest source: `config/bureaucracy/Quests.md` (227 entries: 198 chapter, 15 Governance/recovery, 14 Corporate).
- Custom item registry: `kubejs/startup_scripts/01_custom_items.js` (25 custom IDs).
- Quest outputs: nine main chapter SNBT files, Governance, Corporate, chapter groups and `en_us.snbt`.
- Schematic generator: nine fixed structural layout templates, not per-manifest functional Create contraptions.
- Static audit/CI: Meta-Chain Rust fmt/Clippy/tests/audit, offline validator fmt/tests/run, native-kernel fmt/tests, Biome and Taplo; runtime checks remain separate.

## Normative decisions

- Do not add a global item-drop sweeper: prohibited by `_RULES.md`.
- Keep chunk-aligned 16x16 / 32x32 schematic footprints: `_RULES.md` overrides conflicting 16x6x10 request.
- Keep the implemented artifact-presence `/bureaucracy_bench verify_all` checks. Defer live structure placement, inventory inspection, and Create-physics validation until the exact installed APIs are confirmed.
- Do not fabricate mod lockfile or CurseForge identifiers.
- Treat 72,000 ticks as the intended one-hour timed effect; Saturation remains instantaneous.

## Additional uploaded-prompt reconciliation

The uploaded v1.0.0 implementation prompt is broader than the current repository baseline. Its unimplemented items and API/evidence blockers are now tracked in `COHESION_MATRIX.md`. In particular:

- The requested global entity sweeper conflicts with `_RULES.md`'s explicit prohibition on gameplay `ServerEvents.tick` polling and global item deletion; it is intentionally excluded.
- Ferium/Modrinth/CurseForge lockfile generation is blocked until actual installed JARs and verified project/file identifiers are available. Do not fabricate mod metadata.
- Distant Horizons, LinearReader compression, EMI hidden-item/info overrides, and promotion celebration feedback remain unimplemented. An optional Java 21 Generational ZGC profile and deterministic 16x16 RGBA procedural item icon generator have been added; both still require target-runtime/hardware validation.
- `/bureaucracy_bench kit`, `pregen`, and operator-only `verify_all` are present. `verify_all` checks item/manifest references and generated quest/schematic artifact presence only; it does not simulate quest progression, place structures, or verify Create physics.
- The current starter kit differs from the uploaded prompt's proposed kit. FTB Chunks setup is separate and still has a runtime TODO; do not change the kit or claim a verified 2x2 claim without testing.
- `adaptive_memory.js` now uses the method-style `OptionInstance()` accessors described by the 1.20.1 implementation spec; its behavior still requires verification on the exact Forge/KubeJS client.

These are scope/status findings, not claims that the features have been completed.

## Corrections and validation

### Corrections committed
- README, WIP, and AI Sync now distinguish current status, historical implementation notes, intended design, source implementation, and runtime acceptance.
- Canonical counts are aligned: 227 quests (198 chapter, 15 Governance/recovery, 14 Corporate) and 65 manifest recipes.
- All 25 custom items have localization and tooltip coverage; active KubeJS references are checked against the registry.
- The quest compiler removes orphaned subtitles for retired quest IDs; generated quest counts, IDs, groups, and title localization are audited against canonical Markdown.
- Manifest validation now checks supported serializers, required fields, item counts/namespaces, catalysts, heated metadata, and sequenced-assembly step semantics.
- Create processing registrations have one owner: the canonical manifest loader. Other active KubeJS scripts may not register custom Create processing recipes.
- Global entity/item sweepers, gameplay tick polling, and custom pathfinding NPC APIs are rejected by the applicable static/offline checks.
- CI triggers cover canonical data, docs/rules, KubeJS, configs, resourcepacks, schematics, Rust crates, sync tooling, and workflow definitions. The Windows sync script is parsed with PowerShell 5.1 on PRs.
- The native kernel's unsupported array `Default` derive was replaced with an explicit implementation and regression test.
- Release staging now fails closed unless an installed mods directory contains at least one JAR; regression tests cover missing and empty directories. CI skips release staging and artifact upload when no installed mod JARs are supplied.

### Current-branch CI evidence
- **Full Static Audit #123** ([run 47069850208](https://github.com/tanushgargjanuary-bot/Create-Bureaucracy-Minecraft-Modpack-/actions/runs/47069850208)) passed on `146ceb9022d133e7fdf60abd8ecffc30bca7feb8`: Rust formatting, Meta-Chain Clippy/tests/audit, offline validator formatting/tests/repository scan, native-kernel formatting/tests, Biome, and Taplo.
- **Meta-Chain QA #120** ([run 47069850218](https://github.com/tanushgargjanuary-bot/Create-Bureaucracy-Minecraft-Modpack-/actions/runs/47069850218)) passed on the same head. Release staging and artifact upload were correctly skipped because no installed `mods/*.jar` directory was supplied.
- **Build Bureaucracy Sync EXE #49** ([run 47069850336](https://github.com/tanushgargjanuary-bot/Create-Bureaucracy-Minecraft-Modpack-/actions/runs/47069850336)) passed on the same head: Windows PowerShell 5.1 parser check and C# launcher build. Publishing was correctly skipped for the pull request.
- These runs verify static/build coherence only. They do not establish Minecraft runtime behavior or release readiness. No distributable modpack was produced.

## Remaining runtime acceptance

- Forge 1.20.1 clean-world recipe reload and KubeJS log review.
- All 65 manifest recipes, sequenced assembly, catalyst retention and Create serializer behavior.
- FTB Quests SNBT parsing, quest dependencies, task/reward consumption, repeatability, command rewards, Group 2 rendering and existing-world migration.
- Villager Workers native food strike/resume behavior.
- FTB Chunks claim, force-load and +8 promotion reward commands.
- Smart Halt 95% stop / 75% resume, Display Link/Board pairing, redstone wiring, Schematicannon printing and belt/chunk-boundary physics.
- FancyMenu v3 client parsing.
- Windows PowerShell 5.1 sync/rollback and executable build/runtime.
- Real mod inventory, Modrinth resolution, CurseForge identifiers and import testing.

Static CI success is not runtime acceptance. Do not tag or describe the project as release-ready while these checks remain open.


## Follow-up implementation batch — 2026-12-03

| ID | Severity | Finding | Correction / remaining acceptance |
|---|---|---|---|
| C-019 | Medium | First-join onboarding was split between `starter_kit.js` and `auto_setup.js`; the requested FTB Quests book and emerald starter items were absent. | Centralize the requested cold-open kit in `auto_setup.js` under `bureaucracy_starter_given`; retain `starter_kit.js` as a non-executing compatibility placeholder. Verify fresh-world delivery and idempotency in Forge. |
| C-020 | Medium | `/bureaucracy_bench verify_all` was absent despite the specification requiring a runtime integrity entry point. | Add operator-only checks for the 21 core custom items, custom item references in the recipe manifest, nine generated schematic NBT files, eleven generated FTB Quests chapter files, and FTB Quests mod presence. This checks artifact presence, not live quest progression or Create physics. |
| C-021 | Medium | Adaptive memory read Minecraft `OptionInstance` options as fields rather than method accessors. | Change to `renderDistance()`, `simulationDistance()`, and `entityDistanceScaling()` accessors. Confirm exact behavior in the installed Forge client. |
| C-022 | High | The uploaded prompt requested a global item/entity sweeper using `ServerEvents.tick`, directly conflicting with `_RULES.md`'s prohibition on gameplay tick polling and global item deletion. | Intentionally do not implement the sweeper; retain Clumps and the narrow allowlist-only disposal design. |

| C-023 | Medium | Registered custom items relied on KubeJS placeholder textures and could render as generic paper-like icons. | Add a deterministic Rust generator for missing 16x16 RGBA icons; preserve existing authored textures and audit generated dimensions. Run the Meta-Chain build and inspect results in the actual client. |
## Code review and audit hardening — 2026-12-03

### Audit-process defects corrected
- **Read-only contract:** Meta-Chain `--audit` previously ran generation stages before checking outputs. The CLI now has explicit `Audit`, `Generate`, and `Release` modes; `--audit` calls only `audit::run()` and rejects combinations with mutating modes. Unit tests cover mode selection and conflict rejection.
- **Formatting integrity:** the Full Static Audit and local PowerShell audit runner previously applied `cargo fmt` before checking formatting, masking formatting drift. Write-mode formatting was removed from audit workflows; formatting checks are now read-only. A one-time formatter run committed rustfmt changes to the Rust crates.
- **Meta-Chain QA:** its separate workflow also had a write-mode formatter and now uses `cargo fmt --check`.
- **Action supply-chain:** Semgrep flagged mutable GitHub Action tags. Third-party `uses:` entries are pinned to immutable commit SHAs across the active workflows; the temporary formatting repair workflow was deleted.
- **Native FFI safety:** `solve_supply_grid` accepted a raw pointer but was exposed as a safe Rust function. It is now `unsafe extern "C"` with an explicit `# Safety` contract; the exported C symbol/ABI remains unchanged. No JNI/gameplay caller exists yet.
- **Save backup publication:** sync backups are written to a temporary ZIP then moved to the final name only after successful compression. An active Java process now triggers a warning because a live world save is not guaranteed to be a consistent point-in-time backup.
- **KubeJS lint:** the two value-returning `forEach` callbacks in `verify_all` were changed to block callbacks, and the unused client tick argument was renamed `_event`.

### Tools used and observed results
- **Rustfmt** — formatting checks are read-only and apply to Meta-Chain, offline validator, and native kernel.
- **Clippy** — runs with `-D warnings` on all three Rust crates; all three passed in Full Static Audit on current head `0c5655e`. The test-module ordering issue was corrected and the raw-pointer FFI signature hardened.
- **Taplo** — TOML validation passed in Full Static Audit on current head `0c5655e`.
- **Semgrep Community Edition 1.188.0** — on `ee5f025`, ran 276 rules across 83 files and reported **0 findings (0 blocking)**; SARIF artifact uploaded successfully. A follow-up review found its exit status was informational by default, so the workflow now uses `--error` and pins `semgrep==1.188.0` to make future findings fail CI.
- **GitHub CodeQL** — configured for GitHub Actions, JavaScript/TypeScript, and Rust. All three analyses completed successfully on current head `0c5655e`; each uploaded SARIF to GitHub. The GitHub Code Scanning alert inventory was not independently queried, so workflow success is not represented as a zero-alert result.
- **PSScriptAnalyzer 1.25.0** — on current validation snapshot, completed with zero errors. After adding a UTF-8 BOM for Windows PowerShell 5.1, the remaining 18 warnings are style/API-design advisories (`Write-Host`, `ShouldProcess`, singular noun naming).
- **Windows PowerShell 5.1 parser and sync EXE build** — passed on current head `0c5655e`; PSScriptAnalyzer is part of that workflow and returned zero errors.
- **Manual source review** — checked manifest registration, first-join delivery, FTB Chunks claim flow, save backups, Meta-Chain audit mode, release staging, and Rust FFI. Forge runtime/recipe acceptance was not available.

### Alibaba Open Code Review
The repository and its delegated-review workflow were inspected. **The `ocr` CLI was not executed**: the available container could not resolve GitHub for a checkout, and the isolated Vercel sandbox route required separate team authorization. Do not interpret this as an OCR review or as evidence that OCR produced no findings. The executed review evidence is from Semgrep, CodeQL, Clippy, Biome, PSScriptAnalyzer, and manual review.

### Residual review findings / acceptance
- The KubeJS 1.20.1 `PlayerKJS.give(ItemStack)` API returns `void`; its documented full-inventory behavior is to drop overflow at the player's feet. The starter-kit code cannot confirm pickup, so fresh-world delivery, missed-dropped-item handling, and persistent-flag behavior still need Forge runtime testing.
- PSScriptAnalyzer's remaining console-output, `ShouldProcess`, and noun-style warnings are not treated as correctness errors. They should be reviewed before turning all warnings into CI failures.
- The save backup is more resistant to interrupted ZIP creation, but running Java can still mutate save files during archive creation. Close Minecraft/server before relying on the archive as a recovery point.
- `--audit` static validation is not a clean Forge launch. Recipe serializer compatibility, FTB Chunks commands, FTB Quests progression, Villager Workers behavior, schematic placement/physics, FancyMenu parsing, and sync rollback remain runtime acceptance gates.


## Follow-up implementation batch — 2026-12-03: next 25 backlog entries triaged

| ID | Severity | Finding | Correction / remaining acceptance |
|---|---|---|---|
| C-024 | High | Chapter 1 removed all recipes producing planks using an unrestricted output-only filter. | Scope removal to vanilla namespace and shaped crafting; static audit rejects the original broad filter. Third-party bypass inspection remains open. |
| C-025 | Medium | Several Chapter 2 objective titles did not match their item tasks. | Synchronize nine task requirements in canonical quest Markdown and generated SNBT; rename the plough objective and update localization. Add Rust source/generated parity regression coverage. |
| C-026 | Medium | Five-worker food replenishment had no explicit native integration design. | Document Crop Farm/Storage Area → Create milling/washing/smoking → bread buffer → assigned native upkeep storage. No KubeJS worker behaviour is introduced. |
| C-027 | Medium | Chapter 2's Create item IDs and actor constraints were not connected to progression documentation. | Pin the Create 6.0.8/MC 1.20.1 source baseline for Water Wheel, Large Water Wheel, Harvester and Plough; retain runtime verification requirement. |

The first 25 open WIP entries were reviewed in their current order. These changes resolve source-level gaps only; they do not close the runtime acceptance tasks. The repository session has no verified installed `mods/*.jar` inventory, live Forge world/server, FTB Quests Edit Mode instance or target Windows host.


## Backlog batch 26–50 — implementation findings

| ID | Severity | Finding | Correction / remaining acceptance |
|---|---|---|---|
| C-028 | Medium | Several Chapter 4–6 quest titles described machine/freight milestones while item tasks required unrelated materials. | Align 20 key task item/count pairs in canonical Markdown, generated SNBT and localization. Add Rust audit coverage for title/task/SNBT/localization parity. FTB Quests Edit Mode and live progression remain open. |
| C-029 | High | The optional Tom's Storage recipe targeted the legacy `toms_storage:ts.storage_terminal` identifier. | Change recipe removal/output references to `toms_storage:storage_terminal`; add a static guard requiring the optional-mod load check, three current-ID references and no legacy ID. Exact installed JAR and live recipe reload remain unverified. |
| C-030 | Medium | Meta-Chain asset/model generation could overwrite files on the active PR checkout if run directly for review. | Add a disposable-checkout GitHub Actions workflow that runs generation, captures patch/status/diffstat/changed-file tree and uploads it without committing or applying any generated output. Manual image/model review remains required. |
| C-031 | Medium | Native-kernel source had no release-cdylib architecture/export inspection across the project's declared Windows/Linux x64 host targets. | Add Windows x64 and Linux x64 release builds, inspect PE/ELF architecture, verify `solve_supply_grid` export, and upload artifacts. These checks do not establish JNI or Java compatibility. |
| C-032 | Medium | Availability of performance-mod candidates, compatibility caveats and JVM/platform assumptions were mixed together. | Record public availability separately from pack approval in `BATCH_26_50_EXECUTION_LOG.md`. Exact installed versions, dependencies, mixin compatibility, world restore and host benchmarks remain open. |

The new Rust audit also checks the 20 Chapter 4–6 task records and the optional Tom's Storage registry identifier. Source-level contracts do not validate structure placement, machine configuration, railway operation, FTB Chunks command permissions, Edict effects or Forge recipe reloads.

The JNI bridge and runtime LUT integration remain intentionally deferred by `_RULES.md`: no Java/KubeJS bridge or runtime recipe lookup was added. Host-specific CPU/IRQ/timer/GPU/RAM-disk tuning and GraalVM/AppCDS flags were not changed because the target hardware/JVM is unavailable. See `BATCH_26_50_EXECUTION_LOG.md` for public source references, changed files and explicit acceptance boundaries.


## Backlog batch 51–75 — implementation findings

| ID | Severity | Finding | Correction / remaining acceptance |
|---|---|---|---|
| C-033 | Medium | NBT hygiene scanner treated every JavaScript template literal as quoted text, which could skip code inside `${...}` interpolations. | Add template raw/expression lexer modes, nested brace depth, and tests for executable interpolation vs inert template text. Add multiline inline-NBT and `.withNBT()` fixtures. Additional project-specific helpers remain pending runtime discovery. |
| C-034 | Medium | Windows GPU guard depended directly on live CIM adapter discovery and did not expose deterministic scenario testing. | Refactor into an injectable `Invoke-GpuGuard`, preserve active jar on query failure, refuse to overwrite existing disabled jar and add six Windows PowerShell 5.1 scenarios. Real hardware compatibility is still open. |
| C-035 | High | Chapter 6 Item Vault task depended on a quest that rewarded the Storage Charter, while the Item Vault recipe itself requires the Charter; the progression was circular except for a later recovery reward. | Unlock one Storage Charter after the Book milestone, then make the Item Vault quest depend on that Charter unlock. Add Rust checks for Charter reward/dependency and Vault dependency. FTB Quests Edit Mode and recipe catalyst behavior remain untested. |
| C-036 | Medium | Chapter 6 cake objectives asked for bread rather than cake, and the cake/digital-storage production layout was not specified. | Change the buffer/delivery tasks to `minecraft:cake`; document vanilla Mechanical Crafter cake production and returned-bucket circulation. No duplicate cake recipe is added to the manifest. Verify production in Forge. |
| C-037 | Medium | A fully unloaded depot cannot receive a Redstone Link signal through a receiver placed in that unloaded chunk. | Document a two-zone wake/relay topology with a persistent controller chunk separate from the sleeping production/depot chunk. Circuit prototype, arrival lead time, fail-safe and two-train tests remain open. |

The Meta-Chain NBT scanner fixtures, Windows GPU guard scenarios, Charter-first quest order, cake quest gates and Chapter 7 relay design are source-level work. They do not close Forge runtime acceptance. The current static audit is expected to validate the Chapter 6 task/source/generated/localization contract, including the Charter dependency. See `BATCH_51_75_EXECUTION_LOG.md`, `CHAPTER6_CAKE_AND_STORAGE_INTEGRATION.md` and `CHAPTER7_TRAIN_WAKE_SLEEP_DESIGN.md`.


## Backlog batch 51–75 — follow-up findings

| ID | Severity | Finding | Correction / acceptance |
|---|---|---|---|
| C-038 | High | The JavaScript masker and validator were only referenced by unit tests; production `main()` kept the old inline hook substring scan, producing dead-code Clippy failures and leaving comments/strings/templates unmasked in actual scans. | Replaced the production JS loop with calls to `validate_javascript_file`. The function masks comments/quoted text/template raw text, scans executable template interpolation and normalizes whitespace before banned-hook checks. Fresh Full Static Audit must complete green before closing the validator gate. |
| C-039 | High | Generated `generated_recipe_lut.js` emitted a literal escaped newline after the runtime argument bounds guard, causing invalid JavaScript despite successful Rust compilation. | Corrected the emitter to produce a real newline, added regression assertions, and added `node --check` immediately after generation in the disposable review workflow. The LUT remains a helper and is not connected to a runtime consumer. |
| C-040 | Medium | Disposable generation review initially packaged Rust compiler `target/` outputs, yielding a ~380 MB archive and obscuring useful source/generated deltas. | Added root ignore rules for recursive Cargo targets, Meta-Chain build intermediates, local dist and sync snapshots. Compact artifact reduced to ~66 KB and later expanded to include small structural NBT and lockfiles. Inspect the newest artifact after that capture-policy change. |
| C-041 | Medium | Meta-Chain generation moved two Chapter 6 quests to separate their dependency lines, but checked-in Chapter 6 SNBT retained their old coordinates. | Synced the generated Item Vault and terminal quest Y coordinates into tracked Chapter 6 SNBT without changing IDs or dependencies. FTB Quests Edit Mode remains required. |
| C-042 | Low | The generated permit/edict icon set uses a repeated document motif for several different item types. | 25 generated 16×16 RGBA icons were inspected enlarged; style and pixel size are consistent and bulk classes remain distinguishable, but some permit/edict icons are not semantically unique. This is partial visual review, not art-direction approval. |

The previous Full Static Audit failure was investigated rather than ignored: the first validator integration had a malformed byte literal; after that repair, Clippy showed the new helper was dead code because production `main()` still used the old scan. The caller was changed. The latest full-audit workflow on the new head must be checked for final Clippy/validator/repository result. The generated LUT syntax issue was independently discovered by inspecting the actual disposable artifact, fixed at the emitter, and guarded by both a unit assertion and Node syntax check.


## Follow-up findings — FTB Chunks geometry and Meta-Chain artifact inspection

| ID | Severity | Finding | Correction / remaining acceptance |
|---|---|---|---|
| C-043 | High | The first-login setup used `ftbchunks admin claim_as <player> 32` while documentation described a 2×2 area. The 1.20.1-era implementation treats the radius as blocks, shifts it by four, then iterates inclusively from negative to positive chunk radius; 32 blocks creates a 5×5 (25 chunk) square. | Replace it with four radius-0 one-chunk claims at explicit X/Z centers (8,8), (24,8), (8,24), (24,24). Add per-chunk persistence/retry, retain +4 capacity requests, and warn legacy users without destructive unclaim. Add a Meta-Chain static contract and Rust tests rejecting the old radius. Exact packaged Forge runtime and party/multiplayer behavior remain open. |
| C-044 | Medium | Generated structural and minified artifacts had not received a recorded content-level inspection beyond build success and PNG contact-sheet review. | Inspect all 14 minified SNBT previews: balanced strings/brackets, 710 ID occurrences, no duplicates. Parse all nine schematic NBT files: DataVersion 3465, valid palette references, three-coordinate unique block positions, no entities or block-entity payloads. The files are marker/scaffold layouts with blocks only at Y=0–2, not working Create contraptions. Full in-game printing/commissioning, FTB Quests Edit Mode, and a real LUT consumer remain open. |

The Windows tooling suite now records 18 mocked/isolated scenarios: six GPU-guard cases, five Nvidium snapshot/filename rollback cases, and seven sync discovery/deployment lifecycle cases. Windows PowerShell 5.1 CI has passed these tests on recent PR heads. The interactive picker, real GitHub credentials, and player-machine EXE flow are not included in that result.

The current Full Static Audit run must complete green before the offline-validator fixture WIP entry is closed. The FTB Chunks command correction is a source-level fix; it is not runtime sign-off.


## Chapter 7 train wake/sleep verification boundary

| ID | Severity | Finding | Correction / remaining acceptance |
|---|---|---|---|
| C-045 | Medium | Chapter 7 wake/sleep had a written state table but no deterministic regression coverage for 95%/75% thresholds, the loaded relay interlock, wake-before-approach, or fail-safe behavior. | Add a test-only Rust reference state model with nine unit tests. It blocks sleep for reserved/inbound/occupied trains, requires target chunks and station readiness before approach, fails safe on unknown schedule/relay feedback, and blocks restart unless storage is ≤75%, the train has cleared and loaded/station-ready confirmation remains valid. Physical Redstone/FTB Chunks prototype, wake latency, two-train contention and MSPT benchmarks remain open. |


## Backlog batch 76–100 — structural NBT and generated-tree audit

| ID | Severity | Finding | Correction / remaining acceptance |
|---|---|---|---|
| C-046 | High | The previous schematic audit searched decompressed NBT bytes for the `size` marker and checked dimensions only. It did not validate palette indexes, duplicate/out-of-bounds positions, or unexpected entity payloads. | Replace the byte scan with a bounded structural NBT parser: max decompressed size 16 MiB, depth 64, max collection 1,000,000, DataVersion 3465, footprint ≤32×64×32, non-empty namespaced palette, optional Properties compounds, valid state indexes, unique in-bounds coordinates, empty entity list and typed block-entity compounds. Six unit fixtures cover valid and malformed inputs. |
| C-047 | Medium | The regular repository checkout does not track generated PNG/NBT outputs, so Full Static Audit can report zero schematic files even when the generator can create them. | Update `meta-chain-copy-review.yml` to run read-only `--audit` after `--generate` on the same disposable checkout. Its latest run parsed all nine generated templates and passed the full generated-tree audit; it never copies generated output back to the PR. |
| C-048 | Low | One offline-validator tick-hook test fixture used a literal backslash+n instead of an actual newline, so it did not test a whitespace-separated call. | Correct the fixture to contain a real newline. Offline-validator tests and Full Static Audit now pass. |

### Generated NBT audit evidence

The latest disposable generation review validated all nine generated structure files. Sizes range from 16×6×16 through 32×10×32; block counts range from 269 through 1,087. All palette references and block positions are valid and unique, and all nine have zero entity and block-entity payloads. This confirms structurally parseable marker templates only. Schematicannon placement, Create machine layouts, block-entity settings, filters, redstone, fluids and stress still require Forge commissioning.

The compact generated artifact also contains 25 custom 16×16 RGBA icons, 14 balanced minified SNBT preview files (710 unique ID occurrences), and a syntactically valid generated recipe LUT. No block-model files changed. The artifact remains review-only; no generated PNG/NBT/LUT file was committed by the workflow.

### CI evidence

On implementation/workflow head `a54219daea07428b27e652170520aee1e8a0d744`, Full Static Audit, Meta-Chain Rust QA, disposable generation plus generated-tree audit, Windows PowerShell 5.1 tooling tests, Smart Sync EXE build, Linux/Windows x64 native-kernel release builds, Semgrep and CodeQL (Rust, JavaScript/TypeScript and Actions) passed. Forge runtime acceptance remains separate.


## Additional backlog completion — quest IDs and Chapter 2 source contracts

| ID | Severity | Finding | Correction / remaining acceptance |
|---|---|---|---|
| C-049 | High | Slug-derived FTB Quests IDs intentionally replace prior numeric IDs during generation. Deterministic source IDs do not by themselves migrate progress in an existing world. | Static audit verifies all 227 permanent slug→FNV ID→localization mappings and rejects a slug rename without a matching generated-ID update. Added `FTB_QUEST_ID_MIGRATION.md` with full-world backup, old-ID→slug→new-ID mapping, and duplicate-world acceptance protocol. No converter is claimed; actual save migration remains blocked on inspecting and testing the exact installed FTB Quests save format. |

Chapter 2's source-level Water Wheel/Large Water Wheel/Harvester/Millstone/Plough progression is also documented and guarded by nine canonical→generated→localization checks. Native Create recipe/actor behavior is referenced from the pinned upstream source baseline without duplicate custom recipes. The moving-contraption farm and milling path still needs Forge commissioning.


## C-050 — Smart Sync ambiguous launcher selection lacked deterministic coverage

| Severity | Finding | Correction / remaining acceptance |
|---|---|---|
| Medium | `Resolve-InstanceDir` ranks launcher candidates and should prompt when multiple candidates share the top score, but the equal-score, unique-score and cancellation branches had no isolated regression tests. | Added three Windows PowerShell 5.1 scenarios with injected candidate lists/recency and a mocked picker: unique best score auto-selects without UI; tied top scores invoke the picker and persist the user's selected path; cancelled selection aborts and does not create/update instance state. Documented in `SMART_SYNC_DISCOVERY_TESTS.md`. Actual WinForms picker rendering/navigation, real GitHub authentication and end-user EXE flow remain manual Windows acceptance. |

## C-051 — Modrinth release filenames were not safe for all target filesystems

| Severity | Finding | Correction / remaining acceptance |
|---|---|---|
| High | The release packager joined a filename from the Modrinth API beneath `overrides/mods/` after checking only slashes, backslashes and the literal dot names. It did not reject Windows drive/alternate-stream syntax, reserved device names, control characters, invalid Windows punctuation or non-JAR extensions. | Added `is_safe_modrinth_jar_filename` and applied it before creating the index entry. Remote names must be a safe single `.jar` basename, with no forbidden characters or reserved Windows device stem; output names remain case-insensitively unique. Extracted a pure staging helper and added eight offline tests for invalid remote/local names, traversal, duplicate names, unresolved local fallback, failed-activation rollback, successful replacement, and Unix symlink refusal. Real installed-mod release staging and launcher import tests remain open. See `RELEASE_PACKAGE_FILENAME_SAFETY.md`. |

 
## C-052 — Release inventory validation happened after generator writes

| Severity | Finding | Correction / remaining acceptance |
|---|---|---|
| Medium | `--release` ran Meta-Chain generators and rewrote generated source-tree outputs before checking whether a real installed `mods/` directory was available. A release request with a missing/empty inventory could therefore fail after making unrelated generated changes. | Move `parse_mods_dir` and `require_installed_mods` into an early release preflight before VRAM/LUT/mesh/SNBT/schematic/asset/quest generators. Reuse the prevalidated `LocalMod` inventory at package time instead of hashing it twice. Add two `main.rs` tests: missing directory returns before touching marker/output files; a non-empty JAR directory passes preflight. This does not replace actual release staging and launcher import tests. |

## C-053 — Smart Sync extracted remote ZIP archives without an explicit entry policy

| Severity | Finding | Correction / remaining acceptance |
|---|---|---|
| High | Smart Sync used `.NET ExtractToDirectory` on a downloaded GitHub ZIP archive. That delegated path validation, duplicate/case collision handling, symlink treatment and extraction-size behavior to an implicit runtime implementation. | Replace it with `Expand-SafeArchive`: canonical root containment, segment validation, Windows device/invalid-character rejection, duplicate-path rejection, Unix symlink rejection, `CreateNew` file writes, 512 MiB per-file and 1 GiB total expanded-size limits, and exactly one repository-root directory. The check occurs before save backup, rollback snapshot and deployment copying. Nine Windows PowerShell 5.1 synthetic-ZIP scenarios pass. Native GitHub auth/UI and real deployment remain separate acceptance. See `SMART_SYNC_ARCHIVE_SECURITY.md`. |


## Review-hardening batch — 2026-12-04

- Isolated PR and main-branch sync executable builds by event/ref concurrency group.
- Fixed KubeJS audit exemptions to use native `Path` comparisons rather than platform-specific display strings.
- Added migration of the legacy `bureaucracy_started` persistent flag before the new starter-kit gate, with a static contract checking legacy migration and both persisted flags.
- Updated Modrinth `/version_files` parsing to the documented hash-keyed object response. Tests now cover a valid object, an empty object, and a rejected array.
- Made post-sync `latest.log` read failures non-fatal; a Windows PowerShell regression test injects the read failure.
- Corrected the reusable audit gate to use non-mutating Rust formatting checks, Clippy across all three crates, and pinned Biome 2.6.10. README release wording no longer implies that a present mods directory supplies CurseForge project/file IDs.
- The README already describes conditional release staging/artifact upload when installed mod JARs exist; that review note required no additional change.

All seven validation workflows passed on implementation head `e29da4ba5684640a85276d27e78def7098f890b9` (run IDs are listed above). Forge 1.20.1 runtime acceptance, real installed-mod release staging/import, and target-host performance tests remain open.


## Runtime evidence pipeline — follow-up system design

A read-only collector has been added on the follow-up systems branch in `tools/runtime_inventory.py`. It fingerprints the real Forge startup version, inventories direct mod JARs, records their SHA-256 hashes and `mods.toml` declarations, resolves Forge's documented `${file.jarVersion}` token through `Implementation-Version`, and fails closed on missing/ambiguous metadata. The tests construct synthetic JARs and Forge logs; they do not require or fabricate a real modpack installation.

The JSON report intentionally keeps gameplay and release-import acceptance at `not_assessed`. The collector does not run Minecraft, execute JAR code, evaluate all Maven version ranges, or infer recipe/quest/schematic correctness. A real local instance inventory and separate in-game acceptance evidence remain required.


## Runtime evidence pipeline — CI verification

Follow-up PR #2 head `bf9b7fa397419ecf04f5915cc8573b15dda23ca7` passed all three PR workflows on 2026-12-04:

- Full Static Audit: run `47310385098` — success, including Python compilation/unit tests, Meta-Chain audit, offline validator, native kernel, Biome and Taplo.
- Windows Tooling Tests: run `47310385202` — success, including the shared Python runner, PowerShell 5.1 parse of `tools/audit_all.ps1`, GPU guard and sync rollback cases.
- Security and Code Review: run `47310385120` — success, including Semgrep and CodeQL for Actions, JavaScript/TypeScript, Python and Rust.

The runtime collector enforces the declared Minecraft 1.20.1 / Forge 47.3.0 target and records exact installed JAR provenance. This is tool verification only. No actual launcher inventory, gameplay test, schematic commissioning, FTB Quests Edit Mode review, multiplayer test, release import, or host benchmark was performed.


## Runtime evidence pipeline — final PR #2 validation

Code head `0c03b551a871a441d075cdc926fb582d1141e045` passed all three PR workflows on 2026-12-04:

- Full Static Audit: run `47312999915` — success. Rust formatting, Meta-Chain cargo check/Clippy/tests and read-only audit, Python runtime inventory tests, offline validator, native kernel, Biome 2.6.10 and Taplo all passed.
- Windows Tooling Tests: run `47312999806` — success. The 34 Python inventory tests ran through the shared Python 3.11+ runner on Windows PowerShell 5.1; the local audit runner parsed; GPU guard and sync rollback tests passed.
- Security and Code Review: run `47313000008` — success. Semgrep and CodeQL for Actions, JavaScript/TypeScript, Python and Rust passed.

The tool now checks mandatory dependency presence by selected physical side, records missing optional dependencies without blocking, validates dependency metadata types/enums, resolves the Forge version token only from the main manifest section, and uses unique atomic report files. This verifies the collector only. No real launcher inventory, Forge gameplay acceptance, FTB Quests Edit Mode review, schematic commissioning, multiplayer test, release import, or host benchmark was performed.


## DEVKIT-assisted engineering review — 2026-12-04

Read the owner-controlled `tanushgargjanuary-bot/Agent-Universal-Devkit` repository read-only and applied its Mini-PRP planning, scientific debugging, triple-pass audit, provenance discipline, and universal/software-engineering/game-simulation rubrics. The DEVKIT resource registry snapshot did not register this modpack, its catalog had no Forge/KubeJS-specific resource, and its nine native knowledge entries were drafts. No DEVKIT code, unreviewed dependency, or unverified Minecraft API was imported. Local `_RULES.md` and actual Forge-version evidence remained authoritative.

## Dependency evidence boundary

**Superseded by PR #4:** the collector now recursively inspects explicitly declared Jar-in-Jar archives under bounded limits and records embedded mod metadata as unresolved candidates. It still does not certify Forge's selected nested archive set, full transitive dependency closure, or version compatibility. Dependency ranges remain unevaluated. The remaining follow-up is to capture actual Forge resolver selections and validate range behavior against Forge-grounded runtime evidence.

The latest implementation code head is `f4256c93283fe0253a13b063b33c96e6091972d0`. Full Static Audit (`47319475197`), Windows Tooling Tests (`47319475225`), and Security and Code Review (`47319475237`) all passed on that code head. The JSON report carries explicit machine-readable dependency-assessment limits. Documentation/status synchronization is the only remaining PR delta and will receive its own final-head CI run before merge.


## PR #2 merge and main-branch verification — 2026-12-04

PR #2, `Add fail-closed Forge runtime evidence pipeline`, was squash-merged into `main` at `d162af5386e91fd33527f0e44f23b4e5c0880eda`.

- Final PR head `900d6a2842069bae044f25ca3ff0afb6b2cb7ba2): Full Static Audit `47320149131`, Windows Tooling Tests `47320149240`, Security and Code Review `47320149177` — all succeeded.
- Post-merge main commit `d162af5`: Full Static Audit `47320837685` and Security and Code Review `47320837748` — both succeeded.

The runtime evidence collector is a verified engineering tool, not proof of a working pack. It inspects direct/top-level mod JARs only, does not expand Forge Jar-in-Jar metadata, and preserves but does not evaluate Maven/Forge version ranges. The WIP backlog tracks both remaining dependency-closure tasks. Actual client/server inventory capture and in-game acceptance remain unperformed.


## Handoff update — 2026-12-04 (PR #4)

The bounded recursive Jar-in-Jar inventory was merged to `main` in PR #4 (`fe20210a251cd0cdfbe2518c3ae48a0af25fef96`). The PR head `b695e2ce8ff7c238ee5922e5c86b4ef7744caead` passed all eight reported checks: Full Static Audit, Windows Tooling Tests, CodeQL aggregate, CodeQL Rust, Python, Actions, JavaScript/TypeScript, and Semgrep. The Windows tooling workflow ran 47 Python tests.

The collector now uses schema v2 and recursively inspects explicitly declared Jar-in-Jar archives in memory under bounded resource and path-safety limits. Top-level mods and embedded mod candidates are separate. Candidate metadata is not proof of Forge selection or a loaded mod. Forge JarSelector selection and dependency version-range semantics remain `not_evaluated`; no partial Maven resolver was introduced.

The repository handoff is documented in [`AGENT_HANDOFF.md`](AGENT_HANDOFF.md). The WIP checklist snapshot is 280 checked / 82 unchecked / 362 total (77.3%); this is not a runtime or release-completion percentage. Actual installed mod inventories, Forge gameplay acceptance, FTB Quests Edit Mode, Schematicannon commissioning, host benchmarks, and release import remain open.

Documentation handoff commits after PR #4 are documentation-only. No push workflow run was associated with the latest documentation commit when checked; rerun the repository audit/CI before the next code change or release decision.
