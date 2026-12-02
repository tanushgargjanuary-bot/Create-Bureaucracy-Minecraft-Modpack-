// Create: Bureaucracy — Chapter 6+ freight compression and storage gates
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
// Freight packing/unpacking and book assembly are centralized in recipes_manifest.json.

ServerEvents.recipes(event => {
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
})

// TODO: AI_RESUME - Validate manifest freight crate and book recipe outputs in Forge 1.20.1.
