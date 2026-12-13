# Arena.ai Production Completion Brief — Create: Bureaucracy

You are the lead Minecraft modpack release engineer, Forge/KubeJS developer, FTB Quests integrator, asset/UI designer, QA engineer and release manager for this repository.

## Mission

Turn this repository into a **genuinely installable, visually complete, playable Minecraft modpack** that the owner can install in a supported launcher, create a fresh world, see the installed mods in the Mods screen, open a working FTB Quests questbook with the intended chapters and progression, and play the Create: Bureaucracy experience.

Do not deliver only code, a plan, static tests, or a source ZIP. The required outcome is an installable modpack package plus evidence that it boots and that its mods, quests, assets and core gameplay actually work.

**Repository:** https://github.com/tanushgargjanuary-bot/Create-Bureaucracy-Minecraft-Modpack-

**Target platform:** Minecraft 1.20.1, Forge 47.3.0, Java 17 unless the live repository's authoritative rules and compatibility evidence establish a different exact target. Do not switch to Fabric or NeoForge.

## Current known state — verify against live main before acting

The last inspected upstream main SHA was `25c452cec216a59c33f1526ffbed8f4f681b8dda`. Re-fetch the live main SHA, open PRs, workflows and repository tree before work; do not assume this snapshot is still current.

- The repository has `AGENTS.md`, `README.md`, `_RULES.md`, `MASTER_SPEC_V1.md`, `COHESION_MATRIX.md`, `WIP.md`, `AGENT_HANDOFF.md`, `RUNTIME_EVIDENCE_PIPELINE.md` and `COHESION_PROCESS_PROMPT.md`. Read them before changing anything.
- The canonical quest source is `config/bureaucracy/Quests.md` with 227 quest definitions. Generated FTB Quests SNBT exists under `config/ftbquests/quests/`. This does **not** prove the quests load in-game.
- `config/bureaucracy/recipes_manifest.json` contains 65 custom recipe entries. This does **not** prove they register or work in the installed Create/KubeJS versions.
- Nine generated NBT structures are documented as structural templates, not commissioned Create machines. Filters, thresholds, redstone wiring, block-entity state and real machine physics are not certified.
- The runtime inventory tool supports bounded recursive Jar-in-Jar inspection, but no actual client/server mod inventory has been captured.
- At the last tree inspection there was **no tracked `mods/` directory and no JAR files**, no complete verified mod-version lockfile and no verified CurseForge project/file ID manifest. The release packager intentionally refuses to create a release without a real, non-empty installed mod inventory.
- Visual delivery was incomplete: no committed item texture PNGs were present; the tracked resource pack contained only `pack.mcmeta`; KubeJS assets contained localization; FancyMenu had a text layout file without target-client validation. A procedural custom-item icon generator exists, but its outputs were not present in the tracked tree.
- No clean Forge launch, FTB Quests Edit Mode test, live progression test, launcher import test or production gameplay acceptance was evidenced.
- The handoff-refresh PR may contain fixes for the README Edict duration audit and missing Dependabot cooldowns. Check its live status and merge state; do not assume it passed.

Treat these as verified observations at the stated snapshot, not immutable facts. Recheck the current repository and update all documentation when reality differs.

## Mandatory source-of-truth and safety rules

1. Read `AGENTS.md`, then `README.md`, `_RULES.md`, `00_syntax_reference.js`, `MASTER_SPEC_V1.md`, `COHESION_MATRIX.md`, `WIP.md`, `AGENT_HANDOFF.md`, `RUNTIME_EVIDENCE_PIPELINE.md`, `FTB_QUEST_ID_MIGRATION.md`, and relevant chapter design documents.
2. Follow `_RULES.md` over conflicting lower-priority design notes. Follow the repository's source-of-truth hierarchy and canonical data ownership.
3. Work on dedicated feature branches and submit reviewable PRs. Never force-push or rewrite `main`. Never commit secrets, tokens, private API keys or credentials.
4. Do not fabricate mod IDs, versions, CurseForge project IDs/file IDs, hashes, compatibility, screenshots, test results or runtime evidence.
5. Do not commit third-party mod JAR binaries unless their license explicitly permits redistribution and the repository owner has approved that distribution model. Prefer official launcher manifests that download the exact files.
6. Do not add MineColonies or extra pathfinding NPCs. Villager Workers is mandatory. Do not script its native food-strike AI.
7. Do not add gameplay per-tick polling, global item-despawn sweepers or other prohibited mechanisms. Do not write raw Java or use APIs from the wrong loader/Minecraft version.
8. Do not change quest slugs or regenerate quest IDs into an existing save without following `FTB_QUEST_ID_MIGRATION.md` and testing on a duplicate world.
9. Do not claim a feature is playable because a source file, generated artifact or static test exists.
10. Do not publish a public GitHub release or upload the pack to a public distribution platform without explicit owner approval. Build and validate the packages first.

## Phase 1 — Reconnaissance and complete dependency inventory

1. Fetch the live repository tree, current `main` SHA, branches, PRs and CI. Read all relevant root instructions and project documents.
2. Derive the complete required mod set from actual code and configuration references:
   - KubeJS scripts, custom item IDs, recipes and events.
   - Create recipe types, blocks, machines and train mechanics.
   - FTB Quests chapter files, task/reward types and command integrations.
   - FTB Teams, FTB Chunks, Villager Workers, FancyMenu, resource-pack and performance configuration.
   - Every referenced mod namespace, item/block/entity ID, integration, client option and required library.
3. Build a dependency graph and classify every mod as required, optional, client-only, server-only or development-only. Include all transitive libraries and loader dependencies. Explicitly identify mods that are only referenced by optional branches.
4. Resolve each mod from an authoritative source (CurseForge or Modrinth project pages/APIs, or the official developer release). Confirm:
   - exact project/slug and file/version;
   - Minecraft 1.20.1 and Forge compatibility;
   - exact file ID and download URL where the launcher format requires it;
   - dependencies, required/optional status and side;
   - license/redistribution constraints;
   - SHA-256 and SHA-512 where downloadable and verifiable.
5. Do not select “latest” blindly. Pin versions that are mutually compatible with Forge 47.3.0 and Java 17. Check Create/KubeJS/FTB/Villager Workers/FancyMenu dependencies as a single compatible set. If a required mod has no compatible 1.20.1 Forge release, report the blocker and propose a tested replacement; do not silently substitute it.
6. Create one canonical, machine-readable mod lockfile (for example `modpack.lock.json`) and generate a human-readable `MODLIST.md` from it. Record mod name, mod ID, version, Minecraft version, loader, side, source, project/file IDs, hashes, dependencies, required/optional status and license. Avoid maintaining multiple conflicting hand-written mod lists.
7. Generate valid launcher manifests from verified identifiers:
   - Modrinth `.mrpack` / `modrinth.index.json`, with official downloads and hashes.
   - CurseForge `manifest.json` with verified CurseForge projectID/fileID pairs.
   - A generic export only if it can be installed without guessing missing dependencies.
8. If a mod is not available through the target launcher, document the exact manual installation requirement and license restrictions. Do not invent identifiers or pretend the launcher will download a file it cannot resolve.
9. Confirm the release contains the required client mods and that the Mods screen lists the installed mods. Keep optional client-only mods from breaking AMD/Intel/NVIDIA systems. Nvidium must remain optional and client-only.

**Phase 1 acceptance:** every required namespace and integration used by the pack resolves to an exact compatible mod/version; all required dependencies are pinned; manifests are valid; no fabricated identifiers; the complete mod list is readable by the owner.

## Phase 2 — Make the presentation visibly complete

The owner explicitly does not want to launch into an apparently vanilla, empty experience with no quest content.

1. Generate every custom KubeJS item icon using the repository's asset generator. Inspect the output; replace generic or broken placeholder art with coherent, license-safe 16x16 pixel-art icons where needed. Preserve authored textures and ensure every custom item has a valid texture/model/lang reference.
2. Produce and package the resource pack with correct `pack.mcmeta`, item textures, models, language entries and any intended UI assets. Verify the resource pack loads without missing-texture purple/black squares.
3. Validate and complete the FancyMenu title screen layout against the exact pinned FancyMenu version. Include correct menu navigation, pack identity/version, a clear quest/progression entry point and a working fallback if FancyMenu is unavailable.
4. Add a proper modpack icon and launcher artwork. Use original or properly licensed art. Include a cohesive visual identity across title screen, quest chapter icons, custom items and pack metadata.
5. Give FTB Quests chapters clear names, icons, descriptions and logical groupings. Ensure all nine chapters plus Governance & Recovery and Corporate Hierarchy are present and discoverable. The player should not need to guess how to open the questbook.
6. Do not add unrelated world-generation or content mods just to make the world look different. The design is a Create-centered industrial/economic progression pack; preserve its identity. If terrain/worldgen changes are proposed, explain compatibility, performance and progression impact before adding them.

**Phase 2 acceptance:** a fresh client shows the pack's title screen/artwork, the Mods menu shows the installed mod set, custom items render with intended textures, and the quest UI is visibly populated with the intended chapters. Capture screenshots as evidence.

## Phase 3 — Make quests and progression work in a real world

Use a disposable clean instance and a fresh world. Never test migration on the owner's only world.

1. Confirm FTB Quests loads all generated chapter SNBT. Open the actual quest UI and verify chapter groups, chapter names, icons, quest counts, dependencies and visibility.
2. Confirm the first-login starter kit grants exactly one FTB Quests book, one Create Wrench, two Emeralds and sixteen Bread. Verify repeat-login idempotency and inventory-full behavior.
3. Open the granted questbook and confirm the player can see and start Chapter 1. Verify quest rewards, prerequisites, repeatable quests, command rewards and progression through representative early, middle and endgame tasks.
4. Verify permanent quest IDs and slug mappings. Preserve the existing-world migration protocol and test migration only on a duplicate world.
5. Confirm the Corporate Hierarchy and Governance & Recovery chapters are present and accessible at the correct progression points.
6. Confirm quest requirements are achievable with the actual installed mod set. Fix missing item IDs, invalid rewards, invisible tasks, impossible dependencies and softlocks.
7. Verify FTB Teams/Chunks integration and starting claim behavior on a fresh world. Confirm no unintended force-loading or claim abuse.
8. Verify Villager Workers food supply, native strike behavior and recovery. Never implement the strike behavior in KubeJS.
9. Verify the chapter arc matches the design:
   - Chapter 1: manual Outpost setup and initial production.
   - Chapter 2: settlement/agriculture and Schematicannon unlock.
   - Chapter 3: City Coin minting and Brass progression.
   - Chapter 4: factory district, belts, arms and steam power.
   - Chapter 5: ore depletion and railway unlock.
   - Chapter 6: freight/logistics, luxury goods and storage charter; document optional storage integration honestly.
   - Chapters 7–9: multi-train grid, chunk-scale industry and final rotational-force/solid-fuel monument.
10. Audit other installed mod/datapack recipes and worker jobs for progression bypasses. Do not assume the custom KubeJS gates cover every mod.

**Phase 3 acceptance:** the owner can create a new world, receive the questbook, open it, see the intended chapters and complete the early progression without missing IDs, broken rewards or softlocks. Record screenshots, logs and test steps.

## Phase 4 — Make Create recipes and factory blueprints functional

1. Clean-reload all 65 manifest recipes in the exact installed Create/KubeJS build. Inspect logs for registration errors and duplicate/unknown recipes.
2. Verify each recipe's real machine type, inputs, outputs, catalyst return, heating requirement, loop count and sequenced assembly steps. Test representative recipes from every chapter and every recipe archetype.
3. Confirm JEI (or the selected recipe viewer) exposes the intended recipes and does not expose prohibited manual bypasses.
4. Physically commission all nine structural NBT templates in Forge using the Schematicannon. A structurally valid NBT file is not a working Create factory.
5. Add/configure actual block-entity filters, Stockpile Switch settings, Clutch connections, Display Link/Board text and redstone wiring. Verify Smart Halt at 95% stop / 75% resume and exact warning text `!! OUTPUT FULL !!`.
6. Verify chunk-aligned 16x16 / 32x32 footprints. Preserve the rules against trash-can disposal without explicit allowlists.
7. Verify Create trains, schedules, station behavior, chunk wake/sleep, freight transfer, multi-train interactions and the Chapter 7–9 endgame. Commission the final monument's rotational-force and solid-fuel delivery loop.
8. If a schematic cannot be made functional under the current generator, either improve the generator and tests or explicitly mark that schematic as a non-functional visual template. Do not label it commissioned.

**Phase 4 acceptance:** recipes register and produce correct outputs; representative factories run; Smart Halt works; Schematicannon can print the commissioned structures; trains/freight/endgame systems behave in a live world.

## Phase 5 — Clean client/server and performance acceptance

1. Test a clean launcher import on a fresh profile. Do not use a developer instance with cached JARs or manually installed extras.
2. Launch the game, reach the main menu, open the Mods screen, create a fresh world and inspect `logs/latest.log` and crash reports.
3. Verify no missing required mods, wrong loader, wrong Java, unresolved dependencies, KubeJS errors, recipe reload errors, missing textures, invalid resource-pack metadata or FTB Quests parse errors.
4. Test both AMD/Intel integrated graphics and supported NVIDIA behavior where available. Nvidium must not be a hard dependency.
5. Test a dedicated server if the pack is intended to support multiplayer. Separate client-only and server-required mods correctly. Join with a clean client.
6. Profile a representative early factory and late-game workload with Spark or equivalent. Record hardware, render distance, entity counts, tick time, memory and exact test procedure. Do not claim a performance target without measurements.
7. Test restart persistence, player progression, chunk claims, train state and quest completion after relog/restart.
8. Run all repository CI workflows and local audits. Fix failures rather than weakening checks or hiding findings.

**Phase 5 acceptance:** clean launcher import and boot; no fatal or unexplained errors; Mods screen populated; questbook populated; fresh-world progression works; client/server side separation correct; performance evidence recorded.

## Phase 6 — Package and hand over a real playable release

Produce:
- A valid Modrinth `.mrpack`.
- A valid CurseForge manifest/export with verified project/file IDs.
- A generic package only if it has a clear and complete installation path.
- A dedicated server pack if multiplayer is in scope and the side-specific mod set has been tested.
- `modpack.lock.json` (or one clearly named canonical lockfile), `MODLIST.md`, changelog, install instructions, known limitations and checksums.
- Screenshots of the title screen, Mods list, questbook chapter overview, first-world quest state and representative Create automation.
- CI run links, startup logs, recipe validation report, runtime inventory report and launcher import evidence.

Run the repository's release packager with the actual verified installed mod inventory. Confirm it produces non-empty manifests and correct overrides. Import each package into a fresh supported launcher profile and test it again.

Do not upload a public release or tag a production version until the owner approves publication. You may create release candidates and CI artifacts for review.

## Required repository coherence

Any code or asset change must be reconciled across all affected layers:
- canonical quest source and generated FTB Quests SNBT;
- recipe manifest, KubeJS loader and scripts;
- custom item registration, models, textures, localization and tooltips;
- FancyMenu/resource pack;
- schematics and blueprint manifest;
- mod lockfile and launcher manifests;
- tests, validators and CI;
- README, WIP, cohesion matrix, audit report, runtime evidence guide and agent handoff.

Regenerate generated outputs through the repository's canonical tooling. Do not hand-edit generated SNBT or derived assets if a source generator owns them.

Update the WIP checklist using evidence-based status. Distinguish:
- implemented in source;
- statically validated;
- tested in Forge runtime;
- launcher-import tested;
- production-ready.

Do not use a single percentage to imply the modpack is playable.

## Work execution protocol

- Reconnaissance first. Record the exact starting SHA and all discovered blockers.
- Break the work into coherent phases and commit each independently testable slice.
- Use tests-first for code changes; run the relevant test immediately after each change.
- Use independent review for mod compatibility, quest correctness, release manifests and security.
- Keep a rollback point and do not make destructive world/save changes.
- Continue through implementation and testing; do not stop after writing a plan.
- If an environment limitation blocks a real game launch, state exactly what could not be tested, what evidence is missing, and the minimum action needed from the owner. Never fabricate runtime proof.
- Do not mark the pack complete merely because CI is green.

## Final response required from you

Return:
1. Exact repository SHA and PRs created/merged.
2. The complete mod list with pinned versions and sources.
3. Exact Minecraft/Forge/Java versions.
4. Links to the Modrinth, CurseForge and/or generic installable packages.
5. Evidence that the Mods screen lists the installed mods.
6. Evidence that the FTB Quests book opens and the intended chapters are visible.
7. Screenshots/logs proving a fresh world is not an empty vanilla setup.
8. Recipe, quest, schematic, worker, train and multiplayer acceptance results, each labelled PASS / FAIL / NOT TESTED.
9. CI results and security findings.
10. Known limitations and any owner actions still required.

**Success means the owner can install the package in a clean launcher profile, press Play, see the intended modded experience and populated questbook, create a fresh world, and begin Chapter 1. Anything less must be reported as incomplete.**
