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
