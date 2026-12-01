// Create: Bureaucracy — Chapter 6+ freight compression
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
//
// Freight Crates compress 64 loose items into one transport item.
// Pack/unpack only through Create machinery; no manual crafting bypass.

ServerEvents.recipes(event => {
  // Pack crates (Create Mechanical Press + Basin)
  event.recipes.create.compacting('kubejs:sealed_ore_crate', ['64x minecraft:raw_iron'])
  event.recipes.create.compacting('kubejs:sealed_ration_crate', ['64x minecraft:bread'])

  // Unpack crates (Create Mechanical Saw)
  event.recipes.create.cutting('64x minecraft:raw_iron', 'kubejs:sealed_ore_crate')
  event.recipes.create.cutting('64x minecraft:bread', 'kubejs:sealed_ration_crate')
})

// TODO: AI_RESUME - Next step: Implement Chapter 6 luxury-goods and digital-storage progression gates.
