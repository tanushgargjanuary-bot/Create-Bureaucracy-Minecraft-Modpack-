# Repository Cohesion Matrix

**Default branch:** `main`  
**Latest upstream main checked:** `25c452cec216a59c33f1526ffbed8f4f681b8dda` (2026-12-13; includes PR #5 repository standards and Dependabot PRs #6–#9).  
**Previous cohesion branch:** `cohesion/full-repository-audit`, merged in PR #1.  
**Purpose:** current cross-system status and canonical ownership. Source implementation, static validation and runtime acceptance are tracked separately.  
**Latest observed main CI:** Full Static Audit run `48853807274` failed at Meta-Chain audit because README Civic Edict duration text was missing; Security and Code Review run `48853807130` had two blocking Semgrep findings; all four CodeQL language scans passed; Build Bureaucracy Sync EXE run `48853807396` passed. The handoff-refresh PR #10 adds the README Edict correction and Dependabot seven-day cooldown fixes; its CI is pending. The earlier PR #4 checks remain historical evidence only. Static/tooling checks do not prove Minecraft runtime acceptance.  
**Recent merged PRs:** #5 repository standards; #6–#9 GitHub Actions dependency updates; PR #4 remains the Jar-in-Jar inventory implementation.  
**Checklist snapshot:** 280 checked / 82 unchecked / 362 total (77.3%); checklist completion is not runtime or release completion. No tracked `mods/` directory or JARs exist at the audit snapshot; no verified mod lockfile / CurseForge IDs are available. See [`AGENT_HANDOFF.md`](AGENT_HANDOFF.md) for the next-agent starting point.
## Status definitions

- **Implemented + statically verified:** deterministic source-level checks cover it and pass.
- **Implemented, runtime validation pending:** source/config exists; exact Forge/mod runtime not verified.
- **Partially implemented:** only a subset of the requirement exists.
- **Not implemented:** no implementation exists.
- **Blocked by missing evidence/environment:** requires exact installed mod/API/JAR evidence or a live game.
- **Intentionally excluded:** prohibited by a higher-priority project rule.

## Cross-cutting architecture

| System | Canonical owner | Consumers/generated outputs | Current status | Remaining acceptance |
|---|---|---|---|---|
| Project gameplay/platform rules | `_RULES.md` | All gameplay, scripts, configs, blueprints | Implemented as normative specification | Verify exact installed mod compatibility in Forge |
| Master implementation spec | `MASTER_SPEC_V1.md` | KubeJS, manifest, quest compiler, audit | Implemented as normative specification; subordinate to conflicting safety rules | Close listed implementation gaps without inventing APIs |
| Custom Create processing recipes | `config/bureaucracy/recipes_manifest.json` | `manifest_loader.js`, recipe LUT, blueprint index | Implemented, runtime validation pending (65 entries); audit locks total manifest count at 65, checks 45 Chapter 1 recipes/43 cutting entries, verifies Chapter 3 City Coin/Brass catalyst contracts and KubeJS smoker dispatch via `event.smoking` | Reload all 65 recipes in exact installed Create/KubeJS build; validate serializer output counts, catalyst return and sequenced assembly; mod inventory/version still not verified |
| Chapter 1 Create recipe baseline | `CHAPTER1_CREATE_RECIPE_BASELINE.md`, `chapter1_2_gates.js`, `manifest_loader.js` | Pinned upstream Create 6.0.8 reference for raw iron/copper crushing+splashing and wheat milling; static check enforces furnace gates and the 45-entry Chapter 1 recipe contract | Reference baseline only; no verified local mod JAR inventory | Run exact installed Forge/Create/KubeJS recipe reload and inspect KubeJS logs; audit all other mod/datapack bypasses |
| Quest definitions | `config/bureaucracy/Quests.md` | Rust quest compiler | Implemented; 227 canonical entries | Validate FTB Quests 1.20.1 Edit Mode and live progression |
| Custom item registry | `kubejs/startup_scripts/01_custom_items.js` | Recipes, quests, tooltips, language, kits | Implemented, runtime validation pending | Confirm every ID exists and names render in Forge |
| First-join onboarding | `kubejs/server_scripts/auto_setup.js` | Starter kit and FTB Chunks claim flow | Implemented, runtime validation pending | Verify book/wrench/emerald/bread delivery, idempotency, inventory-full handling, and exact FTB Chunks 2x2 claim behavior |
| Runtime integrity command | `kubejs/server_scripts/dev_benchmark.js` | Item registry, recipe manifest, generated schematics, generated FTB Quests files | Implemented, runtime validation pending | Run `/bureaucracy_bench verify_all` after generating schematic NBT; separately test live quest progression and schematic physics |

| Generated FTB Quests | `tools/meta_chain/src/quest_compiler.rs`, `tools/meta_chain/src/audit.rs` | Nine chapter SNBT, Governance, Corporate, localization; 227 permanent slug-derived quest IDs | Generated and statically audited; all 227 slug→FNV ID→localization mappings pass | FTB Quests Edit Mode, live rewards/commands, existing-world progress migration and restart acceptance |
| Existing-world quest ID migration | `FTB_QUEST_ID_MIGRATION.md`, `tools/meta_chain/src/audit.rs` | Deterministic permanent IDs and 227-entry slug mapping are tested; backup, mapping and duplicate-world migration protocol documented | No save converter is implemented; inspect the exact FTB Quests save format and test a complete duplicate world before any real migration |
| Static audit | `tools/meta_chain/src/audit.rs` + `tools/meta_chain/src/main.rs` | CI and local runner | `--audit` is read-only. Latest main run `48853807274` failed only at the README Civic Edict duration contract; this branch adds the missing accurate 60-minute documentation. Latest Semgrep run `48853807130` found missing seven-day cooldowns in both Dependabot ecosystems; this branch adds `cooldown.default-days: 7` to pip and GitHub Actions. CodeQL Actions/Rust/Python/JS-TS and Sync EXE passed on the observed main snapshot. Verify the new PR workflows before merge. | Keep runtime acceptance separate; current source tree has no mod JAR inventory and no live Forge acceptance |
| Offline repository validator | `tools/validator/` | Full Static Audit CI and `tools/audit_all.ps1` | Six unit fixtures cover quoted SNBT strings, malformed strings, duplicate IDs, unresolved dependencies, Create block limits, and oversized PNG warnings; Full Static Audit passed on main snapshot `ed523560`. | Preserve the validator's documented heuristic limits; this is not a Forge runtime test |
| VRAM squasher and mesh culler | `tools/meta_chain/src/vram.rs`, `tools/meta_chain/src/mesh.rs` | `kubejs/assets/`, `resourcepacks/`, and custom block models | Nine new fixture tests cover aspect-ratio bounds, nearest-neighbor pixels, no-op handling, six-direction culling, configured-face preservation, border preservation, and malformed JSON; Meta-Chain QA passed on code head `2a775d6` | Visual output still requires target-client review; do not treat geometric culling heuristics as runtime certification |
| Experimental native kernel | `tools/native_kernel/` | Rust tests; no gameplay caller/JNI bridge | Formatting, tests and Clippy pass on latest validated snapshot; raw-pointer exported entrypoint is now `unsafe extern "C"` on the Rust side | Build target cdylibs and review ABI/lifetime contract before any JNI integration |
| Structural schematic templates | `tools/meta_chain/src/schematics.rs` | `schematics/*.nbt`, `BLUEPRINT_MANIFEST.md` | Nine structural templates carry Smart Halt placement markers; commissioning steps document 95% stop / 75% restart, Clutch and `!! OUTPUT FULL !!`; tests assert all nine scaffolds, Chapter 1 16x16 footprint, and unique in-bounds blocks | Still not working Create contraptions: FTB Chunks origin alignment, block-entity filter/threshold/display text, actual redstone wiring, Schematicannon print and physics need Forge runtime commissioning; no per-recipe archetypes yet |
| Windows sync workflow | `tools/sync_pack.ps1` | Instance deployment, rollback snapshots, saves ZIP backups, latest.log scan | PowerShell 5.1 parser, PSScriptAnalyzer 1.25.0 and launcher build pass; analyzer reports style/ShouldProcess/BOM/naming warnings but no errors | Verify ZIP restore, retention, config overlay preservation, and error-scan behavior in a real launcher instance; close Minecraft/server before relying on a live-save backup |
| Java 21 JVM profile | `config/jvm_args_java21.txt` | Launcher-imported ZGC flags; README limitations | Implemented, runtime validation pending | Benchmark startup, memory commitment, GC pauses, and stability on target hardware; not a zero-pause guarantee |
| Procedural custom item textures | `tools/meta_chain/src/assets.rs` | `kubejs/assets/kubejs/textures/item/*.png` | Meta-Chain generator integration tests cover registered-item PNG creation, 16x16 output and preservation of authored textures | Run generator in the local pack build, verify KubeJS item loading and inspect each icon in the target Forge client |
| Release packaging | `tools/meta_chain/src/release.rs`, `RELEASE_PACKAGE_FILENAME_SAFETY.md` | `dist/curseforge`, `dist/modrinth`, generic package; Modrinth basenames reject path/drive/ADS/Windows-invalid/reserved names and duplicate names | Meta-Chain QA #116 tests passed; fail-closed missing/empty mods checks remain. Eight release.rs offline tests cover remote/local filename safety, traversal, case-insensitive collisions, local fallback, atomic replacement rollback and Unix symlink refusal; two main.rs tests prove release preflight rejects missing inventory before touching repository outputs and accepts a non-empty JAR directory. | Supply verified mod inventory; run release staging and import-test packages; CurseForge IDs remain unavailable |
| Runtime environment evidence | `tools/runtime_inventory.py`, `tools/test_runtime_inventory.py`, `tools/run_python_tests.ps1`, `RUNTIME_EVIDENCE_PIPELINE.md` | Local launcher instance; JSON evidence report | Implemented + statically verified; schema v2. Captures Forge/Minecraft fingerprint, top-level JAR SHA-256 and metadata, plus recursively bounded inspection of explicitly declared Jar-in-Jar archives. Embedded mod metadata is isolated in `embedded_mod_candidates`; it is not confirmed loaded. PR #4 head `b695e2c` passed Full Static Audit, Windows Tooling Tests (47 Python tests), CodeQL aggregate/Rust/Python/Actions/JavaScript-TypeScript, and Semgrep. | Capture real client/server inventories; capture Forge's actual JarSelector selections and evaluate dependency ranges using Forge-grounded evidence; then run separate gameplay acceptance. Jar-in-Jar selection and version-range semantics remain `not_evaluated`. |
| Current status | This matrix + top of `WIP.md` | README overview | WIP snapshot: 280 checked / 82 unchecked (362 total; 77.3%). Main checked at `25c452c` includes PR #5 and Dependabot PRs #6–#9. Latest Full Static Audit failed on missing README Edict duration text; Semgrep reported two blocking findings; CodeQL scans passed. No `mods/` directory/JARs or complete verified mod lockfile; quest SNBT exists but has no live Forge acceptance. | Refresh after CI and release evidence changes |
| Historical development log | `_AI_SYNC.md` | Contributor context | Historical record | Add dated notes; do not use old pending statements as current truth |

## Chapter and progression status

| Area | Current implementation | Status | Open work |
|---|---|---|---|
| Chapter 1 — Outpost | Starter kit, manual-building gate, 45-entry wood/food manifest contract, raw ore furnace gate, guidance, quests | Partially implemented; source contracts and generated quest artifacts statically verified | 43 cutting entries and outputs, 45 Chapter 1 recipe contract, 65 total manifest count, vanilla bypass gates and Create raw-ore/wheat baseline documented. Still needs clean server reload, exact mod versions, first-login runtime, Villager Workers strike/recovery, full installed-mod/datapack bypass audit, five-worker production loop and FTB Quests Edit Mode validation |
| Chapter 2 — Hamlet | Water-wheel quest progression, Schematicannon charter recipe, structural bakery template | Partially implemented | Full agriculture/water-wheel production, Schematicannon and template runtime validation |
| Chapter 3 — Town | Blank Scrip recipe, City Coin Sequenced Assembly, Brass Permit mixing catalyst, quests | Implemented, runtime validation pending | Automated paper/ink chain and recipe reload/sequence validation |
| Chapter 4 — Factory District | Boiler License Steam Engine crafting gate, quests, structural steam template | Partially implemented | Verify assembled Level 9 engine; complete factory failsafes and runtime behavior |
| Chapter 5 — Railway Boom | Railway Charter Train Controls gate, Track Sequenced Assembly, quests | Partially implemented | Starter ore depletion, full scheduled freight routes, chunk-boundary tests and runtime validation |
| Chapter 6 — Bureaucracy | Freight pallets/crates, books sequence, Item Vault charter, optional Tom's Storage terminal gate | Partially implemented | Cake supply chain and full digital-storage integration; runtime validation |
| Chapter 7 — Metropolis | Track-signal gate, alloy pallet compression, quests and charter | Partially implemented | Multi-train logistics, scheduling, remote depot wake/sleep and live chunk-loading tests |
| Chapter 8 — Megalopolis | Solid-fuel pallet, mandate and remote-depot structural template, quests | Partially implemented | Chunk-sized deployment at scale, 100+ worker/citizen support and live fail-safe tests |
| Chapter 9 — Capital | Four-loop Monument Core sequence, fuel pallet, sovereign edict, structural monument template | Partially implemented | Monument-scale Rotational Force/Heat network and throughput/physics validation |
| Governance & Recovery | 15 canonical quests; 13 catalyst recovery checks; repeatable governance shop | Implemented, runtime validation pending | Validate quest rewards, repeatability, dependencies and item availability |
| Corporate hierarchy | Seven rungs, five manifest recipes, seven paper reissues, +8 FTB Chunks command reward | Implemented, runtime validation pending | Validate recipes, catalyst return, FTB Quests Group 2, command permissions and +8 slot behavior |

## Shared systems and safety

| System | Canonical owner | Status | Remaining work |
|---|---|---|---|
| NPC/pathfinding policy | `_RULES.md`, KubeJS audit | Intentionally constrained: no custom pathfinding NPCs; MineColonies is banned. Meta-Chain and offline validator reject pathfinding API patterns. | Keep Villager Workers behavior native; verify exact installed mod build |
| Villager Workers Battery Mode | Installed Villager Workers mod + `_RULES.md` | Blocked by installed-mod evidence | Verify native food strike/resume and no progress loss in exact mod version; do not script it in KubeJS |
| Raw ore economic barrier | `chapter1_2_gates.js`, Create defaults, `_RULES.md` | Partially implemented | Validate crushing/washing and audit all recipe/datapack bypasses |
| Smart Halt | `_RULES.md`, `tools/meta_chain/src/schematics.rs`, `schematics/BLUEPRINT_MANIFEST.md` | Commissioning standard documented and nine-template placement scaffold statically tested; still not configured in NBT | Configure output-vault filter, 95% stop / 75% resume, Clutch wiring, Display Link/Board exact warning text and verify stop/resume in Forge |
| Trash disposal | `_RULES.md` | Intentionally no global deletion; allowlist design required | No broad sweeper; any future disposal route must be explicit Brass Funnel allowlist and runtime-tested |
| Adaptive client memory | `adaptive_memory.js` | Implemented, runtime validation pending | Validate Client.options readiness and profile behavior on Forge client |
| Player guidance | `ui_tooltips.js`, `player_guidance.js` | Implemented, runtime validation pending | Validate tooltips, localization and action-bar event signatures |
| First-world setup | `auto_setup.js` | Implemented, runtime validation pending | Verify FTB Chunks command syntax and 2x2 claim; Chunky remains operator-only |
| Performance configs | `config/*.toml/json`, `_RULES.md` | Implemented, runtime validation pending | Verify option keys and mod compatibility on target client/server |
| Optional host tuning | `tools/infrastructure/optional_extreme_tuning/` | Experimental/optional | Test only on target host; never make mandatory gameplay dependencies |
| Windows sync engine | `tools/sync_pack.ps1`, `tools/sync_launcher/Program.cs` | PowerShell 5.1 parser + launcher build passed in #49 on the CI-validated commit; runtime validation pending | Test actual PowerShell 5.1 execution, launcher discovery, rollback and GPU integration |
| FancyMenu | `config/fancymenu/customization/title_screen_layout.txt` | Layout text exists; exact FancyMenu v3 syntax and rendered title screen are not validated; no screenshot evidence | Test on the exact installed client, capture title-screen evidence and confirm fallback on missing/disabled FancyMenu |
| Mod lockfile / distributable mod set | No tracked `mods/` directory or JARs; no verified complete lockfile / CurseForge project/file IDs | Blocked by missing evidence/environment; repository is not a self-contained playable pack | Capture the actual intended mod set, resolve exact versions and dependencies, verify launcher identifiers and import-test both exports |

## Additional v1.0.0 implementation-prompt delta

The uploaded v1.0.0 prompt introduces requirements that are not all present in the current repository. Track them separately from the existing cohesion fixes; do not silently treat them as implemented.

| Requested system | Repository evidence | Status | Safe next action |
|---|---|---|---|
| Ferium downloader and verified Modrinth/CurseForge lockfile | No `mods_lock.json`, Ferium profile, or downloader exists in the tracked tree. No installed mod inventory or verified CurseForge project/file IDs are supplied. | Blocked by missing evidence/environment | Inventory the actual shipped JARs and verify project/version identifiers before generating a lockfile or downloader. |
| Distant Horizons 48-chunk preset and LinearReader Zstd conversion | No `DistantHorizons.toml`, `linearreader-common.toml`, or conversion-backup workflow exists. | Not implemented; runtime/config schema evidence required | Verify exact mod builds and config keys first; test conversion and rollback on a disposable world copy before enabling. |
| Java 21 Generational ZGC preset | `config/jvm_args_java21.txt` contains optional Java 21 Generational ZGC flags. | Implemented as an opt-in launcher profile; not benchmarked or runtime-validated | Import only on Java 21 and benchmark on target hardware; do not describe ZGC as zero-pause. |
| EMI transitional-item hiding and information pages | No `kubejs/assets/emi/index/stacks/hidden.json` or EMI info JSON exists. | Not implemented | Validate the exact EMI 1.20.1 resource schema, then generate these from canonical recipe/item data and audit parity. |
| Procedural custom-item texture generator | `tools/meta_chain/src/assets.rs` parses registered item IDs and deterministically creates missing 16x16 RGBA PNG icons while preserving authored textures. | Generator implemented, but generated PNGs are not present in the tracked tree snapshot; visual delivery is incomplete until generated outputs are packaged and inspected | Generate all registered icons, verify resource locations/texture stitching, inspect in target client and retain authored texture overrides |
| Corporate promotion celebrations | No dedicated `promotion_feedback.js` exists. The hierarchy items and quest data exist, but live event signatures are unverified. | Not implemented; runtime API evidence required | Confirm KubeJS/FTB XMod event signatures in the installed build before adding event handlers. |
| Bench commands | `dev_benchmark.js` contains `kit`, `pregen`, and operator-only `verify_all`; `verify_all` checks item/manifest references and generated quest/schematic artifact presence. | Implemented as a static artifact-presence check; not a physics/progression test | Verify it in Forge and retain the explicit distinction between artifact checks and live Create/FTB Quests behavior. |
| First-login kit and FTB Chunks claim | `auto_setup.js` grants the requested FTB Quests book, wrench, 2 emeralds, and 16 bread under `bureaucracy_starter_given`; same script handles FTB Chunks claims. `starter_kit.js` is a non-executing compatibility placeholder. | Implemented, runtime validation pending | Verify first-login delivery/idempotency/inventory-full behavior and FTB Chunks command syntax plus actual 2x2 footprint. |
| Adaptive-memory option API | `adaptive_memory.js` uses `options.renderDistance()`, `simulationDistance()`, and `entityDistanceScaling()` `OptionInstance` accessors, guarded by a one-shot `ClientEvents.tick` handler. | Source updated; exact client API and behavior remain runtime-pending | Verify on the exact Forge 1.20.1 client; do not introduce ongoing tick polling. |
| Global entity sweeper | The uploaded prompt requests `ServerEvents.tick` sweeping, while `_RULES.md` explicitly prohibits gameplay `ServerEvents.tick` polling and the cohesion policy excludes global item deletion. | Intentionally excluded | Do not implement; retain only explicitly designed, player-controlled disposal mechanisms allowed by `_RULES.md`. |

| Security and code-review scans | `.github/workflows/security-review.yml` runs CodeQL for GitHub Actions, JavaScript/TypeScript, and Rust, plus Semgrep Community Edition; the Semgrep SARIF report is uploaded as an artifact. Third-party Actions are SHA-pinned. | Semgrep is pinned to 1.188.0 and uses `--error` so findings fail CI. Latest scan on `ee5f025`: 276 rules across 83 files, 0 findings; CodeQL Actions, JavaScript/TypeScript and Rust jobs all passed and uploaded SARIF. GitHub alert inventory was not independently queried. | Review any later scanner alerts before release; keep dependencies pinned. |

## Known normative conflict decisions

1. **Global item despawn:** excluded. `_RULES.md` forbids aggressive global item-despawn logic; do not implement the older broad cleanup request.
2. **Schematic dimensions:** use 16x16 or 32x32 chunk-aligned footprints. This `_RULES.md` constraint overrides the conflicting 16x6x10 dimension request in the master spec.
3. **Runtime APIs:** do not implement `verify_all`, structure placement, vault inspection, or other runtime features until exact APIs are confirmed against installed Forge/KubeJS/Create versions.
4. **Release metadata:** no fabricated mod lockfile, CurseForge project/file IDs, or complete modpack manifest without source evidence.
5. **Edict duration:** code and project rules use 72,000 ticks (60 minutes) for timed effects; Saturation is instantaneous. Documentation must not call these 3-hour effects.

## Audit execution contract

- Meta-Chain `--audit` performs read-only checks against committed outputs and does not run generators.
- Meta-Chain `--generate` (or the backwards-compatible no-argument mode) regenerates assets, schematics, recipe lookup data, and quest SNBT before auditing.
- Meta-Chain `--release` performs generation, audit, then release staging; it still requires an explicit non-empty installed mods directory.
- CI formatting steps are checks only; they must not run `cargo fmt` in write mode before `--check`.

## Acceptance boundary

Passing Rust/JavaScript/TOML static checks proves repository consistency only. It does not prove Create recipe registration, FTB Quests runtime behavior, Villager Workers behavior, FTB Chunks commands, FancyMenu parsing, schematic physics, or Windows launcher integration.


## Latest implementation batch (2026-12-03)
- First-join delivery is centralized in `auto_setup.js`; the legacy `starter_kit.js` no longer grants a second, conflicting kit.
- `/bureaucracy_bench verify_all` now checks registry/manifest parity and the presence of generated schematic and quest artifacts. It explicitly does not certify live quest progression or Create physics.
- Adaptive memory uses the Minecraft 1.20.1 method-style `OptionInstance()` accessors and its unused tick callback argument is explicitly marked.
- Meta-Chain `--audit` is read-only; generators run only under `--generate`, the compatibility default, or `--release`.
- Rust `cargo fmt --check` is non-mutating, Clippy runs across all three Rust crates, and native raw-pointer FFI is marked `unsafe` for Rust callers.
- Third-party GitHub Actions are SHA-pinned. Semgrep CE reported zero blocking findings and CodeQL Actions, JavaScript/TypeScript, and Rust analyses all completed successfully on implementation head `e29da4ba`.
- Windows sync CI runs PowerShell 5.1 parser validation, PSScriptAnalyzer 1.25.0, and launcher compilation. No PSScriptAnalyzer errors; expected style and API-design warnings remain.
- Save ZIPs are first written to a temporary file and only published after successful compression; an active Java process triggers a consistency warning.
- Latest fully verified implementation snapshot `e29da4ba5684640a85276d27e78def7098f890b9` passed all seven PR workflows: Full Static Audit, Meta-Chain QA, Security and Code Review, Windows tooling, sync EXE, native-kernel release build and disposable generation review.


## Late-game recipe and Corporate Hierarchy contracts

- Static audit now locks 18 Chapter 4–9 and management manifest recipe contracts: Chapter 4 pressing/splashing, Chapter 5 track sequence, Chapter 6 64:1 ore/ration freight and book assembly, Chapter 7 alloy pallet round-trip, Chapter 8 fuel pallet round-trip, Chapter 9 four-loop Monument Core, and all five corporate management recipes.
- Sequenced assembly checks enforce transitional item, loop count, stage order, per-stage machine, and exact stage inputs; these are source/manifest guarantees, not a substitute for Create runtime serialization or assembly tests.
- Management recipe checks enforce Crew Boss and Department Manager credential returns, Regional Governor Commission return, VP Council Charter return, and Sovereign CEO Decree return.
- Corporate Hierarchy static checks lock seven rung order, cross-chapter prerequisites, costs, reward credentials, the Regional Governor elevated-permission command, and all seven repeatable paper reissues.
- Canonical Corporate Hierarchy coin tasks are 500, 2,500, 15,000, and 50,000 City Coins. The previously recorded 25,000 / 50,000 / 100,000 figures were stale backlog text; the static audit now guards the current canonical values. Earning rate and player-facing balance remain open.
- Runtime acceptance remains open for recipe reloads, Create assembly consumption/catalyst returns, FTB Quests Edit Mode, FTB Chunks command semantics, and real-world progression playability.


## Quest compiler hardening and recipe LUT coherence

- The canonical quest compiler now validates permanent slug namespaces and Chapter 1–9 numbering, lowercase identifier tokens, non-empty titles, item namespace/count syntax, required tasks/rewards, unique dependency declarations, self/missing/cyclic prerequisites, slash-prefixed command rewards, unique command/permission/repeatability fields, and explicit boolean values.
- Elevated-permission rewards require an attached command. The Corporate Hierarchy static contract additionally locks the Regional Governor's exact FTB Chunks command and `elevate_perms: true`.
- Quest generation preserves expected task semantics: repeatable tasks set `consume_items: false`; non-repeatable tasks set `consume_items: true`. FTB Quests Edit Mode and actual command execution remain unverified.
- Compiler regression tests cover parser failure cases, dependency-graph errors, command reward constraints, explicit booleans, positive item counts, and generated repeatable/non-repeatable consumption fields.
- The Sovereign CEO sequenced assembly now declares its three external ingredients in the manifest base-input list: Provincial Tribute, Sovereign CEO Decree, and City Coin. Its returned Decree is also marked as a catalyst.
- The integer LUT builder de-duplicates a catalyst already present in a recipe's declared inputs, preventing the Sovereign CEO Decree from counting twice toward the helper's three-input limit. The helper still skips recipes with more than three distinct inputs; it is not runtime recipe authority.
- These checks are source/compiler guarantees. They do not establish exact Create sequenced-assembly serializer behavior, successful Forge reload, or FTB Quests in-game correctness.


## Latest source-level integration — 2026-12-03

| System | Canonical owner | Current status | Remaining acceptance |
|---|---|---|---|
| Chapter 1 worker food/upkeep loop | `CHAPTER1_WORKER_FOOD_LOOP.md`, native Villager Workers/Recruits, Chapter 1 Create manifest | Source-level design only: Crop Farm/Storage Area → Create mill/wash/smoke → bread buffer → native upkeep source; no KubeJS worker AI | Confirm installed JAR versions, native upkeep UI, five-worker throughput, food-strike/recovery and queued-work preservation in Forge |
| Chapter 2 agriculture | `CHAPTER2_AGRICULTURE_BASELINE.md`, `config/bureaucracy/Quests.md`, generated Chapter 2 SNBT/localization | Create 6.0.8 source reference; nine quest item requirements synchronized; Rust audit verifies source/generated/localization parity | Confirm exact installed Create JAR, water-wheel power, moving Harvester/Plough behaviour, millstone output and FTB Quests Edit Mode |
| Chapter 1 plank gate | `chapter1_2_gates.js`, `tools/meta_chain/src/audit.rs` | Vanilla-shaped plank crafting removal is namespace-scoped; static audit rejects unrestricted output-only removal | Inspect installed third-party mod/datapack recipes for progression bypasses |


## Backlog batch 26–50 — source-level integration

| System | Canonical owner | Current status | Remaining acceptance |
|---|---|---|---|
| Chapter 4–6 milestone tasks | `config/bureaucracy/Quests.md`, generated Chapters 4–6 SNBT, `en_us.snbt`, `tools/meta_chain/src/audit.rs` | 20 key task item/count pairs synchronized; static Rust audit validates canonical title/task, generated SNBT item/count, and localization | FTB Quests Edit Mode, recipe reload, Level 9 Steam Engine structure, configured Smart Halt thresholds, rail operation, freight logistics and Edict behavior |
| Optional Tom's Storage terminal | `kubejs/server_scripts/chapter6_logistics.js`, `tools/meta_chain/src/audit.rs` | Optional gate remains behind `Platform.isLoaded('toms_storage')`; terminal ID corrected to `toms_storage:storage_terminal`; static audit rejects the legacy `ts.storage_terminal` spelling | Verify the exact installed 1.20.1 Forge JAR, recipe reload, Charter catalyst retention and in-game terminal access |
| Meta-Chain execution safety | `.github/workflows/meta-chain-copy-review.yml` | Generates on an ephemeral clean checkout, captures changed paths/patch/diffstat and uploads review tree; it never commits generated output | Review the uploaded PNG/model/SNBT/LUT artifacts manually before accepting any generation changes |
| Native kernel binary checks | `.github/workflows/native-kernel-release.yml` | Release cdylib build/ELF export inspection for Linux x64 and PE/export inspection for Windows x64 | Windows CI still must pass; no JNI integration until profiling demonstrates a bottleneck; macOS/ARM are not declared pack release targets |
| Performance-mod compatibility research | `BATCH_26_50_EXECUTION_LOG.md` | Public availability and dependency caveats recorded for Radium Re-Reforged, Recipe Essentials and LinearReader | Exact pack dependency/mixin compatibility, world backup/restore, runtime benchmarks and supported JAR inventory |
| Host and JVM performance | `_RULES.md`, `BATCH_26_50_EXECUTION_LOG.md` | No speculative JVM flags or host tuning were enabled | CPU/IRQ/timer/GPU/RAM-disk measurements and GraalVM/AppCDS compatibility on the target host |


## Backlog batch 51–75 — source-level integration

| System | Canonical owner | Current status | Remaining acceptance |
|---|---|---|---|
| Meta-Chain NBT scanner | `tools/meta_chain/src/recipes.rs` | Scanner distinguishes executable template interpolation from inert template text; regression fixtures cover multiline inline-NBT Item.of and multiline `.withNBT()` chain. Rust formatting/tests passed on implementation commit. | Add any additional custom helper APIs discovered in the exact runtime; full audit and fresh Meta-Chain generation pass must remain green |
| Windows GPU guard | `tools/infrastructure/optional_extreme_tuning/gpu_guard.ps1`, tests and `windows-tooling-tests.yml` | Guard uses injectable adapter query, fail-closed behavior and no-overwrite disabled-file handling; six mocked Windows PowerShell 5.1 scenarios pass | Real GPU/CIM behavior and Nvidium load compatibility on target client; add explicit restore command only if it becomes a supported requirement |
| Chapter 6 Charter-first progression | `Quests.md`, generated Chapter 6 SNBT/localization, `audit.rs` | Storage Charter unlocked after Book milestone; Item Vault quest now depends on Charter quest. 24-entry task parity check also covers Precision Mechanism optional-terminal and cake tasks | FTB Quests Edit Mode, catalyst retention and full Chapter 6 Forge playthrough |
| Chapter 6 cake / digital storage | `CHAPTER6_CAKE_AND_STORAGE_INTEGRATION.md`, Chapter 6 quest source | Vanilla cake recipe and Mechanical Crafter buffer layout documented; no duplicate cake recipe. Tom's Storage remains optional; Charter-first path is mandatory | Prove empty-bucket remainders, 32-cake buffer, distribution, connector topology, chunking and restart persistence in exact installed JARs |
| Chapter 7 train wake/sleep | `CHAPTER7_TRAIN_WAKE_SLEEP_DESIGN.md`, `_RULES.md` | Two-zone relay design documents an always-loaded wake/controller chunk, pre-arrival wake and 95%/75% hysteresis | Build the circuit, test scheduled wake and fail-safe interlocks, two-train contention, chunk unload and MSPT savings |
| Windows tooling tests | `windows-tooling-tests.yml`, `tools/tests/sync_gpu_rollback.tests.ps1`, `SMART_SYNC_DISCOVERY_TESTS.md`, `SMART_SYNC_ARCHIVE_SECURITY.md` | Windows PowerShell 5.1 CI covers six GPU-guard scenarios, five Nvidium rollback scenarios, ten sync deployment/discovery scenarios and nine safe-archive scenarios (30 total) | Interactive FolderBrowserDialog, real public/private GitHub auth, compiled EXE end-user flow, and player-machine acceptance remain open |


### Batch 51–75 follow-up verification

| System | Updated status | Evidence | Still open |
|---|---|---|---|
| NBT / JavaScript source scanner | Production scan now calls the same lexer tested by fixtures. Template raw strings/comments are masked; executable template interpolations remain visible. | Meta-Chain QA passed on its LUT-fix head; validator formatting/tests/repository scan passed before Clippy reported that the helper was not yet connected to `main()`. The caller is now connected and Full Static Audit is rerunning. | Latest Full Static Audit and Clippy must pass on the new head; scan remains a small lexical heuristic, not a full ECMAScript parser. |
| Integer recipe LUT | Key slots are bounds-checked (one required, two optional 10-bit IDs); generated JS rejects non-integer/out-of-range IDs. Emitter newline bug is fixed and Node syntax check added to disposable-generation CI. | Node syntax check passed in the LUT-fix disposable run. | Manual mapping and ingredient-order contract with a real KubeJS/Create recipe consumer; no runtime lookup wiring. |
| GPU guard and Nvidium rollback | Guard is mockable/fail-closed. Snapshot restore reconciles pre-sync active/pre-disabled names and protects collisions. | Six GPU guard plus five rollback scenarios passed Windows PowerShell 5.1 CI on multiple recent commits. | Physical adapter/driver/Nvidium compatibility and full sync deployment/rollback UX. |
| Disposable generation review | Root ignore rules exclude Rust `target/`, local build intermediates, dist and sync snapshots. Compact artifact includes text files, small PNG and NBT files, Cargo lockfiles, LUT, and SNBT previews. | Artifact size reduced from ~380 MB to ~66 KB; previous artifact had zero target paths. The icon set was inspected; 25 consistent pixel icons, some permit/edict motifs are generic. | Fresh artifact after the NBT/lockfile inclusion change; manual structural NBT and minified SNBT review; larger binary inventory is not automatically approved. |
| Chapter 6 generated quest layout | Generator-adjusted Item Vault / terminal positions were synchronized into checked-in Chapter 6 SNBT. | Quest IDs and dependency edges are unchanged; positions now separate the dependency lines. | FTB Quests Edit Mode and in-game layout check. |


## First-login FTB Chunks claim geometry correction

| System | Canonical owner | Current status | Remaining acceptance |
|---|---|---|---|
| Starting factory claim | `kubejs/server_scripts/auto_setup.js`, `FTB_CHUNKS_STARTING_CLAIM.md`, `tools/meta_chain/src/audit.rs` | Corrected old radius-32 command (25-chunk 5×5 square) to four radius-0 claims at chunk centers (8,8), (24,8), (8,24), (24,24); per-chunk retry flags and non-destructive legacy warning; static regression guard and two Rust tests | Exact packaged FTB Chunks/Teams JAR, fresh-world claim map, retry/failure cases, player-party behavior, +4 claim/force-load slot grants and legacy warning in Forge |
| Disposable Meta-Chain artifact | `BATCH_51_75_EXECUTION_LOG.md`, run artifact 47280257570 | All 14 minified SNBT preview files have balanced strings/brackets and 710 unique IDs; all nine schematic NBT files parse, palette/coordinates validate, no entities or block-entity payloads; 25 icons visually checked | FTB Quests Edit Mode, block-entity/filter/redstone commissioning, full schematic printing, structural-NBT interpretation and live LUT consumer still require dedicated review/runtime |


## Chapter 7 wake/sleep model verification

| System | Canonical owner | Current status | Remaining acceptance |
|---|---|---|---|
| Train-triggered outpost wake/sleep | `CHAPTER7_TRAIN_WAKE_SLEEP_DESIGN.md`, test-only `tools/meta_chain/src/train_wake_sleep.rs` | Nine Rust reference-model tests cover 95%/75% hysteresis, safe sleep, pre-arrival wake, loaded/station-ready approach, stale-schedule fail-safe, train occupancy, and restart confirmation | Build the two-zone Redstone/loader circuit, prove the relay chunk remains loaded, test real Create train approaches/unloads, chunk boundaries, two-train contention and MSPT/wake-latency benchmarks |
| Disposable generated structures | `schematics/*.nbt`, `BATCH_51_75_EXECUTION_LOG.md` | Nine NBT structures parse with valid palette/position data; currently marker scaffolds with no block-entity payloads | Design/commission actual Create machine layouts, block-entity filters, redstone/fluid/stress networks and Schematicannon print physics in Forge |


## Backlog batch 76–100 — structural NBT and generated-output acceptance

| System | Canonical owner | Current status | Remaining acceptance |
|---|---|---|---|
| Structure NBT validation | `tools/meta_chain/src/audit.rs`, `.github/workflows/meta-chain-copy-review.yml` | Bounded NBT parser validates DataVersion 3465, dimensions, namespaced palette entries, optional Properties, state indexes, unique in-bounds block coordinates, entity lists and block-entity payload types. Six malformed/valid NBT fixtures pass. The disposable generator now runs read-only `--audit` after `--generate`, and all nine real generated templates passed. | Forge 1.20.1 Schematicannon print/placement, machine layout, block-entity filters/thresholds, redstone, fluid and stress commissioning. Current assets have zero entities and block-entity payloads and remain scaffold layouts. |
| Meta-Chain artifact review | `BATCH_76_100_EXECUTION_LOG.md`, disposable review artifact | 25 icons visually inspected; 14 minified SNBT previews are structurally balanced; nine generated NBT templates pass the Rust parser; LUT passes Node syntax check; no block-model files changed | FTB Quests semantic/Edit Mode acceptance and real recipe-consumer contract for the LUT remain open |
| Offline validator CI | `tools/validator/src/main.rs`, `.github/workflows/audit.yml` | Whitespace-separated tick-hook fixture uses a real newline; malformed SNBT, template interpolation and false-positive fixtures pass. Full Static Audit passed including Taplo. | Exact Forge/KubeJS runtime behavior and any project-specific helper APIs discovered during live testing |
