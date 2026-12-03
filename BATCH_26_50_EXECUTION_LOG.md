# Backlog Batch 26–50 — Execution and Acceptance Record

**Project:** Create: Bureaucracy — Minecraft 1.20.1 Forge  
**Branch:** `cohesion/full-repository-audit`  
**Scope:** the next 25 unchecked entries in `WIP.md` after the previous 1–25 review.  
**Record type:** implementation decisions, repository changes, evidence, and acceptance status. This is not an internal reasoning transcript.

## 1. Source-level work completed

| Area | Implementation | What it proves | What it does not prove |
|---|---|---|---|
| Rust build checks | Added an explicit `cargo check --all-targets` step to Full Static Audit. | Meta-Chain is type-checked by CI in addition to formatting, Clippy and tests. | It does not test the modpack in Forge. |
| Disposable Meta-Chain review | Added `.github/workflows/meta-chain-copy-review.yml`. It runs `--generate` on a clean ephemeral checkout, captures the generated patch/status/diffstat and changed files, and uploads a review artifact. | Generation is isolated from the PR branch; a failed generator still leaves a review artifact when the capture step can run. | Artifact upload is not a human visual review. No generated output is auto-committed. |
| Native kernel build | Added `.github/workflows/native-kernel-release.yml` for Linux x86-64 and Windows x86-64 release cdylibs. It inspects ELF/PE architecture and verifies the exported `solve_supply_grid` symbol. | Binary output and the exported ABI symbol can be checked for the declared CI targets. | It does not provide a JNI bridge, prove Java interop, or establish macOS/ARM release support. |
| Chapter 4–6 quests | Corrected 20 task item/count requirements in canonical `Quests.md`, generated Chapter 4–6 SNBT and localization. | The item possession task now matches the named Create/component/freight/book milestone at source level. | FTB Quests item tasks do not prove an assembled machine, configured threshold, railway route or successful automation. |
| Quest regression checks | Added a 20-entry Meta-Chain source/generated/localization contract in `tools/meta_chain/src/audit.rs`. | Markdown task, generated SNBT task ID/item/count, and localized title must stay synchronized. | It does not run FTB Quests Edit Mode. |
| Tom's Simple Storage | Changed the optional terminal output and removal selector from the legacy `toms_storage:ts.storage_terminal` to `toms_storage:storage_terminal`; the integration remains guarded by `Platform.isLoaded('toms_storage')`. Added a static contract for the guard and ID. | Script no longer emits the identified legacy ID and must preserve optional-mod guarding. | The exact installed 1.20.1 JAR, recipe reload and retained Charter behavior still need in-game confirmation. |

## 2. Quest changes by chapter

### Chapter 4 — Factory District
- Steam Engine task now requires `create:steam_engine x 1`.
- Stockpile Switch, Clutch, Display Link, Display Board and Brass Funnel tasks now require the named hardware rather than unrelated cobblestone, planks, raw iron, wheat, flour or bread.
- The allowlist quest requires two Brass Funnels as materials; it does not verify the configured whitelist.

### Chapter 5 — Railway Boom
- Train-controls quest requires `create:controls x 1`.
- Track-manufacturing quest requires `create:track x 8`, matching the manifest's 8-track sequence output.
- These tasks check inventory possession, not train assembly, schedule operation or FTB Chunks command execution.

The Smart Halt and junk-handling objective titles were also refined to avoid implying that item possession configures the system: they now describe supplying the primary/second Stockpile Switch, power-input Clutch, Display Link, Display Board and Brass Funnels. The 95%/75% values, redstone wiring, display text and junk whitelist still require in-game configuration and testing.

### Chapter 6 — Bureaucracy and Mass Storage
- Freight packing/unpacking tasks now match sealed crate items and their 64-item raw-iron/bread payloads.
- Book-line tasks require paper and book outputs.
- Item Vault and warehouse Smart Halt milestone tasks require Item Vault, Clutch, Display Link and Stockpile Switch components.
- The Tom's Storage terminal recipe now refers to the current registry spelling identified in upstream source references.

## 3. Compatibility research — availability, not approval

Public release metadata was checked for candidate 1.20.1 Forge dependencies:

- **Radium Re-Reforged 0.15.0** is listed for Minecraft 1.20.1 Forge (Nov 4, 2026). Its published compatibility notes retain mod ID `radium`; do not install it alongside the original Radium. The source notes some integrations can force-disable mixins.
- **Recipe Essentials 4.7** has a Minecraft 1.20.1 Forge file (Jul 19, 2026) and lists Cupboard as a required dependency. Its publisher warns that the recipe-cache feature conflicts with FastSuite; disable `cacheRecipes` if both are used.
- **LinearReader 1.2.1** is listed for Forge 1.20–1.20.1. It changes region storage away from Anvil `.mca` files and uses Zstd compression. The publisher recommends a world backup before installation and documents an export command for conversion back to MCA.

These checks establish candidate availability, not pack compatibility. None should be added to a release without the exact installed dependency set, load test, mixin review, backup/restore drill and server benchmark.

Sources:
- [Radium Re-Reforged — CurseForge](https://www.curseforge.com/minecraft/mc-mods/radium-re-reforged)
- [Recipe Essentials 1.20.1 Forge file — CurseForge](https://www.curseforge.com/minecraft/mc-mods/recipe-essentials-forge-fabric/files/all)
- [LinearReader 1.2.1 — Modrinth](https://modrinth.com/mod/linearreader/version/Fu3lKU5I)
- [Tom's Storage 1.20.1 Forge files — CurseForge](https://www.curseforge.com/minecraft/mc-mods/toms-storage/files/all?version=1.20.1)
- [Tom's Storage registry source — GitHub](https://github.com/tom5454/Toms-Storage/blob/master/NeoForge/src/platform-shared/java/com/tom/storagemod/Content.java)
- [Oracle GraalVM JDK 17 support matrix](https://docs.oracle.com/en/graalvm/jdk/17/docs/support/)

## 4. Explicitly deferred or not attempted

- **JNI bridge:** deferred by `_RULES.md` until Chapter 6 profiling demonstrates a measurable logistics bottleneck. No Java bridge, native loading path, KubeJS bridge or raw-pointer caller was added.
- **Recipe LUT integration:** remains a generated helper, not a live recipe authority. No unsupported runtime API was guessed or wired into Create/KubeJS.
- **Host tuning:** CPU affinity, IRQ affinity, Windows timer resolution, dynamic tick, core parking, GPU flags and RAM-disk tuning were not changed or benchmarked. These are host-specific and require measurements and rollback tests on the target machine.
- **GraalVM/AppCDS/PGO:** no launch flags or archives were changed. Oracle's JDK 17 platform matrix does not by itself certify Shenandoah availability in a selected GraalVM distribution or prove Forge compatibility. AppCDS is not Native Image PGO.
- **Forge runtime / FTB Quests Edit Mode:** not performed. No verified installed `mods/*.jar` inventory or live game instance was provided.

## 5. Remaining acceptance

The relevant `WIP.md` entries remain open until their own acceptance tests pass. In particular:
- target-host topology/tick benchmarks, Windows timer/GPU measurements and RAM-disk restore;
- exact Forge 1.20.1 mod versions and cross-mod mixin/recipe validation;
- native-kernel Windows export inspection and any additional officially supported target architectures;
- manual review of the disposable Meta-Chain PNG/model/SNBT/LUT artifact;
- in-game Chapter 4–6 recipe reload, FTB Quests Edit Mode, Level 9 Steam Engine assembly, train freight/chunk boundaries, freight crate serialization, optional Tom's Storage terminal and Edict effects.

## 6. CI snapshot

The latest implementation commits trigger Meta-Chain Rust QA, Full Static Audit, Security/CodeQL/Semgrep, Windows sync executable build, disposable generation review, and native-kernel release builds. Results are recorded in the current PR and should be refreshed before treating this batch as statically green. A successful CI run does not close any Forge runtime acceptance item.
