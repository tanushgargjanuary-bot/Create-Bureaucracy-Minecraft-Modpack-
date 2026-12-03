# Chapter 1 — Five-Worker Food Supply and Upkeep Loop

**Status:** source-level design baseline; not commissioned or runtime-tested.  
**Gameplay boundary:** Villager Workers owns worker AI and upkeep. KubeJS must not implement worker hunger, food strikes, work resumption, pathfinding, or a parallel NPC system.

## Native integration boundary

Villager Workers 2.1.0 is listed for Minecraft 1.20.1 Forge and requires Villager Recruits. Its documentation describes a Crop Farm with a 9×9 field, a Farmer that tills, plants and harvests configured crops, and a Storage Area that aggregates chests. A Storage Area can be assigned as a worker's upkeep source; the native Recruits upkeep system gathers food, payment and equipment from relevant chests.

The Cook profession can craft simple food recipes, including bread, when storage crafting is enabled. Do not use that optional path as the source of progression bread: it could bypass the pack's Create milling/washing/smoking chain.

This mod version is a compatible candidate, not evidence that it or its required Recruits dependency is installed in this pack. Confirm exact JARs before relying on these behaviours. The project's food-strike and resume requirement remains an in-game acceptance test.

## Intended production flow

```text
Villager Workers Farmer
    ↓ wheat + seeds
Farm Storage Area / input chest
    ↓ Create belts, funnels or controlled chest transfer
Create Millstone — native create:milling/wheat
    ↓ create:wheat_flour
Create washing — manifest ch1_dough
    ↓ create:dough
Create heated-fan smoking — manifest ch1_bread
    ↓ 2x minecraft:bread per dough
Bread buffer chest inside the worker Storage Area
    ↓ Storage Area assigned as upkeep source
Five workers' native Recruits upkeep
```

1. Place one Crop Farm and a Storage Area. Put the Farmer's input/output chests inside the Storage Area bounds and configure wheat in the Crop Farm.
2. Route wheat from storage into a Create Millstone. Keep the native Create milling recipe; do not duplicate it in the Bureaucracy manifest.
3. Continue through `ch1_dough` (flour washing) and `ch1_bread` (dough smoking), already canonical manifest recipes.
4. Return finished bread to a chest physically inside the Storage Area assigned as the upkeep source for each of the five workers. Check ownership, access and chest reachability.
5. Keep the food buffer visible to the operator. Use the pack's Smart Halt/storage standards to stop production safely when the output path is full.

## Explicit non-implementation

- No KubeJS worker AI, hunger timer, strike handler, pathfinding or work-resume script.
- No guessed worker item IDs, upkeep APIs, event signatures or command hooks.
- No assumed bread-consumption rate, buffer quantity or exact five-worker throughput.
- No automatic proof that a worker resumes at the same job/progress after food is restored.

## Five-worker commissioning test

1. Confirm exact Villager Workers and Recruits versions. Verify the native Storage Area upkeep-source UI exists in that build.
2. Start with five workers in a clean world. Assign the same accessible Storage Area as upkeep source to all five; confirm food is retrieved from the intended chest(s).
3. Run the Farmer's 9×9 Crop Farm; verify wheat/seed input, harvest and output deposit without manual intervention.
4. Run the Create mill/wash/smoke chain and return bread into the assigned upkeep storage.
5. On a disposable test copy, stop bread replenishment and observe the installed mod's no-food behaviour. Restore bread and verify work resumes without lost queued work or production progress. Do not intentionally delete workers or clear work areas.
6. Measure consumption and refill frequency from observed server behaviour. Size the buffer and Smart Halt threshold from those measurements, not invented values.
7. Repeat with all five workers active and with a full output chest/inventory. Review server and KubeJS logs.

Only mark the food loop accepted after all five-worker tests pass on the packaged runtime.
