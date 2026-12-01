// Create: Bureaucracy — Chapter 1 and Chapter 2 recipe gates
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
//
// This file is the single source of truth for Chapter 1–2 recipe gates.

ServerEvents.recipes(event => {
  // WOOD GATE — remove all recipes that output vanilla planks.
  event.remove({ output: '#minecraft:planks' })

  // Remove the vanilla shaped stick recipe made from planks.
  event.remove({
    type: 'minecraft:crafting_shaped',
    output: 'minecraft:stick'
  })

  // Overworld wood families: log, stripped log, wood, stripped wood.
  const overworldWoods = [
    'oak',
    'spruce',
    'birch',
    'jungle',
    'acacia',
    'dark_oak',
    'mangrove',
    'cherry'
  ]

  overworldWoods.forEach(wood => {
    const inputs = [
      `minecraft:${wood}_log`,
      `minecraft:stripped_${wood}_log`,
      `minecraft:${wood}_wood`,
      `minecraft:stripped_${wood}_wood`
    ]

    inputs.forEach(input => {
      event.recipes.create.cutting(`6x minecraft:${wood}_planks`, input)
    })
  })

  // Nether wood families use stems and hyphae, not log/wood item IDs.
  const netherWoods = ['crimson', 'warped']

  netherWoods.forEach(wood => {
    const inputs = [
      `minecraft:${wood}_stem`,
      `minecraft:stripped_${wood}_stem`,
      `minecraft:${wood}_hyphae`,
      `minecraft:stripped_${wood}_hyphae`
    ]

    inputs.forEach(input => {
      event.recipes.create.cutting(`6x minecraft:${wood}_planks`, input)
    })
  })

  // Bamboo blocks produce bamboo planks.
  event.recipes.create.cutting('3x minecraft:bamboo_planks', 'minecraft:bamboo_block')
  event.recipes.create.cutting('3x minecraft:bamboo_planks', 'minecraft:stripped_bamboo_block')

  // Sticks are produced through Create cutting, not manual plank crafting.
  event.recipes.create.cutting('4x minecraft:stick', '#minecraft:planks')

  // ORE GATE — disable vanilla smelting and blasting of raw iron and copper.
  event.remove([
    {
      mod: 'minecraft',
      type: 'minecraft:smelting',
      input: 'minecraft:raw_iron'
    },
    {
      mod: 'minecraft',
      type: 'minecraft:blasting',
      input: 'minecraft:raw_iron'
    },
    {
      mod: 'minecraft',
      type: 'minecraft:smelting',
      input: 'minecraft:raw_copper'
    },
    {
      mod: 'minecraft',
      type: 'minecraft:blasting',
      input: 'minecraft:raw_copper'
    }
  ])

  // BREAD GATE — replace manual bread crafting with Create processing.
  event.remove({
    type: 'minecraft:crafting_shaped',
    output: 'minecraft:bread'
  })

  event.recipes.create.splashing('create:dough', 'create:wheat_flour')
  event.recipes.create.smoking('2x minecraft:bread', 'create:dough')

  // BLUEPRINT GATE — schematicannon requires the stamped Outpost Charter.
  event.remove({ id: 'create:schematicannon' })

  event.shaped('create:schematicannon', [
    ' I ',
    'CPC',
    'BBB'
  ], {
    I: 'minecraft:iron_ingot',
    C: 'create:cogwheel',
    P: 'kubejs:stamped_charter',
    B: 'minecraft:smooth_stone'
  })
})

// TODO: AI_RESUME - Next step: Generate FTB Quests SNBT files for Chapters 1, 2, and 3.
