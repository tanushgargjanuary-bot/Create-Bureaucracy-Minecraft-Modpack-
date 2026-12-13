# Create: Bureaucracy — Authoritative Mod List

**Target Platform:** Minecraft `1.20.1` · Forge `47.3.0` · Java `17`  
**Pack Version:** `1.0.0-rc2`  
**Machine-Readable Lockfile:** `config/bureaucracy/mod_lockfile.json`

> **Integrity Notice:** No CurseForge/Modrinth file IDs or SHA-512 checksums are fabricated here. Project slugs and verified identifiers are listed below; exact per-JAR SHA-1/SHA-512 hashes and CurseForge `fileID` values must be populated from an actual Forge 1.20.1 `mods/` directory via `tools/runtime_inventory.py` and `cargo run --release --manifest-path tools/meta_chain/Cargo.toml -- --release --mods-dir <path>`.

---

## 1. Core Gameplay Mods (Required — Client & Server)

| Mod | Role in Pack | Side | Modrinth Slug | CurseForge Slug / ID | Notes |
| --- | --- | --- | --- | --- | --- |
| **Create** | Core kinetic automation, trains, Schematicannon, Smart Halt, processing (`6.0.8` baseline for 1.20.1 Forge) | Both | `create` (`LNytGWDc`) | `create` | Bundles Flywheel; verify exact `6.0.8` build in runtime QA |
| **KubeJS** | Custom items (`01_custom_items.js`), 65 manifest recipes, chapter gates, starter kit, commands | Both | `kubejs` | `kubejs` | 1.20.1 Forge 6 (`2001.x` API family) |
| **KubeJS Create** | Create recipe integration (`event.recipes.create.*`) for `manifest_loader.js` | Both | `kubejs-create` | `kubejs-create` | Required for all 65 manifest Create recipes |
| **Villager Workers** | Hireable workers with native food-strike AI (replaces banned MineColonies) | Both | `villager-workers` | `workers` (`567450`) | Native food-strike AI only; never scripted in KubeJS |
| **FTB Quests (Forge)** | 227 canonical quests across 9 chapters + Governance + Corporate Hierarchy | Both | — (CurseForge) | `ftb-quests-forge` | Requires FTB Library, FTB Teams, Architectury |
| **FTB Chunks (Forge)** | Automatic 2×2 starting factory claim and force-load capacity rewards | Both | — (CurseForge) | `ftb-chunks-forge` | Used by `auto_setup.js` and quest command rewards |

## 2. Required Library Dependencies (Client & Server)

| Mod | Required By | Side | Modrinth Slug | CurseForge Slug |
| --- | --- | --- | --- | --- |
| **Architectury API** | KubeJS, FTB Quests, FTB Chunks, FTB Library | Both | `architectury-api` | `architectury-api` |
| **Rhino** | KubeJS | Both | `rhino` | `rhino` |
| **FTB Library (Forge)** | FTB Quests, FTB Chunks, FTB Teams | Both | — (CurseForge) | `ftb-library-forge` |
| **FTB Teams (Forge)** | FTB Quests, FTB Chunks | Both | — (CurseForge) | `ftb-teams-forge` |
| **Konkrete** | FancyMenu | Client | `konkrete` | `konkrete` |
| **Melody** | FancyMenu v3 | Client | `melody` | `melody` |

## 3. UI, Branding & QoL Mods

| Mod | Role in Pack | Side | Modrinth Slug | CurseForge Slug |
| --- | --- | --- | --- | --- |
| **FancyMenu** | Custom dark slate (`#121417`) & gold title screen (`config/fancymenu/customization/title_screen_layout.txt`) | Client | `fancymenu` | `fancymenu` |
| **Just Enough Items (JEI)** | Recipe & custom item inspection for all 65 manifest recipes and 25 custom items | Both (Client UI) | `jei` | `jei` |

## 4. Performance & Server Administration Mods

| Mod | Role in Pack | Side | Modrinth Slug | CurseForge Slug |
| --- | --- | --- | --- | --- |
| **Embeddium** | Client rendering performance (Forge Sodium port; verify Flywheel/Create compat) | Client | `embeddium` | `embeddium` |
| **FerriteCore** | Memory footprint reduction (`6 GB` ceiling target) | Both | `ferrite-core` | `ferritecore` |
| **ModernFix** | Faster startup, reduced RAM usage, Forge 1.20.1 optimizations | Both | `modernfix` | `modernfix` |
| **Chunky** | Operator-triggered terrain pre-generation (`/bureaucracy_bench pregen`) | Server / Both | `chunky` | `chunky-pregenerator-forge` |
| **spark** | MSPT / tick profiling for runtime benchmark acceptance | Both | `spark` | `spark` |

## 5. Optional / Chapter-Specific Mods

| Mod | Role in Pack | Side | Modrinth Slug | CurseForge Slug | Notes |
| --- | --- | --- | --- | --- | --- |
| **Tom's Simple Storage Mod** | Optional Chapter 6 digital storage terminal integration (`toms_storage` namespace in `chapter6_logistics.js`) | Both | `toms-storage` | `toms-storage` | Guarded gracefully if absent; full integration remains runtime-pending |

## 6. Explicitly Banned Mods

- **MineColonies** (banned by `_RULES.md` — replaced by Villager Workers)
- Any Fabric / NeoForge-only mod or aggressive global item-despawn sweeper mod.
