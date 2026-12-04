# Chapter 6 — Cake Supply and Storage Charter Integration

**Target:** Minecraft 1.20.1 Forge with Create 6.0.8.  
**Status:** source-level progression correction and automation design; not commissioned in Forge.

## 1. Storage Charter dependency correction

The previous quest order was circular:
- The Item Vault recipe requires `kubejs:storage_charter` as a retained catalyst.
- The Item Vault quest was a prerequisite for the Storage Charter quest.
- The only other Charter reward was a later recovery/reissue quest.

The canonical progression is now:

```text
Press books at scale (@ch6:bureaucracy_08)
    ↓ 16 Paper task
Unlock the storage charter (@ch6:bureaucracy_10)
    ↓ reward: 1 Storage Charter
Supply Item Vault modules (@ch6:bureaucracy_09)
    ↓ 8 Item Vault task
Optional terminal component (@ch6:bureaucracy_11)
```

The generated Chapter 6 quest artifacts and dependencies are synchronized. The Item Vault crafting recipe still retains the Charter via `.keepIngredient('kubejs:storage_charter')`. The governance-shop lost-charter reissue remains a recovery path; it is no longer the first obtainable Charter.

## 2. Citizen cake production line

The vanilla Java cake recipe is a 3×3 shaped crafting recipe:

| Row | Slot 1 | Slot 2 | Slot 3 |
|---|---|---|---|
| Top | Milk Bucket | Milk Bucket | Milk Bucket |
| Middle | Sugar | Egg | Sugar |
| Bottom | Wheat | Wheat | Wheat |

**Inputs per cake:** 3 Milk Buckets, 2 Sugar, 1 Egg, 3 Wheat. Java crafting returns the three empty buckets as recipe remainders. This is a vanilla recipe, so do not duplicate it as a custom `recipes_manifest.json` recipe.

Create's Mechanical Crafter can automate shaped crafting layouts. Intended installation:
1. Keep cow access and empty buckets in a dedicated milk input area; use the normal bucket-on-cow interaction in the test world.
2. Produce sugar from sugar cane and wheat from the Chapter 2 crop line; collect eggs from a chicken area.
3. Arrange nine Mechanical Crafters to match the vanilla 3×3 pattern. Configure the output paths to converge on one inventory output.
4. Route cake into the Chapter 6 cake buffer and return the three empty buckets to the milk-input storage. Do not allow the buckets to become junk or leave the farm's circulation.
5. Put cake buffer inventory on the warehouse side of the Smart Halt monitor. A full output must stop the upstream line safely; a restart must not duplicate or lose cake.
6. Route a controlled cake supply to the citizen delivery depot. The FTB Quests tasks currently require cake inventory (32 for buffer stock, then 8 for delivery orders); they do not certify an automated line or completed deliveries.

## 3. Digital storage integration boundary

The mandatory chapter progression does not require Tom's Simple Storage to be installed. The quest asks for a Create Precision Mechanism as the terminal recipe component. The optional recipe is registered only while `Platform.isLoaded('toms_storage')` and uses the current `toms_storage:storage_terminal` item ID. The Storage Charter remains a retained ingredient.

The recipe alone does not create a working digital-storage network. Commissioning still needs:
- exact Tom's Storage 1.20.1 Forge JAR and dependency validation;
- supported Inventory Connector / Inventory Cable / terminal adjacency;
- confirmation that the installed build can connect the intended chest or Item Vault network;
- permissions, chunk loading and restart persistence checks;
- a full/empty inventory test with crate and cake traffic.

Do not invent or register connector IDs or automate against unverified external-mod APIs. No KubeJS storage-network emulation is added.

## 4. Runtime acceptance checklist

- [ ] Open the exact Forge 1.20.1 pack and verify the vanilla `minecraft:cake` recipe exists unchanged.
- [ ] Assemble the Mechanical Crafter in the 3×3 cake pattern and prove it executes the vanilla recipe.
- [ ] Verify all three empty buckets are emitted and recoverable after crafting; repeat with an output inventory that is nearly full.
- [ ] Run the milk, sugar, egg and wheat inputs long enough to supply the 32-cake buffer without manual ingredient insertion.
- [ ] Test Smart Halt full-output stop and 75% restart thresholds with cake traffic; verify no item loss or duplication.
- [ ] Complete the 32-cake and 8-cake FTB Quests tasks in Edit Mode and a fresh-world playthrough.
- [ ] With Tom's Storage installed, validate the optional terminal recipe, connector/cable topology, chunk loading and server restart. Repeat without Tom's Storage to prove the core Chapter 6 pack still loads and progresses.
- [ ] Verify Charter consumption/retention: one Charter is required to craft the Item Vault batch and stays in the recipe grid; the initial quest reward is available before the Item Vault task.

## 5. Evidence and limitations

- [Minecraft Wiki — Cake](https://minecraft.wiki/w/Cake): vanilla ingredients and Java recipe remainder behavior.
- [Create Mechanical Crafter — Moddium](https://moddium.com/minecraft/create/mechanical-crafter): describes the shaped-crafting automation layout. Its current description references a newer Create build; confirm exact behavior in the project's 6.0.8 target rather than assuming version parity.
- [Create Mechanical Crafting recipe schema](https://create.fandom.com/wiki/Recipe): documents the Mechanical Crafter pattern/key/result data shape.

The quest and documentation changes are static source work. They do not claim that the live Mechanical Crafter, bucket remainder, storage network or Smart Halt circuit has been tested in Minecraft 1.20.1 Forge.


## Current Chapter 6 quest alignment

Canonical `Quests.md`, generated Chapter 6 SNBT and `en_us.snbt` now use this order:

| Quest | Gate | Task | Result |
|---|---|---|---|
| `@ch6:bureaucracy_08` | Paper supply for books | 2 Books | Brown Toolbox |
| `@ch6:bureaucracy_10` | Depends on `bureaucracy_08` | 16 Paper | 1 Storage Charter |
| `@ch6:bureaucracy_09` | Depends on `bureaucracy_10` | 8 Item Vaults | Overtime Edicts |
| `@ch6:bureaucracy_11` | Depends on Charter + Vault milestones | 1 Precision Mechanism | Audit Edicts |
| `@ch6:bureaucracy_12` | Cake buffer | 32 Cakes | Sovereign Edict |
| `@ch6:bureaucracy_13` | Cake delivery stock | 8 Cakes | Emeralds |

This removes the Charter/Vault prerequisite cycle. The optional terminal quest now requires a Precision Mechanism component; it does not make Tom's Storage mandatory for the core Chapter 6 branch.

The Meta-Chain 24-entry Chapter 4–6 contract now checks the Charter and cake task title/item/count/localization pairs. It also separately checks that the Charter quest depends on the Book milestone, rewards one Charter, and that the Item Vault quest depends on the Charter quest.

