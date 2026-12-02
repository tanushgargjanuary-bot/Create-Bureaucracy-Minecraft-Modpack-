// Create: Bureaucracy — Chapter 5 Railway Boom recipe gates
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
// The Track Sequenced Assembly recipe is centralized in recipes_manifest.json.

ServerEvents.recipes(event => {
  event.remove({ output: 'create:controls' })
  event.shaped('create:controls', [
    ' L ',
    'BPB',
    ' C '
  ], {
    B: 'create:brass_casing',
    P: 'create:precision_mechanism',
    L: 'create:lever',
    C: 'kubejs:railway_charter'
  }).keepIngredient('kubejs:railway_charter')

  event.remove({ output: 'create:track' })
})

// TODO: AI_RESUME - Validate manifest Track Sequenced Assembly and Railway Charter gate in Forge 1.20.1.
