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

  // Centralized Create Item Vaults require a reusable municipal storage charter.
  event.remove([
    { type: 'minecraft:crafting_shaped', output: 'create:item_vault' },
    { type: 'minecraft:crafting_shapeless', output: 'create:item_vault' }
  ])

  event.shaped('2x create:item_vault', [
    ' I ',
    'BCB',
    ' I '
  ], {
    I: 'create:iron_sheet',
    B: 'minecraft:barrel',
    C: 'kubejs:storage_charter'
  }).keepIngredient('kubejs:storage_charter')

  // Tom's Simple Storage is optional; only register its gate when installed.
  if (Platform.isLoaded('toms_storage')) {
    event.remove([
      { type: 'minecraft:crafting_shaped', output: 'toms_storage:ts.storage_terminal' },
      { type: 'minecraft:crafting_shapeless', output: 'toms_storage:ts.storage_terminal' }
    ])

    event.shaped('toms_storage:ts.storage_terminal', [
      'BGB',
      'PCE',
      'BGB'
    ], {
      P: 'create:precision_mechanism',
      B: 'create:brass_casing',
      G: '#forge:glass',
      C: 'kubejs:storage_charter',
      E: 'minecraft:ender_pearl'
    }).keepIngredient('kubejs:storage_charter')
  }

  // Luxury book line: two paper deployments followed by pressing.
  event.recipes.create.sequenced_assembly(
    ['2x minecraft:book'],
    'minecraft:leather',
    [
      event.recipes.create.deploying(
        'minecraft:leather',
        ['minecraft:leather', 'minecraft:paper']
      ),
      event.recipes.create.deploying(
        'minecraft:leather',
        ['minecraft:leather', 'minecraft:paper']
      ),
      event.recipes.create.pressing(
        'minecraft:leather',
        'minecraft:leather'
      )
    ]
  ).transitionalItem('minecraft:leather').loops(1)
})

// TODO: AI_RESUME - Next step: Design Chapter 7 Metropolis & Multi-Train Gridlock
