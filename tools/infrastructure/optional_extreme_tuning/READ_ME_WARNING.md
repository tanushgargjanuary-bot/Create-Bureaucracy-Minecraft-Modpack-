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

## Optional Windows 11 Overrides

These are host-level experiments, not Minecraft requirements:

- Timer resolution: a host helper may request 0.5ms through `NtSetTimerResolution` where supported. Verify the accepted value and release the request when the helper exits.
- Dynamic tick: `bcdedit /set disabledynamictick yes` changes system-wide boot behavior, requires administrator privileges and reboot, and may increase idle power. Record the previous configuration and verify rollback first.
- Core parking: `CPMINCORES 100` requests all cores remain unparked on the selected AC power plan. Verify support and restore the previous setting after testing.
- GPU driver: for `javaw.exe`, test Threaded Optimization = On and Shader Cache Size = Unlimited only where the installed driver exposes those controls. A/B test frame time, VRAM use, and stability.

## CPU Affinity and Interrupts

- Windows launcher `launch_isolated.bat` uses `/affinity 0A`, selecting logical processors 1 and 3 (zero-based), and `/High`. High priority is not real-time priority.
- Linux launcher `launch_isolated.sh` uses `taskset -c 2,3`. Verify CPU topology with `lscpu` first.
- Process affinity does not isolate or relocate hardware interrupts. IRQ affinity, CPU isolation, and OS housekeeping placement require separate OS-specific configuration and testing.
- Never use real-time process priority for the Minecraft server.

## Measurement and Rollback

Capture baseline and tuned server MSPT/TPS, client frame-time percentiles, CPU frequency and temperature, power draw, memory use, and native allocation. Change one setting at a time. Reject changes that worsen stability, thermals, power use, or measured performance. Preserve the original boot and power-plan settings and a tested rollback procedure.


## Optional Nvidium GPU Guard

Run `tools/infrastructure/optional_extreme_tuning/gpu_guard.ps1` before first launch on Windows. It queries `Win32_VideoController`; when no NVIDIA adapter is detected, it renames optional `nvidium*.jar` files to disabled filenames under `mods/`. If adapter detection fails, the script fails closed and leaves the mod files unchanged. Review the script output before launching. Nvidium remains optional and client-only.
