// Create: Bureaucracy — Chapters 7–9 endgame gates
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
// Pallet and Capital Monument Core processing is centralized in recipes_manifest.json.

ServerEvents.recipes(event => {
  event.remove({ output: 'create:track_signal' })
  event.shaped('4x create:track_signal', [
    ' R ',
    'BPB',
    ' C '
  ], {
    B: 'create:brass_casing',
    P: 'create:precision_mechanism',
    R: 'minecraft:redstone_torch',
    C: 'kubejs:metropolis_charter'
  }).keepIngredient('kubejs:metropolis_charter')
})

// TODO: AI_RESUME - Preserve this anchor; run manifest and factory physics QA against Forge 1.20.1.
