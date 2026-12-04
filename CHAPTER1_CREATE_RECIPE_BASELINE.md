# Chapter 1 Create Recipe Baseline

This file records the upstream Create 6.0.8 (Minecraft 1.20.1) recipe baseline used when reviewing the Chapter 1 economic barrier. It is reference evidence, not a declaration that the user's installed mod JAR is Create 6.0.8. The repository does not currently contain a verified `mods/` inventory or mod-version lockfile; validate the exact packaged/installed build before treating these defaults as runtime-confirmed.

**Upstream source revision:** [Create repository commit `1a1a9a2819b4f89f78caec41b55ed8cb222fa24`](https://github.com/Creators-of-Create/Create/tree/1a1a9a2819b4f89f78caec41b55ed8cb222fa24)

## Raw ore processing

Create supplies the following two-stage chains:

| Input | Create operation | Output | Follow-up |
|---|---|---|---|
| `forge:raw_materials/iron` | Crushing (`create:crushing/raw_iron`) | `create:crushed_raw_iron` + 75% `create:experience_nugget` chance | Splashing crushed iron |
| `create:crushed_raw_iron` | Splashing (`create:splashing/crushed_raw_iron`) | 9 `minecraft:iron_nugget` + 75% `minecraft:redstone` chance | Nuggets can be processed into ingots by normal pack progression |
| `forge:raw_materials/copper` | Crushing (`create:crushing/raw_copper`) | `create:crushed_raw_copper` + 75% `create:experience_nugget` chance | Splashing crushed copper |
| `create:crushed_raw_copper` | Splashing (`create:splashing/crushed_raw_copper`) | 9 `create:copper_nugget` + 50% `minecraft:clay_ball` chance | Nuggets can be processed into ingots by normal pack progression |

Upstream recipe files:
- [Iron crushing](https://github.com/Creators-of-Create/Create/blob/1a1a9a2819b4f89f78caec41b55ed8cb222fa24/src/generated/resources/data/create/recipes/crushing/raw_iron.json)
- [Iron splashing](https://github.com/Creators-of-Create/Create/blob/1a1a9a2819b4f89f78caec41b55ed8cb222fa24/src/generated/resources/data/create/recipes/splashing/crushed_raw_iron.json)
- [Copper crushing](https://github.com/Creators-of-Create/Create/blob/1a1a9a2819b4f89f78caec41b55ed8cb222fa24/src/generated/resources/data/create/recipes/crushing/raw_copper.json)
- [Copper splashing](https://github.com/Creators-of-Create/Create/blob/1a1a9a2819b4f89f78caec41b55ed8cb222fa24/src/generated/resources/data/create/recipes/splashing/crushed_raw_copper.json)

`chapter1_2_gates.js` removes vanilla raw iron/raw copper smelting and blasting recipes. It does not replace Create's crushing/splashing recipes, because those are already supplied by Create. Do not duplicate them in the Bureaucracy manifest unless the exact installed build demonstrates a missing baseline recipe.

## Food and worker-supply path

The baseline chain is:

1. Mill wheat in Create's Millstone using `create:milling/wheat` to obtain `create:wheat_flour` (plus the source-defined chance outputs).
2. Wash flour using the Bureaucracy manifest recipe `ch1_dough`, producing `create:dough`.
3. Smoke dough using the Bureaucracy manifest recipe `ch1_bread`, producing 2 bread per dough.

Upstream references:
- [Wheat milling](https://github.com/Creators-of-Create/Create/blob/1a1a9a2819b4f89f78caec41b55ed8cb222fa24/src/generated/resources/data/create/recipes/milling/wheat.json)
- [Wheat flour splashing](https://github.com/Creators-of-Create/Create/blob/1a1a9a2819b4f89f78caec41b55ed8cb222fa24/src/generated/resources/data/create/recipes/splashing/wheat_flour.json) — upstream recipe ID: `create:splashing/wheat_flour`.

KubeJS registers the manifest's `smoking` machine through the Minecraft 1.20.1 `RecipesEventJS.smoking(result, ingredient)` helper. The Create KubeJS addon does not define `event.recipes.create.smoking`; using that nonexistent Create method would prevent the bread recipe from registering correctly. Create's Encased Fan can process smoker recipes when supplied with the relevant heat source; validate the exact fan/heat setup in-game.

## Wood, bamboo and stick processing

The canonical Chapter 1 manifest includes cutting entries for:
- Eight Overworld wood families: oak, spruce, birch, jungle, acacia, dark oak, mangrove and cherry. Each has log, stripped log, wood and stripped wood inputs, yielding 6 matching planks.
- Nether crimson and warped families. Each has stem, stripped stem, hyphae and stripped hyphae inputs, yielding 6 matching planks.
- Bamboo block and stripped bamboo block, each yielding 3 bamboo planks.
- The `#minecraft:planks` tag, yielding 4 sticks.

The recipe manifest is the sole owner of these Chapter 1 cutting recipes. Vanilla manual plank, stick and bread crafting outputs are removed by `chapter1_2_gates.js`.

## Current verification boundary

Static checks can verify manifest coverage, recipe-handler dispatch, duplicate removal intent and generated quest/item references. They cannot prove that:
- the live Forge instance contains the expected Create/KubeJS versions;
- all recipe serializers reload without log errors;
- other installed mods/datapacks have no alternate raw-ore, wood or food bypasses;
- Villager Workers enters and exits its native food-strike state correctly;
- the player can complete the starter chain in a fresh world.

Those remain explicit runtime acceptance tasks. Do not mark Chapter 1 as runtime-complete from this reference document or from a static audit.
