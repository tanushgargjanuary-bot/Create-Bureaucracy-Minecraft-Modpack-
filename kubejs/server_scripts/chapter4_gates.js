// Create: Bureaucracy — Chapter 4 Factory District recipe gates
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

ServerEvents.recipes(event => {
  // Steam Engines require an Industrial Boiler License. The license remains
  // in the crafting grid as a reusable catalyst.
  event.remove({ output: 'create:steam_engine' })

  event.shaped('create:steam_engine', [
    ' B ',
    ' C ',
    'ALA'
  ], {
    B: 'create:brass_block',
    C: 'minecraft:copper_block',
    A: 'create:andesite_alloy',
    L: 'kubejs:boiler_license'
  }).keepIngredient({ item: 'kubejs:boiler_license' })
})

// TODO: AI_RESUME - Next step: Validate Chapter 4 Steam Engine catalyst behavior in Forge 1.20.1.
