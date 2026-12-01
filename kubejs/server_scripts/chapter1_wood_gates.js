// Create: Bureaucracy — Chapter 1 wood-processing gate
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
//
// Remove recipe-based log -> vanilla plank conversions, then provide the
// allowed Create Mechanical Saw (create:cutting) route for every vanilla
// overworld log/wood and Nether stem/hyphae family.
//
// MineColonies worker harvesting/output is mod-owned job behavior, not a
// datapack recipe. This recipe gate does not rewrite worker AI or job outputs;
// verify that pathway separately against the installed MineColonies build.
//
// Recipe filters accept item tags. #minecraft:logs includes the vanilla log
// families, while #minecraft:planks limits the output side to vanilla planks.

ServerEvents.recipes(event => {
  // Remove pre-existing saw recipes for this exact conversion before adding
  // this pack's controlled set. This avoids duplicate Create cutting entries.
  event.remove({
    type: 'create:cutting',
    input: '#minecraft:logs',
    output: '#minecraft:planks'
  })

  // Close every remaining recipe-based conversion path, including vanilla
  // crafting and any modded recipe that directly turns logs into planks.
  // MineColonies worker outputs are not recipe entries and remain unaffected.
  event.remove({
    input: '#minecraft:logs',
    output: '#minecraft:planks'
  })

  const woodFamilies = [
    { name: 'oak', planks: 'minecraft:oak_planks', inputs: ['minecraft:oak_log', 'minecraft:oak_wood', 'minecraft:stripped_oak_log', 'minecraft:stripped_oak_wood'] },
    { name: 'spruce', planks: 'minecraft:spruce_planks', inputs: ['minecraft:spruce_log', 'minecraft:spruce_wood', 'minecraft:stripped_spruce_log', 'minecraft:stripped_spruce_wood'] },
    { name: 'birch', planks: 'minecraft:birch_planks', inputs: ['minecraft:birch_log', 'minecraft:birch_wood', 'minecraft:stripped_birch_log', 'minecraft:stripped_birch_wood'] },
    { name: 'jungle', planks: 'minecraft:jungle_planks', inputs: ['minecraft:jungle_log', 'minecraft:jungle_wood', 'minecraft:stripped_jungle_log', 'minecraft:stripped_jungle_wood'] },
    { name: 'acacia', planks: 'minecraft:acacia_planks', inputs: ['minecraft:acacia_log', 'minecraft:acacia_wood', 'minecraft:stripped_acacia_log', 'minecraft:stripped_acacia_wood'] },
    { name: 'dark_oak', planks: 'minecraft:dark_oak_planks', inputs: ['minecraft:dark_oak_log', 'minecraft:dark_oak_wood', 'minecraft:stripped_dark_oak_log', 'minecraft:stripped_dark_oak_wood'] },
    { name: 'mangrove', planks: 'minecraft:mangrove_planks', inputs: ['minecraft:mangrove_log', 'minecraft:mangrove_wood', 'minecraft:stripped_mangrove_log', 'minecraft:stripped_mangrove_wood'] },
    { name: 'cherry', planks: 'minecraft:cherry_planks', inputs: ['minecraft:cherry_log', 'minecraft:cherry_wood', 'minecraft:stripped_cherry_log', 'minecraft:stripped_cherry_wood'] },
    { name: 'crimson', planks: 'minecraft:crimson_planks', inputs: ['minecraft:crimson_stem', 'minecraft:crimson_hyphae', 'minecraft:stripped_crimson_stem', 'minecraft:stripped_crimson_hyphae'] },
    { name: 'warped', planks: 'minecraft:warped_planks', inputs: ['minecraft:warped_stem', 'minecraft:warped_hyphae', 'minecraft:stripped_warped_stem', 'minecraft:stripped_warped_hyphae'] }
  ]

  woodFamilies.forEach(wood => {
    wood.inputs.forEach(input => {
      const inputName = input.split(':')[1]
      event.recipes.create.cutting(
        `4x ${wood.planks}`,
        input,
        100
      ).id(`create_bureaucracy:chapter1/wood/${inputName}`)
    })
  })
})

// TODO: AI_RESUME - Next step: Draft FTB Quests for Chapter 1 (Starter kit acquisition & first worker deployment)
