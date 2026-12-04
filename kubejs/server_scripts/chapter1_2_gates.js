// Create: Bureaucracy — Chapter 1 and Chapter 2 recipe gates
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
//
// Create processing recipes are centralized in config/bureaucracy/recipes_manifest.json.

ServerEvents.recipes(event => {
  event.remove({ mod: 'minecraft', type: 'minecraft:crafting_shaped', output: '#minecraft:planks' })
  event.remove({ type: 'minecraft:crafting_shaped', output: 'minecraft:stick' })

  // Remove only vanilla-shaped plank crafting. Other mod namespaces and
  // Create processing serializers are preserved. Third-party bypass review
  // remains an installed-pack audit item.
  // Wood-family cutting recipes are registered by manifest_loader.js.

  event.remove([
    { mod: 'minecraft', type: 'minecraft:smelting', input: 'minecraft:raw_iron' },
    { mod: 'minecraft', type: 'minecraft:blasting', input: 'minecraft:raw_iron' },
    { mod: 'minecraft', type: 'minecraft:smelting', input: 'minecraft:raw_copper' },
    { mod: 'minecraft', type: 'minecraft:blasting', input: 'minecraft:raw_copper' }
  ])

  event.remove({ type: 'minecraft:crafting_shaped', output: 'minecraft:bread' })

  // Replace Create's default flour-washing recipe with the canonical manifest-owned entry.
  // The raw iron/copper crushing and washing recipes remain Create defaults (see docs/CHAPTER1_CREATE_RECIPE_BASELINE.md).
  event.remove({ id: 'create:splashing/wheat_flour' })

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

// TODO: AI_RESUME - Verify manifest wood/bread recipe coverage and progression gates in Forge 1.20.1.
