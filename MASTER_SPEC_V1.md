# Create: Bureaucracy — v1.0.0 Master Implementation & Audit Specification

## 1. Core Architectural Contracts (Single Source of Truth)

1. **Declarative Automation Manifest (`config/bureaucracy/recipes_manifest.json` + `kubejs/server_scripts/manifest_loader.js`):**
   - All custom Create automation recipes (`cutting`, `splashing`, `smoking`, `pressing`, `mixing`, `compacting`, `sequenced_assembly`) live in `config/bureaucracy/recipes_manifest.json` with fields: `id`, `chapter`, `machine`, `inputs`, optional `catalyst`, `outputs`, `heated`, `loops` (default 1), and `build_schematic`.
   - `kubejs/server_scripts/manifest_loader.js` reads the manifest inside `ServerEvents.recipes` and registers every manifest recipe exactly once. Chapter scripts retain vanilla recipe removals, crafting gates, and event hooks; do not duplicate Create processing registrations.

2. **Procedural Create schematic compiler (`tools/meta_chain/src/schematics.rs`):**
   - Read the manifest and generate gzipped Minecraft 1.20.1 Structure NBT files (`DataVersion: 3465`) for manifest entries with `build_schematic: true`.
   - Processing archetypes: Linear Belt Bus for cutting/pressing/splashing/smoking; Heated Basin Mixer Cell for mixing/compacting; Feedback Belt Loop for sequenced assembly.
   - Include input/output vaults, processing machines, a standardized input shaft, Smart Halt components (Stockpile Switch, Clutch, Display Link, Display Board), and a bill-of-materials summary at `schematics/BLUEPRINT_MANIFEST.md`.
   - Engineering constraint: all released factory footprints must remain chunk-aligned 16x16 or 32x32 per `README.md` and `_RULES.md`. Schematic NBT is not a certified Create contraption until block-entity filters, thresholds, redstone wiring, and physical operation are validated in Forge.

3. **Markdown-to-SNBT quest compiler (`config/bureaucracy/Quests.md` + `tools/meta_chain/src/quest_compiler.rs`):**
   - Compile Chapters 1–9, Corporate Hierarchy, and Governance & Recovery into FTB Quests chapter SNBT.
   - Permanent `@slug` identifiers use deterministic FNV-1a 64-bit IDs, formatted as 16 uppercase hexadecimal characters.
   - Validate the dependency DAG, references, ID collisions, and item namespace prefixes. Lay out by dependency depth and center sibling branches. Gate quests use octagons (1.5d), permits use hexagons (1.25d), and standard tasks use rsquares.
   - Corporate hierarchy must be generated from the canonical Markdown source; do not maintain a second conflicting copy of its quest definitions.

---

## 2. Seven-Rung Corporate Management Hierarchy

No extra pathfinding NPCs. Management tiers are stateless items, virtualized off-screen workforce recipes, and quest progression.

1. **Rung 1 — Solo Founder (Chapter 1):** Verify 16 bread; reward 8 emeralds and 16 bread.
2. **Rung 2 — Crew Boss (Chapter 2):** Unlock `kubejs:crew_boss_badge`; ration crate + badge yields 64 bread, 8 cooked beef, and the returned badge.
3. **Rung 3 — Department Manager (Chapters 3–4):** Unlock `kubejs:dept_manager_seal`; gate department-scale supply and coin payroll.
4. **Rung 4 — Plant Director (Chapters 4–5):** Unlock `kubejs:plant_director_warrant`; gate Precision Mechanism and Smart Halt factory standardization.
5. **Rung 5 — Regional Governor (Chapters 5–6):** Unlock `kubejs:regional_governor_commission` and +8 FTB Chunks force-load slots. Provincial imports use ration crate + 16 City Coins + commission, returning 2 sealed ore crates, Provincial Tribute, and the commission.
6. **Rung 6 — Chief Executive / VP Council (Chapters 7–8):** Unlock `kubejs:vp_council_charter`; 4 Provincial Tributes + charter yield an Industrial Alloy Pallet, 128 City Coins, and returned charter.
7. **Rung 7 — Sovereign CEO / Emperor (Chapter 9):** Unlock glowing `kubejs:sovereign_ceo_decree`; gates Provincial Tribute to Solid Fuel Pallet assembly, returning the decree.

---

## 3. Runtime Bug Fixes and Anti-Softlock Guarantees

1. **Adaptive memory:** Avoid unsupported `ClientEvents.loggedIn` and unsafe early `ClientEvents.init` option access. Use a module-scoped one-shot guard in `ClientEvents.tick`, wait for `Client.options`, then apply the <=4608MB, <7680MB, and >=7680MB profiles.
2. **Entity cleanup safety:** Do not use locale-dependent item names or exact-age NBT predicates. This requirement is subordinate to `_RULES.md`, which prohibits aggressive global item-despawn logic; do not delete player drops globally.
3. **First-spawn CPU:** Never start Chunky automatically on world load. Keep first-login chunk claiming and move optional `chunky radius 1000` / `chunky start` behind an explicit operator command guarded by `Platform.isLoaded('chunky')`.
4. **Catalyst safety:** Do not use `.keepIngredient()` on Create processing recipes. Return catalyst items in recipe outputs; use `.keepHeldItem()` for supported Deployer steps when applicable.
5. **Recovery coverage:** Every one of the 13 stateless promotion/permit catalysts must have a repeatable one-paper recovery quest gated behind its awarding quest. Add repeatable Chapter 1 emergency starter bailout: dirt task, Mechanical Saw, Hand Crank, 16 oak planks, and 16 bread.
6. **Player guidance:** Add tooltips for logs, raw iron, raw copper, wheat, bread (explain native Villager Workers Battery Mode), and all corporate promotion/tribute items. Add non-blocking furnace/blast-furnace action-bar guidance for raw iron/copper.
7. **Schematic physics suite:** Provide `/bureaucracy_bench verify_all` only when the installed KubeJS/Forge APIs can safely place structures, attach a Creative Motor, inject test items, and inspect output vaults. Do not claim physics verification from a static file check or invent unsupported APIs.
8. **Release configuration:** Validate FancyMenu v3 layout syntax and populate a verified Forge 1.20.1 mod lockfile. Never invent mod project identifiers or claim a complete CurseForge manifest without verified projectID/fileID pairs.

---

## 4. Deterministic Static Audit Pipeline

1. **Rust static auditor (`tools/meta_chain/src/audit.rs`):**
   - Cross-file `kubejs:` registry parity across startup items, recipes, quests, tooltips, and benchmark kits.
   - Catalyst outputs and matching repeatable recovery quests.
   - Banned API/performance checks: `ClientEvents.loggedIn`, Create-chain `.keepIngredient()`, MineColonies, `Age:600s`, NBT on stateless bulk items, and unauthorized `TickEvents` polling.
   - Validate FNV-1a IDs, quest dependencies, item namespaces, PNG dimensions <=64x64, schematic footprint constraints, `maxBlocksMoved <= 256`, and `maxBogeyCount <= 12`.
2. **External linters and runner:**
   - `biome.json` for KubeJS and JSON checks with KubeJS globals.
   - `taplo.toml` for TOML checks.
   - `tools/audit_all.ps1` and `.github/workflows/audit.yml` run:
     1. `cargo fmt --manifest-path tools/meta_chain/Cargo.toml -- --check`
     2. `cargo clippy --manifest-path tools/meta_chain/Cargo.toml --all-targets -- -D warnings`
     3. `cargo test --manifest-path tools/meta_chain/Cargo.toml`
     4. `cargo run --release --manifest-path tools/meta_chain/Cargo.toml -- --audit`
     5. `npx --yes @biomejs/biome check kubejs/ config/`
     6. `taplo check`

## Execution and Verification Checklist

- Save this document as `MASTER_SPEC_V1.md` at the repository root.
- Implement all requirements that do not conflict with the repository's immutable architecture/API rules.
- Run formatter, Clippy, unit tests, static audit, and release packager.
- Verify zero ID collisions, valid generated SNBT/NBT, and staged release artifacts.
- Update `WIP.md` and `_AI_SYNC.md` with exact results. Only claim `v1.0.0-audited-release-ready` after all static and runtime acceptance checks pass.
