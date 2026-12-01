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
