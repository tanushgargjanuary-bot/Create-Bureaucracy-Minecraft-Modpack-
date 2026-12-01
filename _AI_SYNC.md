Chapters 1–3 KubeJS mechanics and FTB Quests SNBT files complete. Ready for in-game runtime testing before designing Chapter 4 (Factory District & Steam Engines).

Performance-First Polyglot Architecture is active: the zero-dependency Rust offline repository validator lives in tools/validator, and _RULES.md defines the four execution tiers. Run cargo run --manifest-path tools/validator/Cargo.toml from the repository root before launching Minecraft.

Engine-level performance configurations are locked in: config/create-server.toml applies the requested contraption and train caps, and config/modernfix-mixins.properties enables the requested ModernFix mixins. _RULES.md now defines the 16GB RAM / 4GB VRAM hardware, blueprint, Smart Halt hysteresis, and JVM allocation standards.
