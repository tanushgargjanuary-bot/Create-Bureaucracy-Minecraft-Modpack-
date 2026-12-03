# Create: Bureaucracy — Project Rules

> Design reference for all future KubeJS scripts, FTB Quests configuration, factory blueprints, and progression decisions.

## 1. Platform and implementation boundaries

- **Target:** Minecraft 1.20.1 on **Forge**.
- KubeJS scripts and FTB Quests configurations are the supported implementation surface.
- Do not write Fabric or NeoForge scripts, mix loader APIs, or assume syntax from another Minecraft version.
- Do not write raw Java.
- Before implementing an event, recipe edit, or integration, verify the syntax and API against the installed Forge 1.20.1 mod versions. Do not invent event names, recipe IDs, item IDs, or integration APIs.
- Keep the repository's resume workflow: read `WIP.md`, then `_AI_SYNC.md`, search `/server_scripts/` for `// TODO: AI_RESUME`, and consult this file before designing factory pipelines.
- Every active gameplay KubeJS file must end with a `// TODO: AI_RESUME - [Next Step]` marker describing the next concrete task. The comment-only immutable reference file `kubejs/server_scripts/00_syntax_reference.js` is exempt.

## 2. Core philosophy and mechanics

### 2.1 The Economic Barrier (Zero-Touch)

**Player freedom is not the same as economic progression.**

- Players may break blocks and perform arbitrary manual actions. Do not block ordinary block breaking or punish a player for manually freeing a stuck NPC.
- Manual labor must not be a viable substitute for industrial progression. Manual mining, gathering, and crafting should not bypass the intended economic gates.
- Remove manual crafting recipes for progression-critical items using KubeJS.
- Raw ores must be processed by Create machinery—crushing and washing—before they become usable progression resources.
- In particular, vanilla furnace smelting must not turn raw iron or raw copper directly into usable ingots. The first coding sprint explicitly gates these furnace recipes.
- Preserve the distinction between **permitted actions** and **useful production**: players can still do things manually, but progression materials and products are earned through the intended automated chain.
- When implementing a gate, inspect the actual installed recipe set and close any unintended bypasses. Do not assume recipe IDs or recipe types without checking the pack's installed versions.

### 2.2 Battery Mode Workers

BANNED MOD: MineColonies. STRICT REQUIREMENT: Villager Workers. The food-strike AI is native to the Villager Workers mod and must not be scripted via KubeJS.

Villager Workers are production capacity powered by food availability, not entities that permanently die from hunger.

- Workers do not starve to death.
- When the food supply is exhausted, workers go on strike and their factories stop.
- Restoring the food supply resumes work immediately.
- A strike must not destroy or erase queued work, accumulated progress, or production state. Work resumes from where it stopped.
- Treat reliable food logistics as an industrial input and a settlement-wide operating requirement.

### 2.3 Endgame: Rotational Force and Heat

- Do not introduce complex fluid mods or make a complex fluid network the endgame's central challenge.
- The endgame power challenge is based on **Rotational Force and Heat**.
- Players must supply thousands of solid-fuel items—such as coal blocks or kelp blocks—to large arrays of Blaze Burners.
- Those arrays power a central, server-scale Monument.
- Design the final challenge around bulk solid-fuel production, transport, buffering, and reliable delivery at scale.

### 2.4 Friction and Release: Blueprinting

- **Chapter 1 is intentionally high-friction:** players build manually, block by block.
- Unlock the **Create Schematicannon in Chapter 2**, at the point where repeated manual construction would become tedious.
- This is a deliberate progression release, not a reason to remove the early manual-building experience.
- Later blueprint progression should reinforce chunk-aligned, reusable factory modules.

## 3. Factory failsafes and engineering standards

These requirements apply to every factory blueprint we design. They are acceptance criteria, not optional decoration.

### 3.1 Smart Halt — No Spills

Every factory blueprint must include:

1. A **Create Stockpile Switch** monitoring the output chest.
2. A redstone control connection from that switch to a **Clutch** on the factory's power input.
3. A threshold configured to halt production at **95% output capacity**.
4. A **Display Board** that visibly reports the exact warning text: `!! OUTPUT FULL !!`.

When the output chest reaches the 95% threshold, the clutch disengages power so the factory stops instead of continuing to produce items into an overflowing output path. The display board must make the halted/full state legible to players.

Do not mark a blueprint complete until the switch, clutch, threshold, and display behavior have all been tested together.

### 3.2 Trash Can Safety — Allowlist Only

- Overflow disposal must use **Create Brass Funnels** with explicit filters.
- The allowlist is limited to the specific junk items intended for disposal, initially:
  - Cobblestone.
  - Excess seeds.
- Do not configure a broad or unfiltered trash route.
- Rare, valuable, or otherwise unlisted items must be rejected by the trash funnel and remain safely on the belt. The intended failure mode is a clogged belt that alerts the player—not silent destruction of valuable items.
- Keep the allowlist narrow and deliberate whenever a new trash route is designed.

### 3.3 Entity Lag

- Use the **Clumps** mod to visually merge dropped experience orbs/items as intended by that mod's supported behavior.
- Never add aggressive global item-despawn logic in KubeJS.
- Do not solve entity-count problems by silently deleting player items or changing global item lifetime.

### 3.4 Chunk Grid and Blueprint Boundaries

- Design every blueprint on a grid of either **16×16 blocks (one chunk)** or **32×32 blocks (2×2 chunks)**.
- Align blueprint footprints and factory modules with FTB Chunks boundaries to make force-loading predictable.
- Belts crossing chunk boundaries must not shear, split, or lose items.
- Treat boundary crossings as explicit engineering interfaces: keep belt paths aligned, make hand-off points clear, and test the transition with the relevant chunks loaded and unloaded.
- Do not publish a blueprint until its footprint, boundary alignment, and cross-boundary item transport have been checked.

## 4. The nine-chapter progression arc

### Chapter 1 — The Outpost

- Establish a survival outpost with **5 villagers**.
- Power is limited to **hand-crank power**.
- Players build structures manually, block by block; this is the intentionally high-friction opening chapter.
- Establish the first food and worker-supply loop without bypassing the economic barrier.
- Keep raw iron and raw copper behind the Create processing requirement; vanilla furnace smelting must not bypass it.

### Chapter 2 — The Hamlet

- Introduce basic agriculture and reliable food production.
- Unlock **water wheels** as an early renewable source of rotational power.
- Unlock the **Create Schematicannon** here, releasing the deliberate Chapter 1 manual-building friction.
- Start transitioning from individual contraptions to reusable, chunk-aware factory modules.

### Chapter 3 — The Town

- Build the first mint.
- Automate paper and ink production.
- Use that automated supply chain to print **City Coins**.
- City Coins are the payment mechanism for high-tier workers.
- Unlock **Brass** in this chapter and use it to expand factory control and logistics.

### Chapter 4 — Factory District

- Introduce larger assembly lines and mechanical belts.
- Make production chains depend on reliable material flow and factory-level failsafes.
- Unlock and use **Steam Engines** as a major power step.
- Apply the Stockpile Switch → Clutch → Display Board standard to every factory blueprint.

### Chapter 5 — Railway Boom

- Local starter ore sources permanently deplete.
- Players must build **Create Trains** to transport ores from distant sources.
- Rail logistics become a required production input, not merely a convenience.
- Ensure station, loading, and unloading designs preserve item flow and do not bypass ore processing.

### Chapter 6 — Bureaucracy

- Automate luxury goods, specifically **cakes and books**, to support citizen upkeep.
- Treat these goods as planned, repeatable supply chains rather than manual crafting chores.
- Unlock **digital storage** in this chapter.
- Keep worker food and citizen upkeep reliable as the settlement's production network grows.

### Chapter 7 — Metropolis

- Introduce complex, multi-train logistics.
- Add chunk-loading scheduling as a core operational concern.
- Coordinate rail networks, factory inputs/outputs, and FTB Chunks force-loading.
- Test transfer and boundary behavior under realistic chunk-loading conditions.

### Chapter 8 — Megalopolis

- Unlock importing and deploying **chunk-sized blueprints** at scale.
- Supply and sustain **100+ NPCs**.
- Large-scale blueprint deployment must retain the 16×16 or 32×32 grid standard and all factory failsafes.
- Treat food, logistics, power, output capacity, and chunk loading as coupled city-scale systems.

### Chapter 9 — The Capital

- Build the final Monument.
- Funnel massive solid-fuel supply lines—thousands of coal blocks, kelp blocks, or other approved solid fuels—into large Blaze Burner arrays.
- Use Rotational Force and Heat to power the central, server-scale Monument.
- The final challenge is bulk solid-fuel throughput and dependable mechanical/thermal infrastructure, not a complex fluid-mod network.

## 5. Non-negotiable review checklist

Before approving a new progression gate, factory, or blueprint, verify:

- [ ] It targets Minecraft 1.20.1 Forge only and uses verified installed-version syntax.
- [ ] Manual actions remain possible, but do not bypass the intended automated progression economy.
- [ ] Raw ores cannot bypass Create processing to become usable metal.
- [ ] Every factory blueprint has a 95% Stockpile Switch → Clutch halt and a Display Board showing `!! OUTPUT FULL !!`.
- [ ] Every trash route is a Brass Funnel with an explicit junk allowlist; rare/unlisted items are rejected safely.
- [ ] No KubeJS global item-despawn workaround is introduced; Clumps handles the intended visual merging.
- [ ] The blueprint footprint follows a 16×16 or 32×32 chunk grid and boundary-crossing belts are tested.
- [ ] Worker food shortages cause a resumable strike, not worker death or lost progress.
- [ ] Chapter unlocks respect the nine-chapter arc and the Chapter 2 Schematicannon release.


## Pre-Flight Compilation (Meta-Chain)

The Meta-Chain Rust toolchain lives in `tools/meta_chain/` and runs four pre-flight stages in parallel: nearest-neighbor PNG downscaling, generation of the integer-indexed recipe lookup helper plus bulk-item NBT audit, culling of eligible internal model faces, and a parallel FTB Quests SNBT minifier that writes preview copies without overwriting source quest files. Players and developers must run `cargo run --release` from `tools/meta_chain/` before launching the game. To create a release staging directory, run `cargo run --release -- --release`; the release stage is invoked only after all four pre-flight passes succeed. The tool resolves repository paths from Cargo's manifest directory, so it does not depend on the caller's working directory.

The VRAM Squasher overwrites PNGs larger than 64 pixels in either dimension under `kubejs/assets/` and `resourcepacks/`; keep source control clean and review texture diffs after running it. It uses nearest-neighbor filtering to preserve pixel-art edges. The Recipe LUT is a generated static helper only; existing KubeJS recipes are not automatically indexed or redirected to it. The Mesh Culler modifies JSON models under `kubejs/assets/bureaucracy/models/block/` and removes eligible faces from elements whose face plane and in-plane bounds are internal to the 1–15 grid. Review generated diffs before packaging.

## 6. Performance-First Execution Tiers

The implementation hierarchy prioritizes load-time registration and discrete events. Runtime polling is prohibited.

### Tier 1 — Zero Runtime Cost
- Prefer static recipes and tags registered once at load time through ServerEvents.recipes.
- Do not implement continuous runtime checks when a load-time declaration can express the same rule.

### Tier 2 — Event-Driven JVM
- Use discrete player and item interactions, including ItemEvents.rightClicked and PlayerEvents.loggedIn.
- Per-tick polling is strictly prohibited. Do not use LevelEvents.tick, PlayerEvents.tick, or ServerEvents.tick for gameplay logic.

### Tier 3 — Native Offline Tooling
- Use the zero-dependency Rust repository validator at tools/validator to check SNBT structure, object IDs, dependencies, and KubeJS performance hygiene before launching Minecraft.
- Run it with cargo run --manifest-path tools/validator/Cargo.toml from the repository root. It must operate offline and use only the Rust standard library.

### Tier 4 — Emergency Java 17 Escape Hatch
- Reserved strictly for late-game chunk-level tracking (for example, Chapter 5 finite ore veins).
- Consider this tier only if Spark profiling demonstrates that a JVM-side implementation is necessary and primitive JVM arrays provide a measured benefit.
- This is an exception path, not permission to introduce routine Java code or bypass the supported KubeJS/FTB Quests implementation surface.

## 7. Hardware & Engine Optimization Standards (16GB RAM / 4GB VRAM)

These standards are mandatory for the target 16GB system with 4GB VRAM. Prefer predictable memory use, bounded contraptions, and low-overhead factory layouts.

### 7.1 Required Performance Mod Stack
The target pack performance stack includes:
- Embeddium
- ModernFix
- FerriteCore
- ImmediatelyFast
- Entity Culling
- Starlight
- Alternate Current
- AI Improvements
- Create: Threaded Trains
- Clumps
- Get It Together, Drops!
- Radium Reforged
- Recipe Essentials (O(1) recipe lookup caching)
- LinearReader (Zstd Level 4 region storage; replaces single-threaded Zlib .mca storage)

Treat these as required pack dependencies for the intended performance profile. Verify compatibility against the exact Minecraft 1.20.1 Forge builds before packaging an update.

### 7.2 Blueprint Build Rules
- Use **Create Item Vaults** for bulk item storage; do not build walls of vanilla chests as factory storage.
- Keep each Schematicannon / Super Glue selection inside a single bounding box. Avoid fragmented multi-box selections.
- Centralize Steam Engine drive shafts and distribute rotational power from a deliberate backbone rather than scattering independent drive lines.
- Enclose internal belts with Copycat blocks or solid casing where practical to reduce visual clutter and expose only required interfaces.
- Implement Smart Halt hysteresis: halt production at **95%** output capacity and resume only after storage falls to **75%** or below. This prevents rapid clutch toggling around a single threshold.
- Retain the existing Stockpile Switch → Clutch → Display Board fail-safe; the full-output warning remains exactly `!! OUTPUT FULL !!`.

### 7.3 JVM Allocation Rule
- Support configurable Java heap allocations across **4GB–10GB**, selected according to the actual host memory budget. Do not hardcode an 8GB initial heap.
- Use the following adaptive G1GC flag profile where G1GC is selected:
  `-Xms2G -XX:+UseG1GC -XX:+UnlockExperimentalVMOptions -XX:G1NewSizePercent=20 -XX:G1MaxNewSizePercent=40 -XX:G1ReservePercent=15 -XX:MaxGCPauseMillis=35 -XX:MinHeapFreeRatio=15 -XX:MaxHeapFreeRatio=30 -XX:G1PeriodicGCInterval=15000 -XX:+G1PeriodicGCInvokesConcurrent`
- Keep the maximum heap appropriate to the process allocation and leave headroom for the operating system, GPU driver, native allocations, and the other Minecraft process in split-process mode.
- Do not mask leaks or unbounded entity/contraption growth by increasing heap size. Profile first.

## 8. Advanced Runtime & Simulation Optimization Tiers

These are advanced deployment profiles. They are not all simultaneous JVM flags: **G1GC and Shenandoah are mutually exclusive collector selections**. Validate the chosen JVM build and every flag against the exact Java distribution before deployment.

### 8.1 JVM & GC Profiles
- **Experimental server profile:** GraalVM JDK 17 with Shenandoah GC (`-XX:+UseShenandoahGC`) and AppCDS. Confirm the selected GraalVM distribution actually includes Shenandoah and supports the required AppCDS workflow; otherwise use a compatible JDK 17 distribution or retain the supported baseline.
- **Adaptive client / G1 profile:** Use the G1GC flag string in §7.3. Do not combine it with `-XX:+UseShenandoahGC`.
- Benchmark startup, tick time, allocation rate, pause distribution, and long-session stability with Spark before treating either profile as the default.

### 8.2 Split-Process Mode
- Optional deployment topology: a headless local dedicated server allocated **4.5GB** plus a render-only client allocated **4.0GB**, connected over `localhost`.
- This isolates server simulation ticks from client rendering work, but both processes still compete for the same physical RAM, CPU, and memory bandwidth. Preserve operating-system and native-memory headroom; do not assume the two heap allocations represent total process memory.
- Validate server/client mod parity, local connection stability, and sustained tick performance before recommending this topology.

### 8.3 Macro-Simulation Freight Compression
- **Mandatory in Chapters 6–9:** use 64:1 Freight Crate packing for the supported bulk logistics streams.
- `kubejs:sealed_ore_crate` represents 64 raw iron; `kubejs:sealed_ration_crate` represents 64 bread.
- Pack and unpack through Create compacting and cutting recipes. This reduces the number of loose item stacks transported on belts/trains, but does not itself guarantee a 98% reduction in every entity or contraption workload.
- Expand crate coverage only with explicit recipes and chapter progression review; never silently discard or overwrite crate contents.

### 8.4 Additional Required Performance Tooling
- Add and compatibility-check these 1.20.1 Forge dependencies/tools:
  - Radium Reforged
  - Smooth Chunk Save
  - Chunk Sending
  - Spark profiler
- Spark profiling is required when evaluating the server-side effect of simulation, train, chunk-save, and logistics changes.


## 9. Tier 0: Bare-Metal Infrastructure & PGO

Tier 0 is an optional, host-specific deployment layer. It must be benchmarked and failure-tested; it does not replace the Forge 1.20.1 compatibility baseline.

### 9.1 Volatile World Storage and Persistent Sync
- The high-I/O server world may be hosted on a volatile RAM disk: ImDisk on Windows or tmpfs on Linux. This reduces storage-device I/O latency for world reads/writes; it does not make chunk loading literally zero-latency, since CPU, memory, serialization, and server tick costs remain.
- Use `tools/infrastructure/ramdisk_sync.bat` or `tools/infrastructure/ramdisk_sync.sh` to mirror the live `world` directory to persistent storage every 300 seconds.
- The scripts validate the source world marker before syncing. The mirror uses destination deletion semantics (`robocopy /MIR` or `rsync --delete`): destination-only files are deleted to match the source. Never point the destination at a directory containing unrelated data.
- A five-minute mirror is **not a backup guarantee**: a crash can lose up to the unsynced interval, and a live file-by-file copy is not a transactionally consistent world snapshot. Stop the server or use a filesystem/VSS snapshot for a consistent backup before relying on the copy for recovery.
- RAM disks are volatile. Ensure the persistent backup is healthy and tested before starting a world from RAM.

### 9.2 Optional Host Tuning
- CPU-affinity launchers and all host-specific OS tuning are opt-in and isolated under `tools/infrastructure/optional_extreme_tuning/`.
- They are not required for standard gameplay. Read that folder's `READ_ME_WARNING.md` before use.

### 9.3 GraalVM, AppCDS, and Profile-Guided Optimization
- Treat GraalVM Enterprise and PGO as an **experimental research path**, not a supported default for the Forge server.
- A representative heavy-factory workload can be profiled with JFR for JVM diagnostics. However, a JFR recording is not automatically a GraalVM Native Image PGO profile.
- GraalVM Native Image PGO requires an instrumented native executable (`native-image --pgo-instrument`), a representative training run that emits an `.iprof` profile, and a subsequent native-image build using `--pgo=<profile>`. This workflow optimizes a native executable at build time; it does not take a normal Forge server JAR plus a JFR recording and precompile Create kinetic math into native code. See the [GraalVM PGO workflow](https://www.graalvm.org/reference-manual/native-image/PGO/).
- Forge/Minecraft's dynamic mod loading, reflection, mixins, and runtime-generated content make a Native Image conversion a separate compatibility engineering project. Do not assume the complete modpack can be converted.
- AppCDS is a class-data sharing archive, not PGO or native machine-code compilation. Generate and use it only with a matching Java build and classpath; validate archive compatibility after Java or mod changes.
- The proposed flags `-XX:UseCGroupsForNode=false` and `-XX:SharedArchiveFile=bureaucracy.jsa` are **not approved baseline flags**. The first must be confirmed as a recognized option on the exact JVM; the second is usable only with a correctly generated compatible archive. Do not add either to production launchers until validated with that JVM's `java -XX:+PrintFlagsFinal -version` / startup test and an AppCDS dump workflow.
- Never claim that a training session alone compiles JVM code ahead of time. Keep normal HotSpot/Graal JIT operation as the production fallback and measure actual server tick time, startup, GC pauses, and throughput before adopting any experimental profile.


## 10. Sub-JVM & Native Kernel (Experimental)

### 10.1 Deferred JNI Integration
- The planned native compute boundary uses Java `ByteBuffer.allocateDirect(...)` and a future JNI bridge to pass a bounded buffer to the Rust cdylib in `tools/native_kernel`.
- The Rust scaffold exports `solve_supply_grid(ptr, len, demand_multiplier)`, mutating caller-owned f32 values in place. It remains an experimental compile target only.
- JNI integration is deferred until Chapter 6 profiling demonstrates a measurable logistics bottleneck. Do not add Java bridge code, native library loading, or a KubeJS call path before that evidence and explicit approval.
- `kubejs/startup_scripts/jni_bridge_placeholder.js.disabled` is documentation only and must remain disabled. Any future bridge requires explicit buffer lifetime, pointer bounds, alignment, synchronization, concurrency, native loading, and failure-handling review.

### 10.2 Validation
- Keep native-kernel code isolated from gameplay until a future JNI bridge has explicit pointer-lifetime tests, bounds checks, concurrency rules, and reproducible builds for the target OS/architecture.
- Host-specific timer, power-plan, GPU-driver, and CPU-affinity overrides are optional and documented separately in `tools/infrastructure/optional_extreme_tuning/READ_ME_WARNING.md`.


## Late-Game Macro-Optimization Standards (Chapters 7–9)

These standards govern Metropolis, Megalopolis, and Capital. They are mandatory design constraints for new late-game production and logistics systems.

### Multi-Block Virtualization — Bulk Pallet Processing
- Chapters 7–9 must compress multi-step processing chains into single-step **Bulk Pallet Processing** recipes.
- A pallet represents a defined batch of intermediate inputs and yields the corresponding processed batch in one recipe operation. Preserve explicit input/output ratios and provide a deliberate unpack/recovery path wherever the pallet is a transport container.
- Design around one repeatable pallet-processing cell rather than requiring players to copy-paste 10+ identical factories for throughput.
- This is a recipe/progression abstraction, not permission to silently delete intermediate materials or bypass chapter gates. Document each pallet's contents, ratio, and unlock chapter.

### Demand-Driven Outpost Sleep
- Remote rail outposts must combine the existing Smart Halt Stockpile Switch hysteresis (**95% stop / 75% resume**) with a Redstone Link that controls the outpost chunk loader and production clutches.
- At the 95% full threshold, stop production and disable the outpost chunk loader when no train is scheduled or inbound. The intended steady state is an unloaded outpost with no active block-entity/entity simulation in that chunk; this does not mean zero server-wide overhead.
- A train schedule/approach signal must wake the outpost and restore chunk loading before unloading begins. After the train drains storage to 75% or below, resume production and return to the normal demand-driven loading state.
- Never allow a sleeping outpost to unload before a scheduled train can safely reach its transfer interface. Test wake-up lead time, chunk boundaries, train arrival, unloading, and the 95%/75% hysteresis together.

### Zero-NBT Bulk Items
- All high-volume belt/train items—including kubejs:city_coin, kubejs:blank_scrip, sealed freight crates, and high-volume edicts—must remain strictly NBT-free.
- Use clean, stateless item IDs for bulk transport. Do not attach per-item serials, payload metadata, mutable counters, or custom CompoundTag data.
- The Meta-Chain pre-flight audit scans .js files in kubejs/server_scripts/ and kubejs/startup_scripts/ for .withNBT( and inline NBT payloads attached to kubejs:sealed_ore_crate, kubejs:sealed_ration_crate, kubejs:city_coin, or kubejs:blank_scrip; violations emit [TPS WARNING] diagnostics.
- Stateless stacks avoid per-stack tag comparisons and unnecessary tag serialization/network payload. The audit is a static heuristic, not a full JavaScript parser; review unusual dynamic ItemStack construction manually.


## 11. Hardware-Agnostic Forge 1.20.1 Performance Stack

### 11.1 Core Cross-Vendor Rendering (Mandatory)
- Require **Embeddium**, **Embeddium++**, **ImmediatelyFast**, **Entity Culling**, and **Flywheel** for the intended client rendering profile.
- Configure Flywheel to use its instancing backend where supported (the documented UI/config selector is commonly exposed as `/flywheel backend instancing`). Verify the exact command and backend availability against the installed Flywheel/Create build before deployment.
- Keep the core rendering path compatible with Intel, AMD, and NVIDIA hardware; do not make a vendor-specific renderer a dependency of pack startup.

### 11.2 Optional NVIDIA Accelerator
- **Nvidium** (Forge 1.20.1 port) is optional and client-only. It must never be referenced by KubeJS scripts, server configs, recipes, quests, or required mod dependencies.
- Intel/AMD systems must be able to remove `nvidium*.jar` without missing-mod crashes or gameplay/config changes.
- Treat the Forge 1.20.1 port as an optional compatibility-tested add-on, not a baseline requirement. Confirm the exact port, GPU/driver requirements, and Embeddium compatibility before enabling it.

### 11.3 Additional Mandatory Performance Mods
The intended expanded performance stack additionally includes:
- Saturn
- Redirector
- MemoryLeakFix
- AllTheLeaks
- FastSuite
- Enhanced Block Entities (EBE)
- FPS Reducer
- Fastload
- Icterine
- Connectivity
- Packet Fixer
- Smooth Boot (Reloaded)

All mods remain subject to exact Forge 1.20.1 build and dependency compatibility checks. Do not package incompatible or duplicate memory-management patches merely to satisfy a list; validate load order, mixin conflicts, and client/server side requirements.

### 11.4 Performance Verification Rubric
Use these as target acceptance thresholds under a documented, repeatable representative workload—not as guaranteed outcomes:
- Dedicated server simulation: **MSPT < 35 ms**.
- Client rendering: **1% low FPS > 60**.
- Garbage collection: **maximum observed GC pause < 35 ms**.
- Dedicated VRAM allocation: **< 3.2 GB** on a 4 GB GPU.

Record hardware, driver, Java build, mod versions, world/factory workload, measurement duration, and profiler source. Reject a configuration that meets an average while violating stability, thermals, or tail-latency targets.


## 12. Visual Identity & UI Polish Stack

### UI & Menus
- FancyMenu, Drippy Loading Screen, and Konkrete provide the optional menu/loading-screen presentation layer.
- Use dark slate #121417 with brass #D4AF37. Keep UI assets lightweight and avoid oversized textures or animated backgrounds that inflate VRAM use.
- Treat these as client-side presentation dependencies. Verify exact Forge 1.20.1 builds and required library versions before packaging.

### In-World & Recipe Clarity
- Jade is the inspection layer for Create SU/RPM state and Villager Worker hunger/food status, where supported by installed integrations.
- EMI provides visual recipe inspection, including Create Sequenced Assembly processing trees. Confirm the installed EMI/Create integration exposes the required categories.

### Questbook Hierarchy
- rsquare is the default shape for standard tasks.
- hexagon at 1.25d marks Bureaucracy Charters and Permits.
- octagon at 1.5d marks Chapter Gates and takes precedence when a quest ID is also designated as a permit purchase.
- Global questbook defaults use grid_scale 0.5d and progression_mode flexible.


The release packager stages only `config/`, `kubejs/`, `resourcepacks/`, and `schematics/` into `dist/Create-Bureaucracy-release/`, then writes `modpack_release_manifest.json` with pack version, Minecraft/Forge loader information, and excluded development/world directories. It is a clean directory staging tool, not a ZIP creator; mod binaries and launcher metadata remain separate distribution inputs.


## 13. Chapter 7–9 Release-Candidate QA Constraints

- Chapter 7–9 pallet items remain stateless and NBT-free. The alloy pallet represents 32 Brass Ingots plus 32 Sturdy Sheets; the solid-fuel pallet represents 32 Coal Blocks plus 32 Dried Kelp Blocks. Cutting must return both constituent batches in one recipe operation.
- The Capital Monument Core sequence uses one Industrial Alloy Pallet, one Solid-Fuel Pallet, and one Precision Mechanism per loop, over four loops. Do not use the Megalopolis Mandate as a Deployer input; it is not a reliable stackable automation input.
- /bureaucracy_bench is an operator-only synthetic test harness. It must remain event-driven, grant bounded sample kits, and never introduce tick polling or permanent player progression changes.
- Currency capacity blocker: the Chapter 7, 8, and 9 quest costs of 25,000 / 50,000 / 100,000 City Coins exceed ordinary player inventory capacity. City Coin is a normal 64-stack item and a 36-slot player inventory holds at most 2,304 coins (before accounting for other kit items). These totals exceed one normal inventory batch (36 main-inventory slots × 64 = 2,304 coins). With consume_items enabled, players can submit multiple batches, so the gates are not mathematically impossible; however, the current synthetic kits grant only 64 coins and do not fast-forward these large payments. Add a deliberate bulk-currency test workflow before claiming the QA kit can exercise these gates in seconds.
- Saturation is an instantaneous Minecraft effect. A 72000 tick duration passed to the effect API does not make it persist for 60 minutes; timed Sovereign Overdrive effects are Speed III, Haste III, and Night Vision.
- FancyMenu's title-screen copyright widget is not hideable through its supported vanilla-widget customization. Keep required copyright visible; hide only the branding and splash widgets requested. Use documented live placeholder IDs jvmcpu and gpuinfo.
