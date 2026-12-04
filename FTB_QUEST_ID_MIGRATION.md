# FTB Quests Permanent-ID Migration Plan

**Scope:** Existing worlds created before permanent slug-derived quest IDs.  
**Status:** deterministic IDs are implemented and statically audited; an existing-world migration is **not** certified.

## 1. Current ID contract

The canonical source is `config/bureaucracy/Quests.md`. Every quest has a permanent, unique slug such as `@ch2:hamlet_02`, `@gov:emergency_starter_kit`, or `@corp:rung_5_regional_governor`.

Meta-Chain derives quest IDs from the slug using 64-bit FNV-1a. Task, reward, and command IDs use deterministic suffixes derived from that same slug. The current audit verifies all 227 canonical slugs against generated quest IDs and localization title keys. It also rejects a changed slug when the generated quest IDs have not been migrated.

Changing a permanent slug changes its derived ID. Do not rename a slug as a copy-edit. Treat it as a data migration.

## 2. Mandatory backup protocol

Before changing generated quest data in an established save:

1. Stop the server cleanly. Do not copy a world while it is being written.
2. Make a full, separate backup of the entire world directory and the server/modpack configuration used with it. Preserve player data and all mod data; do not back up only the visible quest files.
3. Record the exact pack, Forge, FTB Quests and Meta-Chain versions and the source commit used to create the backup.
4. Keep the original backup immutable. Perform all migration experiments on a duplicate world.
5. Verify that the duplicate can be restored and opened before testing any quest migration.

A file-level backup of generated SNBT alone is not a world backup.

## 3. Mapping and migration procedure

There is no automatic world-save migration in this repository. The safe procedure is:

1. Preserve the old generated quest files from the save's original pack version.
2. Generate the current quest files on a disposable repository copy.
3. Build an explicit old-ID → permanent-slug → new-ID mapping. Match using chapter/group and quest semantics, not title text alone; titles can be edited or duplicated.
4. Review every mapping for one-to-one correspondence. Do not guess when an old quest cannot be uniquely mapped.
5. Inspect the installed FTB Quests save format and its progress/claim/party references in the exact target mod JAR before writing any converter. No data-file paths or serialized progress keys are assumed by this plan.
6. On the duplicate world, migrate only using a converter whose read/write behavior is validated against that exact format. Preserve unrecognized fields and unrelated quest state.
7. Open the duplicate in the target pack and verify chapter visibility, completed tasks, dependencies, rewards, claimed rewards, repeatable quests, party/shared progress and reissues.
8. Restart the server and repeat the checks. Compare before/after world and quest data for unrelated changes.

If the installed FTB Quests format cannot be safely identified, do not write a converter. Start a new world or keep using the old compatible quest data until a verified migration exists.

## 4. Acceptance gate

An existing-world migration is accepted only after:
- a full backup was restored successfully;
- all 227 canonical slug/ID pairs pass the repository audit;
- all old IDs are either mapped uniquely or explicitly retired with an approved progression decision;
- a duplicate world preserves player/party progress and reward state after load and restart;
- FTB Quests Edit Mode and normal gameplay show no broken dependencies or duplicate rewards.

Current automated tests prove deterministic source IDs, uniqueness, localization parity and rejection of a slug rename without an ID update. They do **not** prove the FTB Quests runtime save migration.

## 5. References

- Canonical source: `config/bureaucracy/Quests.md`
- ID derivation: `tools/meta_chain/src/quest_compiler.rs`
- Static contract: `tools/meta_chain/src/audit.rs`
- Current acceptance checklist: `WIP.md`
