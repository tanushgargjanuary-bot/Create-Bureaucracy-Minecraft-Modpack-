// ============================================================================
// CREATE: BUREAUCRACY — KUBEJS SYNTAX REFERENCE (IMMUTABLE)
// Target: Minecraft 1.20.1 + Forge + KubeJS 6 (2001.x API family)
//
// DOCUMENTATION ONLY. This file intentionally registers NO events and contains
// NO active game logic. Keep it as a stable, read-only syntax reference.
// Verify examples against the exact KubeJS build shipped in the modpack before
// relying on APIs beyond these documented 1.20.1 recipe-event patterns.
//
// Canonical recipe event:
//   ServerEvents.recipes(event => { ... })
//
// RAM / architecture rule:
//   Prefer data-load and other event-driven work. Avoid TickEvents and constant
//   polling unless a mechanic genuinely cannot be implemented otherwise.
//
// References:
//   https://kubejs-wiki.tysontheember.dev/1.20.1/guides/recipes/
//   https://kubejs-wiki.tysontheember.dev/1.20.1/reference/types/dev.latvian.mods.kubejs.recipe.RecipesEventJS/
// ============================================================================


// EXAMPLE 1 — Remove a recipe by its exact recipe ID.
//
// ServerEvents.recipes(event => {
//   event.remove({ id: 'minecraft:iron_ingot_from_smelting_raw_iron' })
// })


// EXAMPLE 2 — Remove every loaded recipe that produces a specified output.
//
// ServerEvents.recipes(event => {
//   event.remove({ output: 'minecraft:iron_ingot' })
// })
//
// WARNING: output filters are broad. They can remove recipes from unrelated
// processing methods and mods. Add type/mod/input constraints when the design
// requires a narrower gate.


// EXAMPLE 3 — Add a shaped crafting recipe.
//
// ServerEvents.recipes(event => {
//   event.shaped('minecraft:chest', [
//     'PPP',
//     'P P',
//     'PPP'
//   ], {
//     P: 'minecraft:oak_planks'
//   }).id('create_bureaucracy:example_chest')
// })


// FILTER NOTES — Minecraft 1.20.1 recipe event.
//
// event.remove(filter) accepts an exact recipe ID, a regex, an object filter,
// or an array of filters. Object properties include id, type, mod, group,
// input, output, not, and or. Multiple properties in one object are ANDed;
// entries in a filter array are ORed.
//
// Common recipe types:
//   minecraft:smelting
//   minecraft:blasting
//   minecraft:smoking
//   minecraft:campfire_cooking
//
// For diagnosis before removing:
//   event.findRecipeIds(filter)
//   event.countRecipes(filter)
//
// Never pass an empty object to event.remove(): {} matches every recipe.
//
// END OF IMMUTABLE REFERENCE — put active game logic in modular files such as
// chapter1_gates.js, chapter2_brass.js, and later chapter-specific scripts.
