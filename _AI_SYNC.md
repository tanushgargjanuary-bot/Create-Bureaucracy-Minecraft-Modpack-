## Current snapshot — 2026-12-13

Upstream `main` was rechecked at `25c452cec216a59c33f1526ffbed8f4f681b8dda`. PR #5 added `AGENTS.md` and repo standards; Dependabot PRs #6–#9 updated Actions dependencies. Latest observed CI: Full Static Audit `48853807274` failed because README lacked the required Civic Edict duration description; Security and Code Review `48853807130` reported two blocking Semgrep findings; all four CodeQL language scans passed; Build Bureaucracy Sync EXE `48853807396` passed.

This is not yet a playable distribution. The tracked tree contains no `mods/` directory or JARs, no complete verified mod-version lockfile, and no CurseForge project/file ID manifest. The release packager fails closed without a real non-empty installed mod inventory. The canonical quest source has 227 definitions and generated FTB Quests SNBT exists, but no clean Forge/FTB Quests runtime acceptance has been performed. Visual delivery is incomplete: no committed item texture PNGs, resource pack contains only `pack.mcmeta`, KubeJS assets contain localization, and FancyMenu's text layout still needs target-client validation. WIP: 275/355 checked (77.5%), a checklist-only metric.

Use `AGENT_HANDOFF.md`, `README.md`, `WIP.md` and `COHESION_MATRIX.md` for current status. The dated sections below are historical snapshots, not current truth.

**Historical snapshot (superseded):** ## Current snapshot — 2026-12-04

Main now includes PR #4 (`fe20210a251cd0cdfbe2518c3ae48a0af25fef96`): bounded recursive Forge Jar-in-Jar inventory, schema v2, and adversarial synthetic tests. All eight reported PR checks passed on `b695e2ce8ff7c238ee5922e5c86b4ef7744caead`, including 47 Python tests. Embedded mod metadata is recorded as unresolved candidates, not confirmed loaded mods. Forge JarSelector selection, Maven dependency range semantics, actual installed mod inventory, gameplay acceptance, and release import remain open. WIP snapshot: 275/355 checked (77.5%), a checklist metric only. Use `AGENT_HANDOFF.md` for current next-agent instructions; use `COHESION_MATRIX.md` and `WIP.md` for current status.

**Historical snapshot (superseded):** Current implementation spans Chapters 1–9, Governance & Recovery, and the seven-rung Corporate Hierarchy; the canonical 227-quest Markdown source is `config/bureaucracy/Quests.md` (227 canonical quests). **Latest batch 76–100:** replaced the schematic byte-pattern scan with a bounded structural NBT parser and six regression fixtures; updated the disposable generation workflow to run read-only `--audit` after `--generate`, validating all nine actual generated templates; corrected the offline validator's real-newline tick-hook fixture; and updated WIP, README, matrix and audit evidence. The generated files are structurally valid marker/scaffold layouts (zero entities and block-entity payloads), not working Create machines. Full Static Audit, Meta-Chain QA, post-generation audit, Windows tooling tests, sync EXE, native Linux/Windows x64 release builds, Semgrep and all CodeQL scans passed on implementation head `e29da4ba5684640a85276d27e78def7098f890b9`. All seven current PR workflows are green; exact Forge runtime and installed-mod acceptance remain open. The remaining FTB Quests Edit Mode, Schematicannon/real Create machine commissioning, exact installed mod JARs, freight/train tests and host benchmarks remain open. The permanent FTB Quests ID backup/migration procedure is in `FTB_QUEST_ID_MIGRATION.md`. Detailed source-level evidence is in `BATCH_76_100_EXECUTION_LOG.md`. JNI, live LUT integration and host-specific performance tuning remain deferred under `_RULES.md`.

**Historical log note:** Entries below are chronological implementation notes. Their pending/implemented status is as of the time each entry was written; use this current summary and `WIP.md` for present status.

Performance-First Polyglot Architecture is active: the zero-dependency Rust offline repository validator lives in tools/validator, and _RULES.md defines the four execution tiers. Run cargo run --manifest-path tools/validator/Cargo.toml from the repository root before launching Minecraft.

Engine-level performance configurations are locked in: config/create-server.toml applies the requested contraption and train caps, and config/modernfix-mixins.properties enables the requested ModernFix mixins. _RULES.md now defines the 16GB RAM / 4GB VRAM hardware, blueprint, Smart Halt hysteresis, and JVM allocation standards.


Advanced runtime rules are documented in _RULES.md, including mutually exclusive G1GC and Shenandoah profiles, optional split-process deployment, and additional profiling/performance dependencies. 64:1 freight crate items and Create pack/unpack recipes are committed for raw iron and bread. The Rust validator now scans KubeJS PNG assets for >64 KiB VRAM warnings and enforces config/create-server.toml maxBlocksMoved <= 256. Client adaptive memory tiers are implemented; all runtime/API compatibility checks remain pending.


Tier 0 bare-metal infrastructure is documented and scripted: guarded five-minute RAM-disk world mirrors for Windows/Linux, plus Windows/Linux CPU-affinity server launcher templates (now isolated under tools/infrastructure/optional_extreme_tuning/). _RULES.md records RAM-disk volatility and backup consistency caveats, the distinction between process affinity and IRQ isolation, and the actual GraalVM Native Image PGO/AppCDS constraints. Host-specific setup, restore drills, topology benchmarks, and JVM compatibility checks remain pending.


Sub-JVM/native-kernel and OS tuning scaffold committed: tools/native_kernel contains a zero-dependency Rust cdylib with null/zero-length guards and in-place supply-grid scaling tests. _RULES.md now lists Radium Reforged, Recipe Essentials, and LinearReader, and documents the future DirectByteBuffer/JNI boundary plus Windows 11 timer, dynamic-tick, core-parking, and GPU-driver overrides. No KubeJS gameplay scripts or FTB Quest SNBT files were changed. Cargo tests, JNI integration, mod-version compatibility, and host-specific OS benchmarks remain pending.

Meta-Chain Rust pre-flight toolchain scaffolded under tools/meta_chain. It runs the Nearest-filter PNG VRAM pass, writes the requested static recipe LUT helper, and applies geometry-guarded interior-face culling to custom block model JSON in parallel via Rayon. _RULES.md now requires cargo run --release from tools/meta_chain before launching the game and warns that image/model passes overwrite assets in place. Mesh unit-test fixtures are included but have not been run. Cargo compilation, broader fixture tests, in-game model validation, and confirmation/integration of the fixed LUT entries remain pending.


Meta-Chain pre-flight toolchain scaffolded in tools/meta_chain: parallel VRAM texture downscaling, static recipe LUT generation, and JSON model face culling. The generated LUT is a helper and is not yet wired into existing KubeJS recipe lookups; texture/model transformations require review after each run. Meta-Chain must be run with cargo run --release from tools/meta_chain before launching the game.

Villager Workers is now the strict worker mod requirement; MineColonies is explicitly banned. Battery Mode food-strike AI is native to Villager Workers and must not be reimplemented in KubeJS. JNI integration is deferred until Chapter 6 profiling demonstrates a bottleneck; the Rust cdylib remains experimental and the .js.disabled placeholder is non-executable. CPU-affinity launchers and OS timer/power/GPU overrides have been moved into tools/infrastructure/optional_extreme_tuning as opt-in experimental tuning.


Chapter 4 Factory District implementation committed: registered kubejs:boiler_license; removed existing Steam Engine output recipes and added the specified shaped recipe with .keepIngredient({ item: 'kubejs:boiler_license' }); added four sequential FTB Quests with the requested 16-character hexadecimal IDs and localization. The pre-existing Governance Tax Shop chapter/quest IDs collided with the requested Chapter 4 IDs, so Governance was remapped into the E-prefixed hexadecimal range with translation keys updated. Runtime recipe reload and FTB Quests Edit Mode validation remain pending. The Steam Engine item task does not independently verify an assembled Level 9 engine.


Chapter 5 Railway Boom implementation committed: registered Railway Right-of-Way Charter and Express Rail Priority Edict; gated Train Controls behind the reusable Charter; replaced default Track recipes with a one-loop two-deployer/press Sequenced Assembly yielding 8 Tracks; added the event-driven Speed II + Saturation Edict handler; and added five sequential/branching FTB Quests with deterministic 16-character uppercase hexadecimal IDs, localization, and the +16 FTB Chunks command reward. Runtime recipe reload, item availability, FTB Quests Edit Mode, and command reward checks remain pending. Saturation is an instant effect in Minecraft, so its configured 72,000-tick duration is not a sustained 60-minute effect; Speed II is the timed effect.

Quest scope caveats: Chapter 5 item tasks check inventory possession, not recipe provenance, locomotive assembly, or a functioning scheduled freight route. The maxBogeyCount <= 12 text is a subtitle reminder only.

Chapter 6 Bureaucracy & Mass Storage implementation committed: registered Municipal Logistics & Storage Charter and Supply Chain Audit Edict; extended the existing Chapter 6 freight script with Charter-gated Create Item Vaults, an optional Tom's Simple Storage terminal gate, and a leather-to-Books Sequenced Assembly recipe; added the event-driven Audit Edict handler; and added five Chapter 6 FTB Quests with deterministic 16-character uppercase hexadecimal IDs and localization. Governance Tax Shop was checked and already uses chapter ID E000000000000000, so no additional ID change was needed. Runtime recipe reload, optional-mod behavior, item availability, FTB Quests Edit Mode, and command reward checks remain pending. Saturation is instant and not a sustained 60-minute effect. Chapter 6's full cake production chain and digital-storage integration are not yet implemented; the current scope adds the requested quest/tasks and crafting gates only.


Late-Game Macro-Optimization standards for Chapters 7–9 are active in _RULES.md: Bulk Pallet Processing virtualizes multi-step chains, remote rail outposts use demand-driven chunk-loader sleep with 95%/75% Smart Halt hysteresis and train-triggered wake-up, and high-volume transport items remain NBT-free. The Meta-Chain Recipe stage preserves generated_recipe_lut.js and statically audits server/startup KubeJS .js files for .withNBT( or inline NBT payloads attached to sealed ore crates, sealed ration crates, City Coins, and Blank Scrip; findings emit [TPS WARNING]. Cargo tests and pre-flight execution remain to be validated with the target Rust toolchain.


Low-level Meta-Chain and hardware-agnostic stack implementation committed: Recipe LUT generation now emits a frozen integer ITEM_ID_MAP and flat Int32Array hash tables for allocation-free integer lookups while retaining the bulk-item .withNBT( / inline-NBT [TPS WARNING] audit. A parallel SNBT minifier scans FTB Quests SNBT and writes compact path-preserving previews under build/meta_chain/snbt_minified; source quest SNBT files remain untouched per repository hygiene. The native kernel now defines a 64-byte aligned SupplyNode while preserving solve_supply_grid's FFI signature. Added an optional Windows GPU guard that disables Nvidium on systems without an NVIDIA adapter, documented the expanded Forge 1.20.1 rendering/performance stack and measurement targets, and added README hardware compatibility guidance. Implementation is ready for Chapter 7: The Metropolis; Cargo tests, full pre-flight execution, mod compatibility, and hardware benchmarks remain required before declaring runtime validation complete.


Questbook visual hierarchy and lightweight UI polish are implemented: global FTB Quests defaults use rsquare nodes and 0.5d grid scale; Chapter Gates use 1.5d octagons; Charter/Permit purchases use 1.25d hexagons except Chapter 3 quest 3000000000000003, which is also the requested final gate and therefore uses the Gate octagon. Added the bureaucracy_ui resource-pack metadata, localized color-coded names, and client-side gold/aqua lore tooltips for all 12 custom civic items. _RULES.md now documents FancyMenu, Drippy Loading Screen, Konkrete, Jade, EMI, and the questbook shape hierarchy.

The Meta-Chain --release path will run only after VRAM Squasher, integer Recipe LUT/NBT audit, Mesh Culler, and parallel SNBT preview minifier all succeed. It stages config/, kubejs/, resourcepacks/, and schematics/ into dist/Create-Bureaucracy-release/ and emits a versioned Forge 1.20.1 release manifest with excluded development/world directories. Cargo compilation/tests and live Forge/KubeJS/FTB Quests validation remain pending.


Feature-complete v1.0.0-rc1: All 9 chapters, FancyMenu v3 UI, Rust Meta-Chain packager, and /bureaucracy_bench QA harness implemented.

Implementation update: Registered six stateless endgame items, localized their names in kubejs/assets/kubejs/lang/en_us.json, added gold/aqua tooltips, created Chapter 7–9 pallet recipes and track-signal gate, added the four-loop Capital Monument Core assembly, and implemented Sovereign Overdrive. Added three FTB Quests chapters and localization, FancyMenu v3 title layout with #121417 background and jvmcpu/gpuinfo placeholders, and an operator-only /bureaucracy_bench kit/profile command harness. Existing Governance Shop remains on E-prefixed IDs (chapter E000000000000000, quests E000000000000001–004); it does not collide with the new 7000/8000/9000 chapter ranges.

Release-candidate qualification: the feature label records implementation scope, not runtime sign-off. The Chapter 7/8/9 City Coin costs (25k/50k/100k) exceed the 2,304-coin maximum of a normal 36-slot inventory at 64 per stack, so these FTB Quests item tasks require repeated submissions; the current 64-coin kit does not fast-forward them. The synthetic kits provide bounded sample items, not those impossible currency quantities. Saturation is instantaneous despite the 72000 tick argument. FancyMenu copyright remains visible because the supported UI does not permit hiding that widget. Chapter 6 cake-production and digital-storage integration remain previously recorded open work. Cargo, Create/KubeJS/FTB Quests/FancyMenu runtime checks and the requested Meta-Chain release run are still pending.

Release manifest target version is now 1.0.0-rc1; this is a release-candidate label, not evidence that runtime QA or the blocked City Coin quest costs have been resolved.


Smart Sync v2 committed: tools/sync_pack.ps1 is a Windows PowerShell 5.1+ zero-external-CLI deployment and rollback engine. It resolves the instance from saved state, local folder context, launcher roots / launcher_profiles.json, or a native folder picker; ranks candidates by pack name, Create 1.20.1 + KubeJS presence, and latest log/options timestamp. It checks the selected branch commit SHA before downloading, supports -Force and offline -Rollback, snapshots config/kubejs/resourcepacks/schematics with a three-snapshot retention policy, overlays only those roots, and automatically restores the snapshot on extraction/copy/integrity failures. Nvidium enable/disable renames are separately recorded in snapshot metadata so rollback can reverse those filenames without copying/replacing mods. Historical behavior: post-sync checks originally exempted entity_sweeper.js from LevelEvents.tick detection. **Superseded by `_RULES.md`:** global entity sweeping is forbidden, and the current sync/Meta-Chain/validator checks reject gameplay tick polling in every script; no entity_sweeper.js exception remains. When javaw.exe is running, /reload is copied to the clipboard. README now documents launcher discovery, invocation, switches, token handling, and protected instance data. Runtime execution on Windows PowerShell 5.1 and live launcher/GPU tests remain pending.

Smart Sync v2 safety refinement: each rollback snapshot also stores the previous branch/commit SHA. Both automatic and manual rollback restore that sync-state metadata, preventing a rolled-back instance from incorrectly hitting the already-up-to-date fast path on its next run.


One-click sync executable added: tools/sync_launcher/Program.cs embeds tools/sync_pack.ps1 as a Windows console executable. GitHub Actions builds it on windows-latest and publishes/overwrites the sync-latest prerelease asset. Users download BureaucracySync.exe and double-click; the wrapper extracts the embedded script into %LOCALAPPDATA%\\CreateBureaucracy\\SyncRuntime, preserving sync state across runs, then launches built-in Windows PowerShell 5.1 with ExecutionPolicy Bypass for that child process only. No global execution-policy change, repository checkout, Git, or external CLI is required. The underlying launcher discovery, SHA fast path, snapshot/rollback, restricted overlay, audits, GPU guard and /reload clipboard behavior are unchanged. Build workflow and source committed; Windows build/release execution and runtime testing remain pending until the GitHub Actions run completes.

Zero-touch and release-export implementation update:
- Added config defaults for Flywheel instancing, FPS Reducer, ImmediatelyFast, and Embeddium; exact key/schema compatibility remains pending against the shipped mod builds.
- Historical prototype: Chunky initially started during world load. This was superseded by the MASTER_SPEC_V1 fix: world load now only sets spawn radius 4, while pre-generation requires the explicit operator-only `/bureaucracy_bench pregen` command and checks `Platform.isLoaded('chunky')`.
- Added first-login FTB Chunks +4 force-load-slot grant with retry on command failure. This is capacity only, not automatic chunk claiming or force-loading; players still select their 2x2 footprint.
- Added five repeatable, gate-dependent paper-task permit recovery quests (IDs 9900000000000005–9900000000000009) and localization.
- Added a flate2 gzip NBT structure writer and nine chapter-sized structure-format prototypes (Chapters 1–8 16x16 footprints, Chapter 9 32x32). The structures place Smart Halt component blocks, but block-entity settings, thresholds, redstone wiring, orientation, and Create Schematicannon compatibility are not yet validated. Do not describe them as finished functional Create schematics.
- Release staging now emits CurseForge `dist/curseforge/manifest.json` + overrides and Modrinth `dist/modrinth/modrinth.index.json` + overrides, plus the prior generic package. Both manifests have empty mod-file lists; mod binaries/dependency pins remain external.
- Launcher RAM allocation cannot be set universally by pack files and remains a player launcher setting (4GB–10GB according to host capacity). No RAM auto-tuning is implemented.
- Added a GitHub Actions Meta-Chain formatting/test/release workflow. CI and runtime validation are pending.


## v1.0.0-rc2 implementation update
- Added optional Chunky detection with `Platform.isLoaded('chunky')`, and reduced the configured circle radius to 1000 blocks (~12,300 chunks). The pre-generation workload still needs host-side performance/disk verification.
- Added first-login FTB Chunks commands for +4 claim slots, +4 force-load slots, and `claim_as <player> 32`. Separate persistent flags make the additive capacity grants retry-safe; the overall flag is written only when all three steps report success. Exact command syntax and physical 2x2 footprint remain pending in-game verification.
- Documented the nine generated NBT assets as 16x16 / 32x32 Structural Layout Templates. They mark factory footprints and machine positions; post-print Stockpile Switch 95%/75% settings, Display Link pairing, and clutch wiring are player setup steps and still require runtime QA.
- Release metadata is now `1.0.0-rc2`. The release CLI accepts `--mods-dir <path>`, defaults to `./mods` when present, hashes each JAR with SHA-1/SHA-512, and sends one batched SHA-512 lookup to Modrinth. Matched JARs become Modrinth index entries; unmatched JARs are bundled under `overrides/mods/`.
- CurseForge manifest remains with an empty `files` array because its required projectID/fileID pairs cannot be derived from Modrinth hashes. CurseForge upload readiness requires a verified CurseForge metadata source or supplied IDs.
- Modrinth resolution is only populated when a mods directory containing JARs is supplied/found. A config-only run remains valid but is not a complete distributable modpack.
- Launcher RAM allocation remains a manual launcher setting (4GB–10GB by host capacity). Final Forge 1.20.1 runtime verification remains a host-environment task.


## v1.0.0 Data-Driven Compiler Foundation

- Added a 65-entry config/bureaucracy/recipes_manifest.json and manifest_loader.js. Migrated Create processing registrations from Chapter 1–3 and 5–7/9 scripts into the manifest; vanilla recipe removals, shaped/shapeless gates and charter logic remain in chapter scripts. Sequenced Assembly records carry sequence and transitional_item; Brass Permit is included in both mixing inputs and outputs to preserve catalyst return.
- Added config/bureaucracy/Quests.md with 227 permanent-slug quests: 22 in each main chapter, 15 Governance/recovery quests, and 14 Corporate Hierarchy quests.
- Added quest_compiler.rs and wired it into main.rs. It derives 16-character uppercase FNV-1a IDs from permanent slugs (and task/reward suffixes), detects collisions, broken requirements, invalid namespace prefixes and dependency cycles, computes depth/sibling layout, and emits chapter SNBT plus localization.
- This is an implementation foundation, not v1.0.0 runtime completion. Rust CI for the compiler revision is pending. Generated quest IDs replace prior sequential quest IDs, so existing-world migration and backups must be tested before deployment.
- Remaining critical work: manifest recipe reload validation; per-recipe physical NBT archetypes with Create BlockEntity filter/threshold data; verified Smart Halt wiring/containment; and /bureaucracy_bench verify_all with a real one-shot 100-tick physics check. A generated recipe/template index and block-count BOM now exists at schematics/BLUEPRINT_MANIFEST.md. Existing schematic assets remain layout templates until these are implemented and tested.

- Meta-Chain recipe LUT now reads the JSON manifest; recipes with more than three independent inputs are explicitly skipped by the fixed three-input LUT (the four-input Capital Monument sequence is one such entry). The KubeJS manifest loader still registers those full recipes; the LUT is a helper, not the recipe authority.

## Corporate Management Hierarchy — Seven-Rung Delegation

Added six stateless promotion items (Crew Boss through Sovereign CEO) and Provincial Tribute; added display names/tooltips, with only the Sovereign CEO Decree glowing. Five Create recipes were added to the single JSON recipe manifest and are registered by the existing manifest loader. Promotion credentials are returned as recipe outputs where used as catalysts.

Added a separate Group 2 Corporate Hierarchy FTB Quests chapter: seven FNV-1a slug-derived promotion quests plus seven repeatable Lost Promotion Reissue quests. The branch references the specified existing chapter gates and spans Chapters 1, 2, 3, 4, 5, 7 and 9. Chapter QA kits 2–9 now include the corresponding credentials and Provincial Tribute. Static audit found 268 unique 16-character structural IDs across the chapter SNBT files, no duplicates, and balanced corporate chapter braces/brackets. No additional NPCs or pathfinding entities were introduced.

Runtime recipe registration, item display names, FTB Quests command reward, repeatability, dependency rendering, and catalyst-return behavior remain unverified. The requested Crew/Department ration operation is implemented as Create Mixing rather than Cutting/Pressing because it requires two inputs and returning the badge; a Cutting/Pressing recipe cannot safely model that returned catalyst in the current manifest loader.

Sovereign CEO recipe refinement: the one-loop assembly now deploys the Sovereign CEO Decree as the credential gate, deploys City Coin as the executive input, and presses Provincial Tribute into the Solid Fuel Pallet; the decree is returned as a reusable output. Runtime recipe reload remains pending.

## MASTER_SPEC_V1 implementation sync — 2026-12-03

Repository root now contains `MASTER_SPEC_V1.md`. Adaptive memory uses a guarded one-shot `ClientEvents.tick` wait for `Client.options`; first-world setup no longer starts Chunky. Operators can explicitly start the optional 1000-block circular pre-generation with `/bureaucracy_bench pregen`. Tooltips now cover logs, raw iron/copper, wheat, bread/Battery Mode, and the corporate promotion/tribute items. Furnace and blast-furnace guidance is non-blocking.

The canonical Markdown quest source is now 227 quests (198 chapter + 15 governance/recovery + 14 corporate). The Rust compiler accepts `@corp:`, multiple item rewards, command rewards with elevated permissions, and writes the Group 2 Corporate Hierarchy chapter. All nine chapter files plus Governance and Corporate SNBT/localization were regenerated from permanent FNV-1a slugs. Quest IDs therefore differ from the previous manually-authored IDs; existing worlds need backup/migration testing before deployment.

Added `tools/meta_chain/src/audit.rs`, invoked on every Meta-Chain run, checking KubeJS registry parity, returned manifest catalysts, all 13 paper recovery paths, banned script patterns, and unique uppercase 16-hex SNBT IDs. Added `biome.json`, `taplo.toml`, `tools/audit_all.ps1`, and `.github/workflows/audit.yml`. Rust Clippy warnings discovered in existing modules were corrected (test-only LUT fixtures, range check, test module placement, task ID check, Path argument).

Management recipes now use the optional manifest catalyst field for crew/department/governor/VP/CEO credentials and return them in outputs. Provincial imports require the Regional Governor Commission and no longer require the Plant Director Warrant. Sovereign assembly deploys the CEO Decree and City Coin, then presses Provincial Tribute; the decree is returned.

Constraints and deferred work:
- No entity-drop sweeper: `_RULES.md` explicitly forbids aggressive global item despawn.
- No `verify_all` physics implementation yet: installed KubeJS structure placement and vault inventory APIs are not documented in the local syntax reference, so do not invent them.
- Current nine NBT assets remain chunk-aligned structural templates. Manifest-per-recipe archetype generation, block-entity filters/thresholds, and redstone wiring remain outstanding. `schematics/BLUEPRINT_MANIFEST.md` now indexes schematic-enabled recipes and records block counts for the nine existing templates.
- The master spec's <=16x6x10 footprint conflicts with the project's required 16x16 / 32x32 chunk grid; the project grid wins.
- Mod lockfile cannot be populated truthfully without the shipped mods directory or verified project IDs. CurseForge project/file IDs remain unresolved.
- FancyMenu metadata updated to the requested `layout_meta` / `renderorder` fields; actual client validation remains pending.

Do not label this release `v1.0.0-audited-release-ready` until Full Static Audit, release staging with a real installed mods directory, Create/FTB Quests reload tests, FTB Chunks command tests, and in-game schematic physics tests pass.

Historical CI checkpoint (pre-cohesion): Meta-Chain Rust QA #42 (`47044067306`, code commit `8471718`) passed formatting and tests; its layout artifact was generated without installed mod JARs and is not a verified package. Full Static Audit #29 (`47044284322`, code commit `be03e913`) passed its then-current checks. They are not evidence for the current cohesion branch; see `COHESION_AUDIT_REPORT.md` for current-branch CI. Runtime Forge/Create/FTB Quests/FancyMenu tests remain unperformed.
## 2026-12-03 — Security and audit correctness pass

This entry supersedes earlier notes that described `verify_all` as absent and adaptive memory as property-style access. Current source now has an operator-only artifact-presence `verify_all`; it does not verify live quest progression or schematic physics. Adaptive memory uses method-style `OptionInstance()` accessors.

- Meta-Chain `--audit` is read-only; `--generate` / default mode run generators, and `--release` generates, audits, then packages.
- CI/local audit formatting checks are read-only. Rustfmt is applied separately, and Clippy now runs on Meta-Chain, offline validator, and native kernel.
- `solve_supply_grid` is `unsafe extern "C"` for Rust callers because it accepts and dereferences a raw pointer; the exported C symbol/ABI is unchanged.
- Semgrep CE scan on `ee5f025` ran 276 rules over 83 files and reported zero findings after all third-party GitHub Actions were pinned to immutable commit SHAs. The workflow now pins Semgrep 1.188.0 and uses `--error` so future findings fail the security job. CodeQL Actions, JavaScript/TypeScript, and Rust analyses all passed and uploaded SARIF on that head; alert inventory was not independently queried.
- Windows sync CI now includes PSScriptAnalyzer 1.25.0. It has no analyzer errors; console-output, ShouldProcess, and naming warnings remain. `sync_pack.ps1` now has a UTF-8 BOM for Windows PowerShell 5.1.
- Save backups use a temporary ZIP and publish only after compression succeeds; active Java processes trigger a warning that the backup may not be a consistent save snapshot.
- Alibaba Open Code Review was inspected but its `ocr` CLI was not executed in this environment. Semgrep, CodeQL, Rustfmt, Clippy, Biome, PSScriptAnalyzer, and manual review were used instead.

On `0c5655e`, Full Static Audit, Meta-Chain QA, Windows PowerShell parser/PSScriptAnalyzer/EXE build, Semgrep, and all CodeQL analysis jobs passed. Static checks do not replace Forge 1.20.1 runtime acceptance. Do not call the pack release-ready until recipes, quests, FTB Chunks, Villager Workers, schematic physics, sync rollback, and launcher behavior are validated in the target instance.


Smart Sync follow-up: `tools/tests/sync_gpu_rollback.tests.ps1` now deterministically verifies unique-best launcher auto-selection, equal-score candidates invoking the picker and honoring the user's selection, and cancellation leaving sync state untouched. The Windows tooling workflow runs these tests under Windows PowerShell 5.1. See `SMART_SYNC_DISCOVERY_TESTS.md`. The native WinForms UI and real credentialed GitHub access remain unverified.

Release-packager hardening: `tools/meta_chain/src/release.rs` now validates Modrinth-returned filenames as cross-platform safe `.jar` basenames, rejecting traversal, colon/alternate-stream syntax, Windows-invalid punctuation, reserved device stems, control characters, trailing dot/space and case-insensitive collisions. Seven offline tests cover unsafe names, traversal, duplicate names, local fallback, atomic activation rollback, successful replacement and Unix symlink refusal. README now correctly documents fail-closed behavior: release staging requires an explicit or discovered non-empty installed `mods/` directory; no dependency-empty package is emitted. Actual release build and launcher import still require the user's real mod inventory. Details: `RELEASE_PACKAGE_FILENAME_SAFETY.md`.

 
Release-mode ordering was hardened: `--release` now resolves and hashes the explicit/discovered non-empty `mods/` inventory before any Meta-Chain generator writes generated outputs, then passes the prevalidated inventory into packaging. Two `main.rs` tests cover missing-inventory fail-before-mutation and successful non-empty JAR preflight. See C-052 in `COHESION_AUDIT_REPORT.md`.


Smart Sync archive security: replaced `.NET ExtractToDirectory` with `Expand-SafeArchive` in `tools/sync_pack.ps1`. It rejects traversal/absolute/drive/backslash paths, Windows-invalid/reserved path segments, duplicate/case-colliding names and symlink entries, enforces 512 MiB per-file / 1 GiB total expanded limits, and requires one repository root. This executes before save backup/snapshot/deployment copying. Windows PowerShell 5.1 CI passed nine synthetic ZIP archive scenarios; see `SMART_SYNC_ARCHIVE_SECURITY.md`. Interactive UI and credentialed GitHub access remain open.


## 2026-12-04 — Current static verification checkpoint

The current implementation head `e29da4ba5684640a85276d27e78def7098f890b9` passed all seven PR workflows: Full Static Audit, Meta-Chain Rust QA, Windows Tooling Tests, Build Bureaucracy Sync EXE, Native Kernel Release Build, Meta-Chain Disposable Generation Review, and Security and Code Review. The Full Static Audit includes the offline validator, Biome, Taplo, Rust formatting/check/Clippy/tests, and native-kernel formatting/tests. The disposable generation workflow ran the generator and the read-only structural audit; generated templates remain structural scaffolds, not working Create machines.

The WIP checklist records 277 of 358 items complete (77.4%), with 81 remaining. The 4–10 GB heap remains an explicit player-selected launcher setting (README + `_RULES.md`). The current static/tooling/security CI suite passed on implementation head `e29da4ba`.

Release staging remains blocked because no verified, non-empty installed `mods/` inventory is available. The remaining critical acceptance work requires a real Forge 1.20.1 instance and exact mod JARs: recipe reload, FTB Quests Edit Mode and progression, Villager Workers food strike/recovery, four FTB Chunks claims, Schematicannon printing and Create machine commissioning, multi-train circuit tests, and live UI/resource-pack validation. Hardware-dependent memory, backup/restore and MSPT/GC/VRAM benchmarks also remain open. Do not infer any of these from static CI.


## 2026-12-04 — DEVKIT-assisted evidence tooling review

Read `tanushgargjanuary-bot/Agent-Universal-Devkit` using its read-only cross-repository resource guidance. Applied its Mini-PRP planning, scientific debugging, triple-pass audit, provenance discipline, and universal/software-engineering/game-simulation quality rubrics. DEVKIT's registry snapshot did not register this modpack; its catalog had no Forge/KubeJS-specific resource and all nine native knowledge entries were drafts. No external code, dependency, or unverified Minecraft API was imported.

Runtime evidence scope is now explicitly limited to direct/top-level `mods/*.jar` files. Nested Forge Jar-in-Jar metadata (`META-INF/jarjar/metadata.json`) and the fully resolved transitive dependency graph are not inspected. Maven/Forge version ranges are preserved but not evaluated. Two WIP tasks track bounded Jar-in-Jar traversal and resolver-backed dependency-range verification. A complete inventory is not gameplay acceptance or full loader dependency closure.

Latest implementation code head: `f4256c93283fe0253a13b063b33c96e6091972d0`. Full Static Audit (`47319475197`), Windows Tooling Tests (`47319475225`), and Security and Code Review (`47319475237`) passed. The JSON output explicitly marks top-level dependency scope, unimplemented Jar-in-Jar inspection, and unevaluated version-range semantics. Final documentation synchronization must be revalidated before merge.


## 2026-12-04 — Runtime evidence pipeline merged

PR #2 was squash-merged into `main` at `d162af5386e91fd33527f0e44f23b4e5c0880eda`. The final PR head `900d6a2842069bae044f25ca3ff0afb6b2cb7ba2` passed Full Static Audit (`47320149131`), Windows Tooling Tests (`47320149240`), and Security/Code Review (`47320149177`). On the merge commit, Full Static Audit (`47320837685`) and Security/Code Review (`47320837748`) also passed.

The evidence collector reports direct/top-level JAR scope, Jar-in-Jar inspection as not implemented, and dependency version-range semantics as not evaluated. Two backlog tasks remain for bounded nested-JAR inspection and resolver-backed version checking. Do not treat the tool as a full dependency graph resolver or as Forge gameplay acceptance.
