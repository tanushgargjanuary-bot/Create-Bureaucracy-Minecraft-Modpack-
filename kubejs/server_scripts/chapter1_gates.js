// Create: Bureaucracy — Chapter 1 progression gates
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
//
// Remove vanilla Minecraft furnace and blast-furnace recipes that accept raw
// iron or raw copper. Players may still mine the raw ores, but must process
// them through the intended Create machinery progression.
//
// Keep this file limited to Chapter 1 recipe gates. Add Create processing
// recipes in a separate, reviewed change after confirming installed mod IDs
// and the desired washing/crushing outputs.

ServerEvents.recipes(event => {
  const rawOreSmeltingGates = [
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
  ]

  event.remove(rawOreSmeltingGates)
})

// TODO: AI_RESUME - Next step: Configure Chapter 1 custom Create recipes (e.g., forcing players to wash/crush raw ore).
