# Optional Extreme Tuning — Read Before Use

These files and instructions are optional, experimental hardware overrides for
late-game deployments targeting 16GB RAM / 4GB VRAM systems pushing 500+ workers.
They are not required for standard gameplay and are not part of the supported
default launch path.

Apply one change at a time, record the original setting, benchmark before and
after, and preserve a tested rollback path. CPU affinity does not isolate
hardware interrupts. Windows boot and power-plan changes affect the host OS,
not just Minecraft, and may increase power use or temperature.

Do not apply these settings blindly. Verify CPU topology, GPU driver support,
JVM compatibility, thermals, stability, and world backup integrity first.
