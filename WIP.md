# WIP — Chapter 1 Core Loop

This checklist tracks implementation state. Mark code as implemented separately from runtime-tested behavior; do not advance the chapter until all four decision-engine pillars are verified.

## Chapter 1 — Outpost

### Progression gates and onboarding

- [x] Implement one-time first-login starter kit in `kubejs/server_scripts/starter_kit.js`.
  - [x] Use player persistent data to prevent repeated grants on subsequent logins.
  - [x] Include Create Wrench, MineColonies Supply Camp Deployer, Create Hand Crank, 32 Oak Planks, and 16 Bread.
- [x] Add `kubejs/server_scripts/chapter1_wood_gates.js` to remove recipe-based log-to-plank conversions and add Create Mechanical Saw cutting recipes for vanilla wood families.
  - [x] Remove vanilla crafting and other recipe-based log-to-plank paths.
  - [x] Add controlled Create cutting recipes for vanilla logs/wood, stripped logs/wood, Nether stems and hyphae.
  - [ ] Verify MineColonies worker output behavior in the installed MineColonies build; worker job outputs are not recipe entries and are not rewritten by this script.
- [ ] Confirm exact installed Minecraft, Forge, KubeJS, Create, and MineColonies versions from modpack files. No manifest/version lockfile is currently present in the repository.
- [ ] Run a clean server recipe reload and inspect the KubeJS log for script or recipe errors.
- [ ] Test first login, repeat login, inventory-full delivery, and persistent flag behavior in a fresh world.
- [ ] Test that vanilla crafting and all non-Create recipe conversions from logs to planks are absent.
- [ ] Test every supported log/wood variant on a Mechanical Saw and verify 4-plank output.
- [ ] Audit other mod/datapack recipes and MineColonies worker pathways for unintended progression bypasses.

### Automation pipeline

- [ ] Confirm MineColonies worker pathway that produces usable planks, or explicitly decide that worker-produced logs must also pass through a Mechanical Saw.
- [ ] Implement and test the Chapter 1 raw-ore Create crushing/washing chain; see `chapter1_gates.js` TODO.
- [ ] Build first food and worker-supply production loop for the five-villager Outpost.

### Failsafes

- [ ] Draft the Chapter 1 factory blueprint standard: Stockpile Switch at 95% -> Clutch -> Display Board showing exact text `!! OUTPUT FULL !!`.
- [ ] Confirm the starter Outpost layout respects a 16x16 or 32x32 FTB Chunks grid.

### Quests and rewards

- [ ] Draft FTB Quests for starter-kit acquisition, first worker deployment, and the Chapter 1 progression gates.
- [ ] Draft the Chapter 1 3-hour QoL Edicts and define their rewards/unlock conditions.

## Sprint exit criteria

- [ ] Confirm all active scripts against the exact installed mod versions.
- [ ] Complete fresh-world and multiplayer login tests.
- [ ] Verify wood processing and raw-ore processing have no unintended recipe bypasses.
- [ ] Complete all four Chapter 1 decision-engine pillars before advancing `_AI_SYNC.md`.
- [ ] Ensure every active KubeJS script ends with a `// TODO: AI_RESUME - [Next Step]` marker.
