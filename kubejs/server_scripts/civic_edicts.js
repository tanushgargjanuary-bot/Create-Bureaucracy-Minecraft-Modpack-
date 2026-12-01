// Create: Bureaucracy — Civic Edict consumable effects
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

ItemEvents.rightClicked('kubejs:overtime_edict', event => {
  event.item.count--

  event.player.potionEffects.add('minecraft:haste', 72000, 1)
  event.player.potionEffects.add('minecraft:speed', 72000, 0)

  event.player.tell(Text.gold("Edict Enacted: Mandatory Overtime active for 60 minutes."))
})

// TODO: AI_RESUME - Next step: Generate FTB Quests SNBT files for Chapters 1, 2, and 3
