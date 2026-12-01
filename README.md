# Create: Bureaucracy (Minecraft Modpack)

> **[SYSTEM DIRECTIVE & DECISION ENGINE]**
> You are the autonomous lead technical architect for this Forge 1.20.1 modpack. 
> When told to "resume work", "sync", or "decide what's next", silently execute this loop before writing code:
> 
> **Step 1: State Assessment**
> Read `_AI_SYNC.md` to identify the current Chapter. Read `WIP.md` for active tasks.
> 
> **Step 2: The Logic Loop (Find the Gap)**
> For the current Chapter, evaluate these four pillars:
> 1. **Progression Gates:** Are vanilla recipes (e.g., manual plank crafting, manual smelting) disabled for this tier? 
> 2. **Automation Pipeline:** Are the custom Create/Villager Workers pathways built to replace those vanilla recipes?
> 3. **Failsafes:** Is the "Smart Halt" (Stockpile Switch -> Clutch -> Display Board) accounted for?
> 4. **Quests & Rewards:** Are FTB Quests (and 3-hour QoL Edicts) drafted for this tier?
> 
> **Step 3: Action Execution**
> * If a gap is found: Update `WIP.md`, append `// TODO: AI_RESUME - [Task]` to the active file, and write the code.
> * If all pillars are complete: Update `_AI_SYNC.md` to advance to the next Chapter, and restart this loop.

## 1. Core Philosophy: The Economic Barrier
Players can physically mine and build for decoration. However, manual labor is economically useless for progression. Vanilla crafting for planks, ingots, and machine parts is disabled via KubeJS. Raw materials MUST be processed by Create machinery or Villager Workers.

## 2. Hardcoded System Mechanics & Failsafes

BANNED MOD: MineColonies. STRICT REQUIREMENT: Villager Workers. The food-strike AI is native to the Villager Workers mod and must not be scripted via KubeJS.
* **Starter Kit:** Players spawn with a Foreman's Clipboard, Create Wrench, Hand Crank, 32 Planks, and a Worker Spawn Egg to bypass the "First Wood" softlock.
* **Battery Mode:** Villager Workers' native food-strike AI handles starvation: workers strike ("Zzz") and factories halt until food is restored. Do not reimplement this behavior in KubeJS.
* **Smart Halt (No Spills):** Every factory blueprint uses a Stockpile Switch (at 95% capacity) wired to a Clutch to cut power, plus a Display Board flashing "!! OUTPUT FULL !!".
* **Chunk Grid:** Blueprints are strict 16x16 or 32x32 grids to align with FTB Chunks force-loading.

## 3. The 9-Chapter Arc
1. **Outpost:** 5 villagers, Hand-cranks, basic wood/stone.
2. **Hamlet:** Water wheels, agriculture. Unlocks Schematicannon.
3. **Town:** Automate paper/minting for "City Coins". Unlocks Brass.
4. **Factory District:** Belts, mechanical arms, Steam Engines.
5. **Railway Boom:** Starter ores deplete. Create Trains unlock.
6. **Bureaucracy:** Luxury goods automation. Digital storage unlocks.
7. **Metropolis:** Multi-train gridlock management.
8. **Megalopolis:** Chunk-sized blueprints.
9. **Capital:** Massive solid-fuel lines to the final monument for rotational overload.


## Hardware & GPU Compatibility

The pack's baseline rendering stack must remain hardware-agnostic. Nvidium is optional and client-only. If using Intel or AMD integrated graphics, or any system without a supported NVIDIA adapter, remove `mods/nvidium*.jar` before first launch. No gameplay script or required configuration depends on Nvidium.


## Release Packaging

From the repository root, run the full Meta-Chain pre-flight and then stage a clean release directory:

```sh
cd tools/meta_chain
cargo run --release -- --release
```

Release staging runs only after the VRAM Squasher, integer Recipe LUT/NBT audit, Mesh Culler, and SNBT preview minifier all succeed. The staged output is `dist/Create-Bureaucracy-release/`, containing `config/`, `kubejs/`, `resourcepacks/`, `schematics/`, and `modpack_release_manifest.json`. Development tooling, build output, and world/save directories are excluded. The packager stages files; it does not create a launcher-ready archive or include mod binaries.


## Quick Local Sync (No Git Clone)

Run the PowerShell 5.1+ sync engine from the repository checkout. It downloads the selected GitHub branch archive directly; no Git clone, Git executable, 7-Zip, curl, or other external CLI is required.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\sync_pack.ps1
```

**Automatic instance discovery** checks, in order:

1. The saved instance path in `tools/.bureaucracy_sync_state.json`, if it still exists.
2. The current directory, script directory, and its parent when they contain both `mods\` and `config\`.
3. Standard CurseForge, PrismLauncher, Modrinth, MultiMC, ATLauncher and `.minecraft` roots on fixed drives, plus `gameDir` values in `launcher_profiles.json`.

Discovered candidates are ranked by a Bureaucracy folder name, Create 1.20.1 + KubeJS mod presence, and the latest `logs/latest.log` / `options.txt` timestamp. If no unique best candidate exists, a native folder picker asks you to select the instance once and saves the choice.

Useful options:

```powershell
# Re-apply the branch even when the saved commit SHA already matches.
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\sync_pack.ps1 -Force

# Select a particular instance without typing it into the script.
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\sync_pack.ps1 -InstanceDir "D:\Games\MyInstance"

# Sync a different branch (main is the default).
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\sync_pack.ps1 -Branch "release-candidate"

# Restore the newest pre-sync snapshot without contacting GitHub.
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\sync_pack.ps1 -Rollback
```

The engine checks the branch commit SHA first and skips archive download when the saved SHA matches. Before deployment it snapshots the existing `config\`, `kubejs\`, `resourcepacks\`, and `schematics\` folders under the instance's `.bureaucracy_rollback\`; only the newest three snapshots are retained. Deployment overlays only those four directories. It does not copy or replace `mods\`, `saves\`, `options.txt`, or `servers.dat`. If extraction, copying, or integrity validation fails, the previous four-directory state is restored automatically. The GPU guard only renames Nvidium JARs in `mods\`; its original filenames are recorded in each snapshot so rollback can reverse that rename without replacing the mod directory.

The post-sync audit checks ordered SNBT brace/bracket balance and rejects `LevelEvents.tick` outside `entity_sweeper.js`. If `javaw.exe` is running, the script copies `/reload` to the clipboard for an in-game KubeJS reload.

For a private repository, set `GITHUB_TOKEN` in the process or Windows User environment. If GitHub returns HTTP 401/404, the script prompts once using a masked secure-string input and persists the token to the Windows User environment. Treat that environment variable as a credential; remove it through Windows environment-variable settings when access is no longer required.
