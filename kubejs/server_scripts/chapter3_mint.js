// Create: Bureaucracy — Chapter 3 minting and brass progression
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

ServerEvents.recipes(event => {
  // Blank Scrip: paper and black dye form the unprinted currency substrate.
  event.shapeless('kubejs:blank_scrip', [
    '2x minecraft:paper',
    'minecraft:black_dye'
  ])

  // City Coin: stamp Blank Scrip with a gold nugget, then press it.
  event.recipes.create.sequenced_assembly(
    ['kubejs:city_coin'],
    'kubejs:blank_scrip',
    [
      event.recipes.create.deploying(
        'kubejs:blank_scrip',
        ['kubejs:blank_scrip', 'minecraft:gold_nugget']
      ),
      event.recipes.create.pressing(
        'kubejs:blank_scrip',
        'kubejs:blank_scrip'
      )
    ]
  ).transitionalItem('kubejs:blank_scrip').loops(1)

  // Brass Gate: brass mixing requires the permit; the permit is returned.
  event.remove({
    type: 'create:mixing',
    output: 'create:brass_ingot'
  })

  event.recipes.create.mixing(
    ['2x create:brass_ingot', 'kubejs:brass_permit'],
    [
      'minecraft:copper_ingot',
      'create:zinc_ingot',
      'kubejs:brass_permit'
    ]
  ).heated()
})

// TODO: AI_RESUME - Next step: Prepare Chapter 4 (Factory District & Steam Engines) progression gates and quest design.
