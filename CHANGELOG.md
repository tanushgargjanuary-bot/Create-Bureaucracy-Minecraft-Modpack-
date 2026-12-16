# Changelog — Create: Bureaucracy

## [1.0.0-rc2] — 2026-12-13 (Pre-Runtime-QA Production Milestone)

### Added
- **25 Custom Item Textures & Models:** Generated all 25 distinct 16×16 RGBA pixel-art icons (`kubejs/assets/kubejs/textures/item/*.png`) and matching item model JSONs (`kubejs/assets/kubejs/models/item/*.json`) with 100% parity against `kubejs/startup_scripts/01_custom_items.js` and `kubejs/assets/kubejs/lang/en_us.json`.
- **Modpack & Resource Pack Branding:** Added 64×64 brass-cogwheel & wax-seal icon at `resourcepacks/bureaucracy_ui/pack.png` and repository-root `icon.png` (matching FancyMenu's `#121417` dark slate palette and `audit.rs` ≤64×64 texture constraint).
- **Authoritative Mod List & Lockfile:** Added `MODLIST.md` and `config/bureaucracy/mod_lockfile.json` covering all required core mods, libraries, UI/QoL mods, performance mods, optional Tom's Simple Storage integration, and banned-mod policy without fabricating file IDs or checksums.
- **Installation Guide:** Added `INSTALL.md` for client launcher setup, `.mrpack`/CurseForge staging via `meta_chain --release`, and dedicated server deployment.

### Verified (Static & Tooling)
- 227 canonical quests in `config/bureaucracy/Quests.md` and 11 generated FTB Quests SNBT files + `lang/en_us.snbt`.
- 65 Create processing recipes in `config/bureaucracy/recipes_manifest.json`.
- 47/47 Python runtime-inventory unit tests passing (`tools/test_runtime_inventory.py`).
- All KubeJS scripts syntax-checked and Biome-checked.

### Remaining Before Public Release
- Clean Forge `47.3.0` / Minecraft `1.20.1` client & server launch, in-game quest/recipe/schematic/Smart Halt/Villager Workers runtime acceptance, live screenshots, and JAR-hashed `.mrpack`/CurseForge export from a real `mods/` directory.
