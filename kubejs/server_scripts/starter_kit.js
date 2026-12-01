// Create: Bureaucracy — Chapter 1 first-login starter kit
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
//
// persistentData is saved with the player. This event is login-driven; it does
// not poll or run every tick. The flag is written after the kit is granted so
// a failed item grant does not permanently consume the one-time entitlement.
//
// Item IDs used here:
//   create:wrench
//   minecolonies:supplycampdeployer
//   create:hand_crank
//   minecraft:oak_planks
//   minecraft:bread

PlayerEvents.loggedIn(event => {
  const player = event.player
  const data = player.persistentData

  if (data.bureaucracy_started) return

  player.give('1x create:wrench')
  player.give('1x minecolonies:supplycampdeployer')
  player.give('1x create:hand_crank')
  player.give('32x minecraft:oak_planks')
  player.give('16x minecraft:bread')

  data.bureaucracy_started = true
})

// TODO: AI_RESUME - Next step: Verify starter item IDs against the installed mod builds and test first-login delivery in a fresh world.
