# WIP — First Coding Sprint

This checklist tracks the first implementation sprint. Keep completed items checked and update `_AI_SYNC.md` only when a milestone is actually complete.

## Phase 1

- [x] Setup KubeJS syntax reference and Chapter 1 recipe gates (disabling vanilla furnace smelting for raw iron/copper)
  - [ ] Confirm the exact installed KubeJS, Minecraft 1.20.1, and Forge versions from the modpack files. The repository currently has no mod manifest or version lockfile, so the installed KubeJS build still needs confirmation.
  - [x] Establish a Forge 1.20.1 KubeJS recipe-event reference in `kubejs/server_scripts/00_syntax_reference.js`; keep it documentation-only and immutable.
  - [x] Add `kubejs/server_scripts/chapter1_gates.js` to remove vanilla Minecraft furnace and blast-furnace recipes using raw iron and raw copper.
  - [ ] Inspect the installed Create recipe set and confirm exact recipe types, IDs, and outputs for the selected raw-ore processing route.
  - [ ] Decide and document the Chapter 1 processing chain: Create Crushing Wheels and/or Encased Fan washing, including expected outputs and yields.
  - [ ] Add the Chapter 1 Create processing recipes in a separate modular script or clearly isolated section after confirming the installed Create/KubeJS APIs.
  - [ ] Check for alternate recipe paths from other mods or datapacks that would bypass the raw-ore gate; record and close confirmed bypasses.
  - [ ] Run a clean server recipe reload and inspect the KubeJS log for script/recipe errors.
  - [ ] Test in-game that raw iron/raw copper cannot be smelted or blasted into ingots and that the intended Create processing route works.
  - [ ] Record the tested mod versions, recipe IDs, script paths, and test results here.

## Phase 2

- [ ] Audit Chapter 1 progression-item crafting recipes and list the manual-crafting bypasses that must be removed.
- [ ] Confirm that players retain ordinary block-breaking freedom while progression remains automation-gated.
- [ ] Draft the Chapter 1 FTB Quests progression requirements for the Outpost: five villagers and hand-crank power.
- [ ] Verify that no Chapter 1 quest accidentally grants or permits an item that bypasses the intended raw-ore processing route.

## Phase 3

- [ ] Run a clean startup and inspect the KubeJS/server log for script and recipe errors.
- [ ] Test recipe removal and the allowed Create processing path in a fresh or controlled test world.
- [ ] Review the Chapter 1 quest flow against `_RULES.md`.
- [ ] Update `_AI_SYNC.md` with the actual completed milestone and leave a `// TODO: AI_RESUME - [Next Step]` marker at the bottom of every active KubeJS file.

## Sprint exit criteria

- [ ] Forge 1.20.1 KubeJS syntax reference is confirmed against the installed build.
- [ ] Vanilla furnace smelting for raw iron and raw copper is blocked.
- [ ] The intended Create crushing/washing route is implemented and tested.
- [ ] Chapter 1 recipe gates and quest requirements are documented and tested.
- [ ] No Fabric/NeoForge syntax or raw Java has been introduced.
