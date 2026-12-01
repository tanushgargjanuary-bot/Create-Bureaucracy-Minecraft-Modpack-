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

From the repository root, run:

```sh
cargo run --release --manifest-path tools/meta_chain/Cargo.toml -- --release
```

After all pre-flight stages succeed, the packager stages:
- `dist/curseforge/` with `manifest.json` and `overrides/`.
- `dist/modrinth/` with `modrinth.index.json` and `overrides/`.
- `dist/Create-Bureaucracy-release/` for the generic source package.

The exports describe Minecraft 1.20.1 / Forge 47.3.0 and include `config/`, `kubejs/`, `resourcepacks/`, and generated `schematics/`. Mod binaries and launcher metadata are not included; the CurseForge/Modrinth manifests have empty mod-file lists. Add and pin the actual compatible mod dependencies before distributing a player-ready modpack.

## Automated Setup & Procedural Structure Files

The pack now ships a Flywheel client config request, FPS Reducer / ImmediatelyFast / Embeddium option files, and a first-world KubeJS setup hook. The hook applies `spawnRadius 4` and attempts Chunky circle pre-generation centered at 0,0 with radius 2500. **Chunky must be installed separately and its command/config behavior must be validated.** A 2500-block radius can generate tens of thousands of chunks and consume substantial disk space, CPU time, and memory; do not treat it as a lightweight startup operation.

The login hook grants four additional FTB Chunks force-load slots when the installed command succeeds. It does **not** claim chunks or force-load a specific 2x2 area; players still select their four chunks in the FTB Chunks map. Flywheel and performance config key compatibility is not yet confirmed against the exact packaged mod versions.

Meta-Chain generates nine gzip-compressed Minecraft 1.20.1 structure-format NBT scaffold files under `schematics/`. These are procedural placement prototypes, not yet certified Create Schematicannon blueprints: Create block-entity NBT, switch thresholds, 95%/75% hysteresis wiring, display text, orientation, and actual in-game paste behavior still require validation. The generated structures include the named Smart Halt component blocks but do not claim working automation until that validation passes.

**RAM allocation remains a launcher setting.** The modpack cannot reliably set the player's launcher heap allocation across CurseForge, Modrinth, Prism, and the vanilla launcher. Choose 4GB–10GB according to the host's actual RAM budget; do not allocate the full physical RAM to Minecraft. No automatic launcher RAM tuning is implemented.

## One-Click Windows Sync

Download **[BureaucracySync.exe](https://github.com/tanushgargjanuary-bot/Create-Bureaucracy-Minecraft-Modpack-/releases/tag/sync-latest)** from the latest sync release and double-click it. No repository checkout, PowerShell command, execution-policy change, Git, curl, or 7-Zip is required.

The executable embeds the PowerShell sync engine and runs it using Windows PowerShell 5.1, which is built into supported Windows installations. It automatically:

1. Finds the Minecraft instance using saved state and common launcher locations; opens a folder picker only when the correct instance cannot be identified.
2. Checks the GitHub branch SHA and skips downloads when already current.
3. Creates a rollback snapshot before deployment.
4. Updates only `config/`, `kubejs/`, `resourcepacks/`, and `schematics/`; it does not replace mods, saves, options, or server lists.
5. Audits SNBT/KubeJS integrity, applies the Nvidium compatibility guard, and copies `/reload` if Minecraft is running.

The executable stores its extracted script and sync state under `%LOCALAPPDATA%\CreateBureaucracy\SyncRuntime\`. Rollback snapshots remain inside the selected Minecraft instance under `.bureaucracy_rollback\`.

Optional command-line switches (for advanced use):

```text
BureaucracySync.exe -Force
BureaucracySync.exe -Rollback
BureaucracySync.exe -InstanceDir "D:\Games\MyInstance"
BureaucracySync.exe -Branch "release-candidate"
```

The build workflow republishes the latest executable whenever the sync engine or launcher changes. Windows PowerShell 5.1 runtime and launcher/GPU integration tests are still required; the executable wrapper does not convert static review into runtime validation.