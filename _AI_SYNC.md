Chapters 1–4 KubeJS progression logic and FTB Quests SNBT files are implemented. Chapter 4 adds the Industrial Boiler License, a reusable-catalyst Steam Engine recipe gate, and four sequential Factory District quests. Runtime validation of recipes, quest SNBT, item IDs, and actual Create assembly behavior remains pending.

Performance-First Polyglot Architecture is active: the zero-dependency Rust offline repository validator lives in tools/validator, and _RULES.md defines the four execution tiers. Run cargo run --manifest-path tools/validator/Cargo.toml from the repository root before launching Minecraft.

Engine-level performance configurations are locked in: config/create-server.toml applies the requested contraption and train caps, and config/modernfix-mixins.properties enables the requested ModernFix mixins. _RULES.md now defines the 16GB RAM / 4GB VRAM hardware, blueprint, Smart Halt hysteresis, and JVM allocation standards.


Advanced runtime rules are documented in _RULES.md, including mutually exclusive G1GC and Shenandoah profiles, optional split-process deployment, and additional profiling/performance dependencies. 64:1 freight crate items and Create pack/unpack recipes are committed for raw iron and bread. The Rust validator now scans KubeJS PNG assets for >64 KiB VRAM warnings and enforces config/create-server.toml maxBlocksMoved <= 256. Client adaptive memory tiers are implemented; all runtime/API compatibility checks remain pending.


Tier 0 bare-metal infrastructure is documented and scripted: guarded five-minute RAM-disk world mirrors for Windows/Linux, plus Windows/Linux CPU-affinity server launcher templates (now isolated under tools/infrastructure/optional_extreme_tuning/). _RULES.md records RAM-disk volatility and backup consistency caveats, the distinction between process affinity and IRQ isolation, and the actual GraalVM Native Image PGO/AppCDS constraints. Host-specific setup, restore drills, topology benchmarks, and JVM compatibility checks remain pending.


Sub-JVM/native-kernel and OS tuning scaffold committed: tools/native_kernel contains a zero-dependency Rust cdylib with null/zero-length guards and in-place supply-grid scaling tests. _RULES.md now lists Radium Reforged, Recipe Essentials, and LinearReader, and documents the future DirectByteBuffer/JNI boundary plus Windows 11 timer, dynamic-tick, core-parking, and GPU-driver overrides. No KubeJS gameplay scripts or FTB Quest SNBT files were changed. Cargo tests, JNI integration, mod-version compatibility, and host-specific OS benchmarks remain pending.

Meta-Chain Rust pre-flight toolchain scaffolded under tools/meta_chain. It runs the Nearest-filter PNG VRAM pass, writes the requested static recipe LUT helper, and applies geometry-guarded interior-face culling to custom block model JSON in parallel via Rayon. _RULES.md now requires cargo run --release from tools/meta_chain before launching the game and warns that image/model passes overwrite assets in place. Mesh unit-test fixtures are included but have not been run. Cargo compilation, broader fixture tests, in-game model validation, and confirmation/integration of the fixed LUT entries remain pending.


Meta-Chain pre-flight toolchain scaffolded in tools/meta_chain: parallel VRAM texture downscaling, static recipe LUT generation, and JSON model face culling. The generated LUT is a helper and is not yet wired into existing KubeJS recipe lookups; texture/model transformations require review after each run. Meta-Chain must be run with cargo run --release from tools/meta_chain before launching the game.

Villager Workers is now the strict worker mod requirement; MineColonies is explicitly banned. Battery Mode food-strike AI is native to Villager Workers and must not be reimplemented in KubeJS. JNI integration is deferred until Chapter 6 profiling demonstrates a bottleneck; the Rust cdylib remains experimental and the .js.disabled placeholder is non-executable. CPU-affinity launchers and OS timer/power/GPU overrides have been moved into tools/infrastructure/optional_extreme_tuning as opt-in experimental tuning.


Chapter 4 Factory District implementation committed: registered kubejs:boiler_license; removed existing Steam Engine output recipes and added the specified shaped recipe with .keepIngredient({ item: 'kubejs:boiler_license' }); added four sequential FTB Quests with the requested 16-character hexadecimal IDs and localization. The pre-existing Governance Tax Shop chapter/quest IDs collided with the requested Chapter 4 IDs, so Governance was remapped into the E-prefixed hexadecimal range with translation keys updated. Runtime recipe reload and FTB Quests Edit Mode validation remain pending. The Steam Engine item task does not independently verify an assembled Level 9 engine.
