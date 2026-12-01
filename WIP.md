# WIP — First Coding Sprint

This checklist tracks the first implementation sprint. Keep completed items checked and update `_AI_SYNC.md` only when a milestone is actually complete.

## Phase 1

- [ ] Setup KubeJS syntax reference and Chapter 1 recipe gates (disabling vanilla furnace smelting for raw iron/copper)
  - [ ] Confirm the installed KubeJS, Minecraft 1.20.1, and Forge versions from the modpack files.
  - [ ] Establish a local reference for the installed Forge 1.20.1 KubeJS event and recipe APIs; do not use Fabric or NeoForge examples.
  - [ ] Inspect the installed recipe set and identify the exact vanilla furnace recipe IDs for raw iron and raw copper.
  - [ ] Remove the vanilla furnace smelting paths for raw iron and raw copper with the verified KubeJS recipe event/API.
  - [ ] Verify that Create crushing/washing remains the intended route from raw ore to usable materials.
  - [ ] Check for alternate recipe paths that would bypass the gate; record any additional bypasses before changing them.
  - [ ] Test in-game that raw iron/raw copper cannot be converted to usable ingots through the vanilla furnace and that the Create route still works.
  - [ ] Record the tested recipe IDs, relevant script path, and test result in this checklist.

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

- [ ] Forge 1.20.1 KubeJS syntax reference is established from the installed versions.
- [ ] Vanilla furnace smelting for raw iron and raw copper is blocked.
- [ ] The intended Create crushing/washing route remains functional.
- [ ] Chapter 1 recipe gates and quest requirements are documented and tested.
- [ ] No Fabric/NeoForge syntax or raw Java has been introduced.
