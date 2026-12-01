// Create: Bureaucracy — Civic Edict consumable effects
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

ItemEvents.rightClicked('kubejs:overtime_edict', event => {
  event.item.count--

  event.player.potionEffects.add('minecraft:haste', 72000, 1)
  event.player.potionEffects.add('minecraft:speed', 72000, 0)

  event.player.tell(Text.gold("Edict Enacted: Mandatory Overtime active for 60 minutes."))
})

ItemEvents.rightClicked('kubejs:logistics_edict', event => {
  event.item.count--

  event.player.potionEffects.add('minecraft:speed', 72000, 1)
  event.player.potionEffects.add('minecraft:saturation', 72000, 0)

  event.player.tell(Text.gold("Edict Enacted: Express Rail Priority active for 60 minutes."))
})

ItemEvents.rightClicked('kubejs:audit_edict', event => {
  event.item.count--

  event.player.potionEffects.add('minecraft:haste', 72000, 1)
  event.player.potionEffects.add('minecraft:night_vision', 72000, 0)
  event.player.potionEffects.add('minecraft:saturation', 72000, 0)

  event.player.tell(Text.gold("Edict Enacted: Supply Chain Audit active for 60 minutes."))
})

ItemEvents.rightClicked('kubejs:sovereign_edict', event => {
  event.item.count--

  event.player.potionEffects.add('minecraft:speed', 72000, 2)
  event.player.potionEffects.add('minecraft:haste', 72000, 2)
  event.player.potionEffects.add('minecraft:night_vision', 72000, 0)
  // Saturation is instant in vanilla Minecraft; the duration argument does not make it persistent.
  event.player.potionEffects.add('minecraft:saturation', 72000, 0)

  event.player.tell(Text.gold("Edict Enacted: Sovereign Overdrive active for 60 minutes."))
})

// TODO: AI_RESUME - Next step: Validate Chapter 6 Audit Edict effects, duration, and consumption in Forge 1.20.1
