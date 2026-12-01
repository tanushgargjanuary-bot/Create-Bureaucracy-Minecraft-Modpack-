// Create: Bureaucracy — Chapter 5 Railway Boom recipe gates
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

ServerEvents.recipes(event => {
  // Train Controls require a reusable Railway Right-of-Way Charter.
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

  // Replace every default Track output recipe with the industrial line:
  // two iron-nugget deployments followed by pressing.
  event.remove({ output: 'create:track' })

  event.recipes.create.sequenced_assembly(
    '8x create:track',
    'minecraft:smooth_stone_slab',
    [
      event.recipes.create.deploying(
        'minecraft:smooth_stone_slab',
        ['minecraft:smooth_stone_slab', 'minecraft:iron_nugget']
      ),
      event.recipes.create.deploying(
        'minecraft:smooth_stone_slab',
        ['minecraft:smooth_stone_slab', 'minecraft:iron_nugget']
      ),
      event.recipes.create.pressing(
        'minecraft:smooth_stone_slab',
        'minecraft:smooth_stone_slab'
      )
    ]
  ).transitionalItem('minecraft:smooth_stone_slab').loops(1)
})

// TODO: AI_RESUME - Next step: Design Chapter 6 Bureaucracy & 64:1 Freight Logistics
