// Create: Bureaucracy — non-blocking furnace guidance
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

function bureaucracyWarnRawOre(event) {
  const held = event.item
  if (!held || (held.id !== 'minecraft:raw_iron' && held.id !== 'minecraft:raw_copper')) return
  event.player.displayClientMessage(Text.gold('Industrial ore must pass through the Create processing chain; furnace smelting is disabled.'), true)
}

BlockEvents.rightClicked('minecraft:furnace', event => {
  bureaucracyWarnRawOre(event)
})

BlockEvents.rightClicked('minecraft:blast_furnace', event => {
  bureaucracyWarnRawOre(event)
})

// TODO: AI_RESUME - Verify action-bar guidance event signatures on the installed KubeJS 1.20.1 Forge build.
