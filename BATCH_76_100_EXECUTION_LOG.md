# Backlog Batch 76–100 — Execution and Acceptance Record

**Project:** Create: Bureaucracy — Minecraft 1.20.1 Forge  
**Branch:** `cohesion/full-repository-audit`  
**Scope:** Source-level hardening, disposable generated-artifact validation, and CI acceptance within the next open backlog slice. This record is an implementation/audit summary, not a private reasoning transcript.

## 1. Structural NBT validation

The previous schematic audit searched decompressed bytes for the `size` tag and checked dimensions only. It could not detect a corrupt palette index, duplicate/out-of-bounds block coordinate, missing state, or an unexpected entity payload.

`tools/meta_chain/src/audit.rs` now contains a bounded NBT reader and a structure-template validator. It handles the standard NBT tag types, compound/list nesting, byte/int/long arrays, and UTF-8 strings. Defensive limits are applied to:
- decompressed input size (16 MiB);
- compound/list nesting depth (64);
- collection lengths (1,000,000 entries);
- supported structure footprint (32×64×32);
- Minecraft 1.20.1 `DataVersion` (3465).

For each generated structure it validates:
- root compound and complete document consumption;
- the 1.20.1 DataVersion and three-axis `size`;
- non-empty compound `palette`, namespaced `Name` values and compound `Properties` when present;
- non-empty compound `blocks` list;
- each block's three-element `pos`, integer `state`, palette index range and in-bounds coordinates;
- uniqueness of every block coordinate;
- entity list shape and zero embedded entities;
- block-entity payload types (embedded `nbt` must be a compound).

The parser does **not** claim that an NBT template describes a working Create contraption. It validates serialization integrity, not Create block-entity filter settings, redstone, fluids, stress networks, train control or Schematicannon physics.

## 2. Regression coverage

Six Rust tests were added:
1. Accept a valid structure with one palette entry and two in-bounds blocks.
2. Reject duplicate block positions.
3. Reject out-of-bounds block positions.
4. Reject an invalid palette state index.
5. Reject a DataVersion other than 3465.
6. Reject an embedded entity payload.

The earlier offline JavaScript validator test fixture was also corrected: the whitespace-separated tick-hook case now contains a real newline rather than the literal characters backslash+n. The validator tests then passed under Full Static Audit.

## 3. Disposable generation now audits its generated outputs

`.github/workflows/meta-chain-copy-review.yml` now runs the following sequence on a clean ephemeral checkout:
1. Compile Meta-Chain.
2. Run all generators.
3. Run Meta-Chain's read-only `--audit` **after generation**.
4. Syntax-check the generated recipe LUT with Node.
5. Capture the generated patch, compact text/binary review inputs and upload the artifact.

This sequence is important because the source checkout intentionally does not track generated PNG/NBT outputs. A normal static audit of the source checkout can therefore find zero generated files. The disposable workflow creates them, then runs the structural NBT audit against the nine real generated templates before packaging the review artifact. No generated files are copied back or committed automatically.

## 4. Latest generated-template evidence

The post-generation audit on the disposable checkout passed for all nine templates:

| Template | Dimensions | Blocks | Palette entries | Block-entity payloads |
|---|---:|---:|---:|---:|
| Chapter 1 kinetic sawmill | 16×6×16 | 269 | 11 | 0 |
| Chapter 2 Smart Halt bakery | 16×6×16 | 269 | 11 | 0 |
| Chapter 3 royal mint | 16×6×16 | 269 | 11 | 0 |
| Chapter 4 steam power core | 16×8×16 | 269 | 11 | 0 |
| Chapter 5 automated track foundry | 16×6×16 | 269 | 11 | 0 |
| Chapter 6 freight palletizer | 16×6×16 | 269 | 10 | 0 |
| Chapter 7 alloy pallet plant | 16×6×16 | 269 | 10 | 0 |
| Chapter 8 outpost sleep depot | 16×6×16 | 269 | 8 | 0 |
| Chapter 9 capital monument array | 32×10×32 | 1,087 | 10 | 0 |

All nine also contain zero entities. These are marker/scaffold structures with no block-entity configuration; they are not working Create machine assemblies.

The same compact artifact included 25 generated 16×16 RGBA custom-item icons, 14 minified SNBT previews, 710 unique ID occurrences, and the generated recipe LUT. The icons were reviewed at native and enlarged scale. The generated LUT passed Node syntax checking. No block-model files changed in the artifact. The LUT remains an unused helper until a real KubeJS/Create recipe consumer and item-ID/order contract are verified.

## 5. CI snapshot

Latest workflow head for this batch: `a54219daea07428b27e652170520aee1e8a0d744`.

| Workflow | Result |
|---|---|
| Full Static Audit | Passed, including Meta-Chain audit, Rust formatting/check/Clippy/tests, offline-validator formatting/tests, offline repository validation, native-kernel formatting/tests, Biome and Taplo |
| Meta-Chain Rust QA | Passed |
| Meta-Chain disposable generation + post-generation audit | Passed; artifact generated and uploaded |
| Windows PowerShell 5.1 tooling tests | Passed |
| Smart Sync EXE build | Passed |
| Native kernel release build | Passed for Linux x64 and Windows x64; ELF/PE architecture and `solve_supply_grid` export inspected |
| Semgrep | Passed |
| CodeQL Rust | Passed |
| CodeQL JavaScript/TypeScript | Passed |
| CodeQL Actions | Passed |

These are static/build results; no Forge 1.20.1 game session or installed mod JAR inventory was available for this batch.

## 6. Files changed

- `tools/meta_chain/src/audit.rs` — bounded NBT reader, structural validation, six NBT fixtures and expanded schematic audit output.
- `.github/workflows/meta-chain-copy-review.yml` — read-only audit after disposable generation.
- `WIP.md`, `README.md`, `COHESION_MATRIX.md`, `COHESION_AUDIT_REPORT.md`, `_AI_SYNC.md` — current status and acceptance boundaries.

## 7. Remaining acceptance

Still open:
- FTB Quests Edit Mode semantics and quest reward testing.
- Printing each template with Schematicannon and aligning origin/placement to the claimed FTB Chunks grid.
- Commissioning actual Create machines, filters, thresholds, block-entity settings, redstone, fluids and stress networks.
- Fresh-world and multiplayer starting-claim tests with the exact installed FTB Chunks/Teams JARs.
- Train wake/sleep Redstone prototype, chunk-boundary tests, two-train contention and MSPT benchmarks.
- Exact installed mod-JAR/version compatibility, recipe reload, optional Tom's Storage integration and Villager Workers food-strike/resume behavior.
- LUT runtime mapping with a verified consumer.
- Target-host CPU/IRQ/timer/GPU/RAM-disk, JVM and backup/restore benchmarks.

JNI, live LUT integration and host-specific performance changes remain governed by `_RULES.md`; they were not guessed or enabled.


## 8. Additional source-complete backlog slices

- Chapter 2's source-level water-wheel/agriculture progression is represented by synchronized Water Wheel, Large Water Wheel, Mechanical Harvester, Millstone and Mechanical Plough quest milestones, with nine source/generated/localization contracts. Create 6.0.8 native recipe/actor behavior is documented in `CHAPTER2_AGRICULTURE_BASELINE.md`; no duplicate custom recipes were added. Water-wheel placement, moving-contraption harvesting/ploughing, crop handling, milling and farm throughput remain Forge runtime acceptance.
- Existing Meta-Chain fixtures cover executable template interpolation, inert template literal text, multiline `Item.of` inline NBT, multiline `.withNBT` helper chains, and false-positive text/comments. Further helper fixtures must be driven by actual APIs discovered in the target runtime; no API was guessed.
- All 227 canonical quest slugs are checked against deterministic FNV-1a generated IDs and title-localization keys. A mutation test rejects a renamed permanent slug without a matching generated-ID migration.
- Added `FTB_QUEST_ID_MIGRATION.md`: full-world backup protocol, explicit old-ID → slug → new-ID mapping procedure, duplicate-world test plan and a fail-closed rule when the installed FTB Quests save format cannot be confirmed. There is no automatic migration converter; existing-world migration remains untested.
