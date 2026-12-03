// Create: Bureaucracy — Chapter 1 first-login starter kit
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

PlayerEvents.loggedIn(event => {
  if (!event.player.persistentData.getBoolean('bureaucracy_started')) {
    event.player.give(Item.of('create:wrench'))
    event.player.give(Item.of('create:hand_crank'))
    event.player.give(Item.of('create:mechanical_saw'))
    event.player.give(Item.of('minecraft:oak_planks', 32))
    event.player.give(Item.of('create:andesite_alloy', 16))
    event.player.give(Item.of('minecraft:bread', 16))
    event.player.give(Item.of('minecraft:villager_spawn_egg', 2))
    event.player.give(Item.of('minecraft:emerald_block', 2))

    event.player.persistentData.putBoolean('bureaucracy_started', true)
  }
})

// TODO: AI_RESUME - Verify first-login delivery, inventory-full handling, and repeat-login idempotency in Forge 1.20.1.
