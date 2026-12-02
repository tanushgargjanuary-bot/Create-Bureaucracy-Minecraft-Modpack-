// Create: Bureaucracy — Chapter 3 minting and brass progression
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
// Create mixing and sequenced-assembly recipes live in recipes_manifest.json.

ServerEvents.recipes(event => {
  event.shapeless('kubejs:blank_scrip', [
    '2x minecraft:paper',
    'minecraft:black_dye'
  ])

  event.remove({
    type: 'create:mixing',
    output: 'create:brass_ingot'
  })
})

// TODO: AI_RESUME - Validate manifest City Coin sequence and Brass Permit catalyst behavior in Forge 1.20.1.
