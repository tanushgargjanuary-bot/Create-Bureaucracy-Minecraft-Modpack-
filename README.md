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