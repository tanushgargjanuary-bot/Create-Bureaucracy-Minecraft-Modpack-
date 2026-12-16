# Installing Create: Bureaucracy

**Target Platform:** Minecraft `1.20.1` · Forge `47.3.0` · Java `17`  
**Recommended RAM:** `4–6 GB` allocated (`-Xmx6G`)

## Option 1: Prism Launcher / MultiMC / Modrinth App (Manual Instance Setup)

1. Create a new **Minecraft 1.20.1** instance with **Forge 47.3.0** and **Java 17**.
2. Install the required mods listed in [`MODLIST.md`](MODLIST.md) (Core Gameplay, Required Libraries, and UI/Branding mods). Do **not** install MineColonies.
3. Copy these repository directories into the instance's `.minecraft/` folder:
   - `config/`
   - `kubejs/`
   - `resourcepacks/`
   - `schematics/`
4. Launch the game, enable the `bureaucracy_ui` resource pack if not auto-enabled, and create a new world.
5. On first login, you automatically receive:
   - 1× FTB Quests Book
   - 1× Create Wrench
   - 2× Emeralds
   - 16× Bread

## Option 2: Building `.mrpack` & CurseForge Packages from an Installed `mods/` Directory

Once you have a verified Forge 1.20.1 `mods/` folder:

```bash
# 1. Capture runtime inventory & verify Forge 47.3.0 / MC 1.20.1 compatibility
python3 tools/runtime_inventory.py --mods-dir /path/to/instance/mods --output runtime_inventory_report.json

# 2. Stage Modrinth (.mrpack layout), CurseForge manifest, and generic release bundle
cargo run --release --manifest-path tools/meta_chain/Cargo.toml -- --release --mods-dir /path/to/instance/mods
```

Staged packages are written to `dist/modrinth/`, `dist/curseforge/`, and `dist/Create-Bureaucracy-release/`.

## Dedicated Server Setup

1. Install Forge `47.3.0` for Minecraft `1.20.1` on Java `17`.
2. Install all mods marked `Side: Both` or `Server` in [`MODLIST.md`](MODLIST.md) (omit client-only mods: FancyMenu, Konkrete, Melody, Embeddium).
3. Copy `config/`, `kubejs/`, and `schematics/` to the server root.
4. Start the server and verify `/reload` completes with zero KubeJS errors.
