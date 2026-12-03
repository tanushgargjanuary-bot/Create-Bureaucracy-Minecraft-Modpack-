# Chapter 2 — Water-Wheel and Agriculture Baseline

**Target:** Minecraft 1.20.1 Forge with Create 6.0.8.  
**Upstream source revision:** [Create commit 1a1a9a2819b4f89f78caec41b55ed8cb222fa24](https://github.com/Creators-of-Create/Create/tree/1a1a9a2819b4f89f78caec41b55ed8cb222fa24).

This records upstream item IDs, crafting recipes and movement-actor behaviour. It is reference evidence, not proof that the user's installed JAR matches this revision. No duplicate recipes are added to `recipes_manifest.json`: Create already owns these crafting recipes and behaviours.

## Water wheels

| Progression item | Item ID | Source recipe | Ingredients |
|---|---|---|---|
| Water Wheel | `create:water_wheel` | `crafting/kinetics/water_wheel.json` | 1 Create Shaft + 8 items from `#minecraft:planks` |
| Large Water Wheel | `create:large_water_wheel` | `crafting/kinetics/large_water_wheel.json` | 1 Water Wheel + 8 items from `#minecraft:planks` |

A water wheel produces rotational power only when placed so flowing water drives it. Crafting or holding the item does not verify orientation, connected rotation or stress capacity.

## Agriculture actors

| Item | Item ID | Source recipe | Ingredients |
|---|---|---|---|
| Mechanical Harvester | `create:mechanical_harvester` | `crafting/kinetics/mechanical_harvester.json` | 4 Andesite Alloy + 2 items from `#forge:plates/iron` + 1 Andesite Casing |
| Mechanical Plough | `create:mechanical_plough` | `crafting/kinetics/mechanical_plough.json` | 3 Andesite Alloy + 3 items from `#forge:plates/iron` + 1 Andesite Casing |
| Millstone | `create:millstone` | Native Create kinetic block | No custom recipe is added here |

The Mechanical Harvester is a moving-contraption actor; it does not harvest crops while stationary. At the pinned source revision, `HarvesterMovementBehaviour` consults the server's `harvestPartiallyGrown` and `harvesterReplants` config values. When replanting is enabled, it removes one matching crop item from the drops and resets eligible crops to age zero. Confirm effective settings in the installed instance.

The Mechanical Plough is also a moving-contraption actor. Its movement behaviour invokes a hoe action on the block below and can break blocks with empty collision shapes. It tills eligible soil; it is not a seed planter and is not seed-handling automation.

## Chapter 2 quest gates

The canonical `config/bureaucracy/Quests.md` and generated `chapter_2_the_hamlet.snbt` align item tasks with named milestones:

- `@ch2:hamlet_01`: wheat stock for the farm.
- `@ch2:hamlet_02`: Water Wheel.
- `@ch2:hamlet_03`: Mechanical Harvester.
- `@ch2:hamlet_04`: Millstone.
- `@ch2:hamlet_14`: Large Water Wheel.
- `@ch2:hamlet_16`: Mechanical Plough for crop-row soil preparation.
- `@ch2:hamlet_19`: Clutch.
- `@ch2:hamlet_20`: Stockpile Switch.
- `@ch2:hamlet_21`: Display Board.

FTB Quests item tasks validate inventory possession, not a placed wheel, assembled bearing/piston contraption, correct actor facing, crop maturity, field coverage, redstone wiring or actual power. They cannot certify a working farm.

## Runtime acceptance

1. Verify the exact installed Create 1.20.1 JAR and confirm the source recipe IDs/ingredients above.
2. Craft and place the Water Wheel; confirm rotation direction and stress output with the actual water layout.
3. Assemble a moving contraption carrying a Mechanical Harvester; test crop growth stages, seed consumption, replanting, inventory capture, chunk boundaries and stop/restart.
4. Move a Mechanical Plough over dirt/grass; confirm it tills the intended row without breaking farmland/crops below it.
5. Mill wheat with Create's native `create:milling/wheat` recipe and trace flour through the Bureaucracy dough/bread chain.
6. Validate Chapters 1–3 in FTB Quests Edit Mode and complete the Hamlet branch in a fresh world.

Do not mark Chapter 2 runtime-complete until these checks pass.
