# Runtime Evidence Pipeline

## Purpose

Static CI can prove repository consistency. It cannot identify the exact Forge build and mod JARs installed in a launcher instance, and it cannot prove recipes, quests, workers, claims, or Create machines work in a running game.

`tools/runtime_inventory.py` adds a read-only evidence layer. It fingerprints an existing Forge instance and writes a JSON report. It does not launch Minecraft, change the instance, or upload logs.

## Capture an instance

Requires Python 3.11 or newer.

From the repository root:

~~~powershell
python tools/runtime_inventory.py --instance-dir "D:\Games\CurseForge\Instances\Create Bureaucracy" --side client --output runtime-evidence.json
~~~

Or provide both paths explicitly:

~~~powershell
python tools/runtime_inventory.py --mods-dir "D:\Games\MyInstance\mods" --latest-log "D:\Games\MyInstance\logs\latest.log" --side server --output runtime-evidence.json
~~~

The report is written with a unique, exclusively created temporary file in the destination directory, then atomically replaced. Existing predictable `.tmp` paths are never followed. The process exits with code 0 only when the inventory is classifiable and the Forge startup fingerprint identifies Minecraft 1.20.1 on Forge 47.3.0, the pack's declared release target. It writes a blocked report and exits with code 2 when evidence is missing, ambiguous, or does not match either target version. Do not suppress that exit code in automation.

## Captured evidence

- The Forge and Minecraft versions printed in `logs/latest.log`.
- Every direct/top-level `.jar` file and each declared Forge Jar-in-Jar archive, recursively inspected in memory without extracting files.
- SHA-256 of each JAR's exact bytes.
- Every top-level and embedded-candidate `mods.toml` mod ID, version, display name, loader range, manifest version attributes, and dependency declaration.
- Mandatory dependency presence is checked against top-level mod metadata and top-level installed mod IDs only. Embedded mod IDs are recorded as unresolved candidates, not confirmed loaded mods. (`client` by default; use `--side server` for a dedicated server). Missing optional dependencies are recorded but do not block the inventory. Forge and Minecraft are treated as present only when their runtime fingerprint is found. It rejects unresolved placeholders in the mod version, loader range, and dependency ranges.
- Duplicate mod IDs, unclassified JARs, unresolved versions, missing/empty inventory, unreadable logs, malformed metadata, and Minecraft-version mismatches.

The report uses JSON schema version 2: `inventory.mods` contains top-level mod records, while `inventory.embedded_mod_candidates` contains metadata from nested candidate JARs. `classified_mod_count` counts both groups; `top_level_mod_count` and `embedded_candidate_mod_count` separate them. The report records JAR basenames rather than absolute instance paths. It does not include log contents. The JSON `inventory.dependency_assessment` object carries machine-readable scope values: `top_level_mods_toml_presence_only`, `recursive_bounded` for Jar-in-Jar inspection, `not_evaluated` for Jar-in-Jar selection, and `not_evaluated` for mod dependency version-range semantics. Embedded archive paths, coordinates, SHA-256 hashes, nesting depth and mod metadata candidates are included. A dependency found only in an embedded candidate is reported as `candidate_only_unresolved`, not as confirmed present.

## Forge 1.20.1 metadata rules

The official Forge 1.20.1 `modId` grammar is `^[a-z][a-z0-9_]{1,63}$`: lowercase letters, digits and underscores only. The separate `namespace` property has a different grammar. The collector rejects invalid mod IDs rather than treating namespaces as mod IDs. See the [Forge 1.20.1 mod-file documentation](https://docs.minecraftforge.net/en/1.20.1/gettingstarted/modfiles/).

Forge's standard `file.jarVersion` token is resolved only from `Implementation-Version` in the main section of `META-INF/MANIFEST.MF`. Per-entry sections are ignored, duplicate main attributes are rejected, and the collector blocks if the implementation version is absent or unresolved.

Dependency version ranges are recorded verbatim as declared metadata. The tool does not implement Forge/Maven version-range evaluation and does not claim every mod is compatible with every other mod. A declared range is not proof of a successful load.

### Jar-in-Jar and transitive dependency limitation

Forge supports nested Jar-in-Jar dependencies described by `META-INF/jarjar/metadata.json`. The collector expands only archives explicitly declared by Forge Jar-in-Jar metadata. It reads them in memory, validates safe relative ZIP paths, rejects duplicate metadata/path entries and repeated archive hashes, and applies limits: 64 MiB per archive/embedded entry, 10,000 ZIP entries per archive, 128 embedded archives per capture, nesting depth 4, 256 KiB Jar-in-Jar metadata, and 256 MiB cumulative decompressed bytes. Embedded libraries without `mods.toml` are recorded as libraries; embedded JARs with mod metadata are recorded as candidates, not confirmed loaded mods. Forge 1.20.1 delegates Jar-in-Jar selection to `JarSelector`: it intersects the declared Maven version ranges for each group/artifact, chooses a recommended version when applicable or otherwise the highest candidate within the combined range, and lets forced top-level source JARs override nested candidates. Until the actual selected archive is captured, a nested mod ID is reported as `candidate_only_unresolved` and is not counted as confirmed present. See the [Forge 1.20.1 JarInJarDependencyLocator](https://github.com/MinecraftForge/MinecraftForge/blob/1.20.1/fmlloader/src/main/java/net/minecraftforge/fml/loading/moddiscovery/JarInJarDependencyLocator.java) and [JarJar selector implementation](https://github.com/MinecraftForge/JarJar/blob/main/selector/src/main/java/net/minecraftforge/jarjar/selection/JarSelector.java). This does not establish undeclared archives, actual selection or version compatibility.

Bounded Jar-in-Jar metadata expansion is implemented. Forge resolver selection and dependency range semantics remain unevaluated. Do not hand-roll a partial Maven range parser and label it Forge-compatible; capture Forge's actual selected archive/runtime evidence or execute the exact resolver implementation. Do not hand-roll a partial Maven range parser and label it Forge-compatible.

## Fail-closed behavior

The report is blocked when the Forge version is not 47.3.0, the Minecraft version is not 1.20.1, the mods directory is absent or empty, a JAR cannot be read, a JAR lacks exactly one valid `META-INF/mods.toml`, metadata is malformed or oversized, a mod ID is invalid or duplicated, a mod/loader/dependency version placeholder cannot be resolved, the Forge startup fingerprint is missing, or a mandatory dependency is missing for the selected side.

JARs that cannot be classified are not silently ignored. Review those entries against the actual launcher installation before deciding whether they are valid libraries or invalid mod files.

## Acceptance boundary

A `complete` report means top-level and explicitly declared bounded Jar-in-Jar metadata, visible dependency presence checks and the Forge startup fingerprint were captured without known inventory blockers. It does not establish Forge resolver selection, undeclared/transitive dependency closure or version compatibility. The JSON deliberately leaves:

- `acceptance.gameplay` as `not_assessed`;
- `acceptance.release_import` as `not_assessed`.

The collector does not verify recipe reloads or output counts, quest progression or rewards, worker food-strike behavior, FTB Chunks claims, multiplayer, schematic printing or commissioning, server performance, or package import. These require the exact running Forge instance and corresponding test evidence.

Do not commit a player's `runtime-evidence.json` unless they intend to publish their installed mod list. Keep the report locally or attach it to a deliberate acceptance review.

## CI

The static audit runs the collector's unit tests against synthetic JARs and Forge-log fixtures. CI does not require or fabricate a real `mods/` directory. Real inventory capture remains a local acceptance step against the target launcher instance.
