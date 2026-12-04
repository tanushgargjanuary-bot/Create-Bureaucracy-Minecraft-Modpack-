# Runtime Evidence Pipeline

## Purpose

Static CI can prove that the repository is internally consistent. It cannot prove which Forge build or mod JARs a player actually installed, nor can it prove that recipes, quests, workers, claims, or Create machines work in a running game.

The new tools/runtime_inventory.py adds a separate, read-only evidence layer. It fingerprints an existing Forge instance and emits a JSON report. It does not launch Minecraft, modify the instance, upload logs, or mark gameplay acceptance complete.

## Capture an instance

Requires Python 3.11 or newer.

From the repository root, pass the launcher instance directory:

~~~powershell
python tools/runtime_inventory.py --instance-dir "D:\Games\CurseForge\Instances\Create Bureaucracy" --output runtime-evidence.json
~~~

Or supply the two input paths directly:

~~~powershell
python tools/runtime_inventory.py --mods-dir "D:\Games\MyInstance\mods" --latest-log "D:\Games\MyInstance\logs\latest.log" --output runtime-evidence.json
~~~

The output file is written atomically. The process exits with code 0 only when the inventory is classifiable and the startup log identifies the target Minecraft version under Forge. It writes a report and exits with code 2 when evidence is missing or ambiguous; do not suppress that exit code in automation.

## What is captured

- Exact Forge and Minecraft versions from Forge's startup fingerprint in latest.log.
- Every direct .jar file in the supplied mods/ folder.
- SHA-256 of each JAR's exact bytes.
- Every declared modId, version, display name, loader range, manifest version attributes, and dependency version range found in META-INF/mods.toml. Mod IDs are checked against Forge 1.20.1's official `^[a-z][a-z0-9_]{1,63}# Runtime Evidence Pipeline

## Purpose

Static CI can prove that the repository is internally consistent. It cannot prove which Forge build or mod JARs a player actually installed, nor can it prove that recipes, quests, workers, claims, or Create machines work in a running game.

The new tools/runtime_inventory.py adds a separate, read-only evidence layer. It fingerprints an existing Forge instance and emits a JSON report. It does not launch Minecraft, modify the instance, upload logs, or mark gameplay acceptance complete.

## Capture an instance

Requires Python 3.11 or newer.

From the repository root, pass the launcher instance directory:

~~~powershell
python tools/runtime_inventory.py --instance-dir "D:\Games\CurseForge\Instances\Create Bureaucracy" --output runtime-evidence.json
~~~

Or supply the two input paths directly:

~~~powershell
python tools/runtime_inventory.py --mods-dir "D:\Games\MyInstance\mods" --latest-log "D:\Games\MyInstance\logs\latest.log" --output runtime-evidence.json
~~~

The output file is written atomically. The process exits with code 0 only when the inventory is classifiable and the startup log identifies the target Minecraft version under Forge. It writes a report and exits with code 2 when evidence is missing or ambiguous; do not suppress that exit code in automation.

## What is captured

- Exact Forge and Minecraft versions from Forge's startup fingerprint in latest.log.
- Every direct .jar file in the supplied mods/ folder.
- SHA-256 of each JAR's exact bytes.
-  grammar.
- Duplicate mod IDs, unclassified JARs, unresolved version placeholders, missing/empty inventory, unreadable logs, and Minecraft-version mismatch.

The report uses JAR basenames rather than absolute instance paths. It does not include the contents of latest.log.

## Fail-closed conditions

The official Forge 1.20.1 `modId` grammar permits lowercase letters, digits, and underscores; it does not allow hyphens (the separate `namespace` property has a different grammar).

The inventory is blocked when the mods directory is absent or empty, a JAR cannot be read, a JAR lacks a single valid META-INF/mods.toml, metadata is malformed/oversized, a mod ID is invalid or duplicated, a version placeholder cannot be resolved, the Forge startup fingerprint is missing, or the runtime Minecraft version is not 1.20.1. Forge defines ${file.jarVersion} as a substitution from the JAR manifest's Implementation-Version attribute; the collector resolves only that documented token and blocks when the attribute is absent. See the [Forge 1.20.1 mod-file documentation](https://docs.minecraftforge.net/en/1.20.1/gettingstarted/modfiles/).

Dependency version ranges are recorded as declared metadata. The tool does not implement Maven range evaluation or claim that every mod is compatible with every other mod. A version range is not proof of a successful load.

## Acceptance boundary

A complete inventory means only that the installed JAR metadata and Forge startup fingerprint were captured without known inventory blockers. The JSON deliberately leaves:

- acceptance.gameplay as not_assessed;
- acceptance.release_import as not_assessed.

It does not verify clean recipe reloads, recipe output counts, quest progression/rewards, worker food-strike behavior, FTB Chunks claims, multiplayer, schematic printing/commissioning, server performance, or package import. Those require the exact running Forge instance and the corresponding recorded test evidence.

Do not commit a player's runtime-evidence.json to the repository unless the player explicitly intends to publish their installed mod list. Keep the report with the local test evidence or attach it to a release/acceptance review where appropriate.

## CI

The static audit runs the collector's Python unit tests against synthetic JARs and Forge-log fixtures. CI does not require or fabricate a real mods/ directory. Real inventory capture remains a local acceptance step against the target launcher instance.
