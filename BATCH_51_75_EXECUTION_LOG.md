# Backlog Batch 51–75 — Execution and Acceptance Record

**Project:** Create: Bureaucracy — Minecraft 1.20.1 Forge  
**Branch:** `cohesion/full-repository-audit`  
**Scope:** the next 25 unchecked backlog entries (current WIP lines in the low-level Meta-Chain, Windows tooling, Chapter 6 and Chapter 7 sections).  
**Record type:** durable implementation decisions and verification evidence; this is not a private reasoning transcript.

## 1. Source-level changes

| Area | Change | Static/test coverage | Still not proven |
|---|---|---|---|
| Meta-Chain JavaScript NBT lexer | Added lexer states for JavaScript template raw text and nested `${...}` expressions. Template raw text is ignored as documentation text; executable interpolation is scanned. | Added fixtures for actual multiline `Item.of` with inline NBT, NBT in template interpolation, inert template-literal examples, and multiline `.withNBT()` helper chains. | Additional project-specific NBT helpers can only be added after inspecting actual runtime source/API usage. No speculative helper names were added. |
| GPU compatibility guard | Refactored `gpu_guard.ps1` into a testable `Invoke-GpuGuard` function with injected adapter query. Query failures leave jars unchanged; existing `.disabled` files are never overwritten. | Six deterministic Windows PowerShell 5.1 scenarios: NVIDIA preserve, Intel disable, AMD disable, CIM/query failure, pre-existing disabled destination, and missing mods directory. New `.github/workflows/windows-tooling-tests.yml` runs them. | This tests policy/file behavior, not a real adapter query on the user's GPU or Nvidium runtime compatibility. |
| Chapter 6 Storage Charter | Fixed the dependency cycle: the Paper/Book milestone unlocks the Storage Charter before the Item Vault task; the Item Vault quest now depends on the Charter quest. | Canonical quest source, generated Chapter 6 SNBT and localization updated; Rust audit includes the Charter reward/prerequisite and Vault dependency assertions. | FTB Quests Edit Mode and recipe catalyst behavior still require Forge runtime validation. |
| Chapter 6 optional terminal | Optional terminal milestone now asks for a Create Precision Mechanism component. Tom's Storage remains guarded by `Platform.isLoaded('toms_storage')`; no mandatory optional-mod item is required for the main quest branch. | Source/generated task parity remains checked by the Chapter 4–6 24-entry contract. | Exact Tom's Storage 1.20.1 JAR, connector topology, chunk access and restart persistence remain runtime work. |
| Chapter 6 citizen cake | Replaced unrelated bread tasks with `minecraft:cake` buffer/delivery stock tasks. Added a production/storage design. | Canonical quest source, generated Chapter 6 SNBT and localization synchronized; cake task item/counts included in the Rust parity contract. | Mechanical Crafter pattern, empty-bucket remainders, actual milk/wheat/egg/sugar throughput, vault buffer and distribution still need a live world test. |
| Chapter 7 train wake/sleep | Added `CHAPTER7_TRAIN_WAKE_SLEEP_DESIGN.md`. It documents a persistent wake/relay zone separate from a sleeping production/depot zone, with pre-arrival wake, loaded-confirmation and train/stockpile interlocks. | Design and failure cases reviewed against `_RULES.md`. | Circuit prototype, two-train contention and MSPT benchmark are not performed. |

## 2. Design decisions and safety boundaries

### Template literal scanner
Template raw text is not executable code; treating it as JavaScript would create false-positive NBT findings from documentation/UI strings. The scanner therefore masks raw template text and scans only interpolated expressions. Braces inside nested interpolation expressions are depth-counted. Tests must assert both the positive interpolation and negative inert-text cases.

### GPU guard
The guard is fail-closed. If Windows cannot query the adapter, it does not disable Nvidium. For any reported non-NVIDIA adapter, the optional Nvidium jar is moved to a `.disabled` name without deleting it. A collision at the backup path is a warning/no-op, never an overwrite. The tests use temporary directories and mocked adapter results; they do not need a real GPU.

### Storage Charter / Item Vault order
The Charter must be obtainable before the Charter-gated Item Vault recipe is needed. The new flow obtains one Charter after the Book milestone, then makes the eight-Item-Vault milestone depend on the Charter quest. The governance recovery/reissue quest remains a later recovery path. This removes the circular lockout without removing the retained recipe catalyst.

### Cake line
The vanilla cake recipe is reused, not duplicated in the custom manifest. The intended Mechanical Crafter pattern is the vanilla 3×3 recipe (three milk buckets, two sugar, one egg, three wheat). The line must recover the three empty buckets returned by the vanilla recipe. The documentation explicitly treats that remainder behavior as a runtime acceptance test for the target Create 6.0.8 build.

### Train wake/sleep
An unloaded target chunk cannot receive a signal through a receiver that is inside that unloaded chunk. The proposed design therefore keeps a small relay/controller chunk loaded; it contains the Redstone Link receiver and chunk-loader control. Only the production/depot chunk is unloaded. Wake must occur before train approach, and a failed timetable/loaded-confirmation input must fail safe by keeping the target loaded and production stopped.

## 3. Files changed in this batch

- `tools/meta_chain/src/recipes.rs`
- `tools/infrastructure/optional_extreme_tuning/gpu_guard.ps1`
- `tools/infrastructure/optional_extreme_tuning/tests/gpu_guard.tests.ps1`
- `.github/workflows/windows-tooling-tests.yml`
- `.github/workflows/audit.yml`
- `config/bureaucracy/Quests.md`
- `config/ftbquests/quests/chapters/chapter_6_bureaucracy.snbt`
- `config/ftbquests/quests/lang/en_us.snbt`
- `tools/meta_chain/src/audit.rs`
- `CHAPTER6_CAKE_AND_STORAGE_INTEGRATION.md`
- `CHAPTER7_TRAIN_WAKE_SLEEP_DESIGN.md`
- `WIP.md`, `COHESION_MATRIX.md`, `COHESION_AUDIT_REPORT.md`, `_AI_SYNC.md`

## 4. Acceptance and known deferrals

- Meta-Chain formatting and unit tests must pass on the latest commit, including the multiline fixtures.
- Full Static Audit must pass the new 24-entry Chapter 4–6 parity and Charter-first dependency checks.
- Windows Tooling Tests must pass all six PowerShell 5.1 GPU-guard scenarios.
- Disposable Meta-Chain review must upload the generated diff/tree. Manual image/model/SNBT/LUT inspection is still a separate acceptance step.
- Windows/Linux native cdylib build checks do not authorize JNI; JNI remains deferred until profiling shows a real bottleneck.
- Live LUT integration with a KubeJS/Create consumer remains deferred until a supported consumer contract is proven.
- GPU/MSPT/1% low FPS/GC/VRAM profiling, expanded-mod compatibility, train wake timing, gridlock behavior, and all Minecraft quest/recipe/structure tests still require the exact target host and installed Forge 1.20.1 pack.
- No runtime test is marked complete based only on static CI.


## 6. Follow-up hardening and generator review

The implementation was exercised against real CI outputs and the disposable artifact; this section records issues found during that verification loop.

### Validator production-path integration
The first Full Static Audit run passed Rust formatting, Meta-Chain checks, offline-validator tests, and the repository scan, but Clippy reported the new JavaScript masker and validator as dead code. The test fixtures had been added, while the production loop still retained the old inline pattern matcher. The production `main()` loop is now changed to call `validate_javascript_file`, making comment/string/template masking effective in the actual repository scan rather than only in unit tests. A fresh Full Static Audit on the latest head is running to confirm Clippy and the whole validator pipeline.

### LUT emitter regression found by generated artifact review
Manual syntax checking of the generated `generated_recipe_lut.js` revealed that the Rust emitter wrote a literal backslash-n escape at the end of the argument bounds-check line. This invalidated the generated JavaScript even though the Rust code compiled. The emitter was corrected to write an actual newline, and a unit assertion now checks the correct generated line break and rejects the malformed literal. The disposable-generation workflow now runs `node --check kubejs/server_scripts/generated_recipe_lut.js` immediately after generation.

### Disposable artifact size and contents
- Previous review artifact was roughly 380 MB because Cargo `target/` files were included in the diff inventory.
- Added a root `.gitignore` for recursive Rust `target/`, Meta-Chain build intermediates, local `dist/`, per-user sync state and rollback snapshots.
- The compact artifact fell to about 66 KB with no `target/` paths. The reviewed ZIP contained the generated 25-icon PNG set, Chapter 6 SNBT/localization diff, generated LUT, minified SNBT previews, and binary inventory.
- Enlarged icon inspection showed 25 consistent 16×16 RGBA pixel-art icons. Crates, pallets, coins and badges are distinguishable; several permits/edicts share a generic document motif. This is partial visual review, not a full art-direction sign-off.
- The capture workflow was further extended to include small structural NBT files (≤512 KiB) and Cargo `.lock` files in the compact ZIP. A fresh artifact with that updated inclusion policy is still required for structural-NBT review.
- Manual review of the prior diff also showed the Item Vault and dependent terminal quest coordinates had been adjusted by the generator to separate dependency lines. The two positions were synchronized into checked-in Chapter 6 SNBT: Item Vault quest Y = -0.875, terminal quest Y = +0.875.

## 7. Current verification snapshot

- Meta-Chain Rust QA: passed formatting and unit tests on the implementation commit before the last validator production-caller refactor; the latest head has a fresh QA run in progress.
- Windows Tooling Tests: passed all six mocked GPU-guard scenarios and five sync-snapshot/Nvidium filename rollback scenarios under Windows PowerShell 5.1.
- Sync executable build: passed Windows PowerShell parsing, PSScriptAnalyzer and self-contained launcher build.
- Native kernel release builds: Windows x64 PE and Linux x64 ELF architectures/exports passed on recent CI heads. This does not establish JNI or other architectures.
- Semgrep: passed on recent heads. CodeQL JavaScript/Actions passed on recent heads; CodeQL Rust analysis remains subject to the current workflow result.
- Disposable Meta-Chain generation: passed generator execution and the generated-LUT Node syntax check on the LUT fix head. The 66 KB compact artifact is downloadable; manual visual/structural review is partial as described above.
- Full Static Audit: an earlier run failed Clippy because its production entry point did not call the new helper functions. The caller was corrected; a fresh full audit on commit `67fd8678` is in progress. Do not treat the audit as green until its final conclusion succeeds.

The above test evidence is separate from all outstanding Forge runtime/host acceptance in §4.


## 8. Follow-up artifact inspection and FTB Chunks geometry correction

### Compact Meta-Chain artifact review

The disposable artifact from the successful generation-review run was downloaded and inspected without applying generated files to the repository.

**Minified FTB Quests SNBT:**
- All 14 preview files were scanned with a quote/escape-aware structural bracket checker.
- No unterminated strings, unexpected closing brackets, bracket-type mismatches, or unclosed compound/list structures were found.
- 710 16-hex-character ID occurrences were found across the preview set; all 710 were unique within the checked files.
- This is structural validation of the minified preview files, not FTB Quests Edit Mode validation or proof that all task conditions are achievable.

**Nine schematic NBT files:**
- All nine files decompressed and parsed as NBT; all declared DataVersion 3465.
- Every block entry had a three-coordinate position, a valid palette index, and a unique position. No entities or block-entity NBT payloads were present.
- Eight templates declare a 16×6×16 footprint (Chapter 4 declares 16×8×16); the Chapter 9 monument declares 32×10×32.
- Actual placed blocks occupy only Y=0–2 in all nine files. Eight smaller templates contain 269 blocks (256 polished-andesite floor, 4 brass markers, and 9 machine/control markers). Chapter 9 contains 1087 blocks (1024 floor, 4 brass markers, and 59 Create marker blocks).
- These are valid structural scaffolds/placement markers, not fully built Create machines: block entities, filters, schedules, redstone, fluid networks, stress delivery and operational machine layouts still need design/commissioning. Taller declared bounds currently provide empty headroom; this is intentional only if the manifest describes a footprint envelope rather than filled volume.

**Generated item icons:**
- 25 PNG icons were inspected in the contact sheet and at native 16×16 size. The pixel style and scale are consistent; major classes such as crates, pallets, coins and badges are recognizable.
- Several permit/edict items share a generic document motif. This is partial visual review, not a complete art-direction approval.
- The generated recipe LUT passed Node syntax checking in disposable generation CI, but no live KubeJS/Create consumer exists. Ingredient ordering, catalyst semantics and real recipe lookup remain unproven.

### FTB Chunks starting-area command correction

Source review of the 1.20.1-era FTB Chunks/FTB Teams implementation found that the prior first-login command "ftbchunks admin claim_as <player> 32" did not create a 2×2 footprint:

- claim_as resolves its first argument as an FTB Team argument (team name or online player's team).
- radius_in_blocks is shifted right by four bits into a chunk radius.
- The command loops inclusively from -r to +r on both axes. Radius 32 therefore becomes a 5×5 square (25 chunks); radius 0 creates one chunk at the supplied X/Z column anchor.
- The anchor is ColumnPosArgument (X/Z), not XYZ.

auto_setup.js now uses four radius-0 claims at the centers of chunks (0,0), (1,0), (0,1), and (1,1): X/Z anchors (8,8), (24,8), (8,24), and (24,24). Each claim gets a distinct persistent completion flag; only successful claims are persisted, and incomplete claims retry on the next login. The aggregate completion flag is set after all four claims and both +4 capacity requests succeed.

**Migration safety:** players whose old completion flag is already set receive a one-time warning to inspect their existing claim map. The script does not automatically unclaim any old radius-32 territory because it may include legitimate player-built claims.

**Important multiplayer caveat:** FTB Chunks claims are team-owned while these progress flags are stored in each player's persistent data. A second member of an existing FTB Teams party may encounter already-claimed results and cannot be confirmed complete from the current command return alone. The pack's expected party/multiplayer model must be tested before claiming this setup is multi-user safe. The current WIP runtime test is explicitly fresh-world and exact-JAR scoped.

Source references:
- https://github.com/MortarHQ/TnoServer-1.1.2a-src/blob/09c27c4f1c654587e9f620a874bfda9170f5068e/mods/ftbchunks/dev/ftb/mods/ftbchunks/FTBChunksCommands.java
- https://github.com/MortarHQ/TnoServer-1.1.2a-src/blob/09c27c4f1c654587e9f620a874bfda9170f5068e/mods/ftbteams/dev/ftb/mods/ftbteams/data/TeamArgument.java
- https://github.com/FTBTeam/docs/blob/main/mod-docs/mods/suite/Chunks/commands.md

The new static Meta-Chain contract checks all four X/Z anchors, the one dynamic radius-0 command, rejects the old radius-32 call, and requires the no-destructive-migration warning. Two Rust regression tests cover the valid 2×2 layout and rejection of the former 25-chunk radius.

### Latest CI qualification

The FTB Chunks static-contract and documentation change passed the Meta-Chain formatting, Cargo check, Clippy, unit-test and read-only audit stages on its first CI run. The same Full Static Audit then reached offline-validator unit tests and caught an invalid Rust format string in a test message (literal closing brace); this was corrected in commit 9e628c81. The new commit's Full Static Audit, Meta-Chain QA, Windows tooling, native build, disposable generation and security jobs must be checked before treating the current head as green.


## 9. Chapter 7 train wake/sleep state model — design-level verification only

A test-only reference model was added at `tools/meta_chain/src/train_wake_sleep.rs` and included from `tools/meta_chain/src/main.rs` under `#[cfg(test)]`. It does not ship into runtime and does not call KubeJS, Create, FTB Chunks, or Minecraft APIs.

The model has nine deterministic tests:
- production stops at 95%;
- inbound/reserved/occupied train interlocks prevent sleep;
- a full outpost sleeps only after schedule/relay/transfer conditions are safe;
- a pre-arrival wake enables loading but does not authorize approach;
- loaded-chunk and station-ready confirmation are both required before train approach;
- unknown schedule or missing relay feedback forces a loaded, production-stopped fail-safe state;
- restart only happens at 75% or below after the train clears;
- restart is blocked if loaded/station-ready confirmation has disappeared; and
- unavailable production I/O keeps the system stopped.

The existing Chapter 7 design doc now describes this model and explicitly limits what it proves. The tests validate abstract state transitions only. They do **not** prototype a physical Redstone Link/relay controller, prove an actual chunk loader can be controlled from a separate loaded chunk, verify Create train schedule signals, measure wake latency, or establish MSPT savings. WIP tasks 234/255 remain open for physical circuit build, two-train contention, loaded/unloaded boundary tests and real-server benchmarks.


## 10. Follow-up test hardening on 2026-12-04

- **Template-aware NBT scanner:** four added fixtures cover multiline inline-NBT constructors, NBT inside `${...}`, non-executable template text, and multiline `.withNBT(...)` helper calls. The scanner's byte delimiters now use unambiguous hex escapes. Rust formatting passed this code; Meta-Chain QA then reached unit-test compilation and found a separate test-only `Debug` bound in release preflight. `main.rs` now matches the Result explicitly instead of calling `unwrap_err()`.
- **Train state model:** added a tenth regression test for exclusive single-track reservation. Train 101 owns the block; Train 202 is rejected while occupied and cannot release Train 101's reservation; after Train 101 releases, Train 202 may reserve it. This remains a one-block model, not a route scheduler.
- **Windows ZIP fixture:** the sync test archive is now assembled with explicit forward-slash ZIP entry names using .NET `ZipArchive`. This preserves the production extractor's rejection of backslash member names while making the fixture portable.
- **Windows Tooling Tests:** the run on commit `387a17a0a50315e0c0c9bc5c548e9f90e015bc51` passed, including all six mocked GPU Guard scenarios and Nvidium rollback/deployment scenarios. The newer head with the Meta-Chain test-only compile fix is being rechecked.
- **Current CI head:** `3b0a6b1daf94d9e9527b5008443c19961178142e`. Full Static Audit, Meta-Chain QA, Windows tooling, Windows executable build, native release, disposable generation and security workflows were triggered; confirm their final statuses before considering static QA green.

No Forge runtime task is completed by these test harnesses. The physical multi-train circuit, full route reservation/deadlock logic, chunk-loader API behavior and server benchmarks remain open.
