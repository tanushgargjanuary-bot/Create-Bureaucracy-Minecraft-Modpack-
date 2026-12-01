// Create: Bureaucracy — first-world setup and player onboarding
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

ServerEvents.loaded(event => {
  const data = event.server.persistentData
  if (!data.getBoolean('bureaucracy_world_init')) {
    event.server.runCommandSilent('gamerule spawnRadius 4')
    // Chunky is an optional external dependency. If it is not installed, these
    // commands fail harmlessly; the world-init marker is only recorded after start succeeds.
    event.server.runCommandSilent('chunky shape circle')
    event.server.runCommandSilent('chunky center 0 0')
    event.server.runCommandSilent('chunky radius 2500')
    event.server.runCommandSilent('chunky quiet 1')
    const started = event.server.runCommandSilent('chunky start')
    if (started > 0) {
      data.putBoolean('bureaucracy_world_init', true)
      event.server.runCommandSilent('tellraw @a {"text":"[Create: Bureaucracy] World initialized; background terrain pre-generation started.","color":"gold"}')
    } else {
      console.warn('[Create: Bureaucracy] Chunky pre-generation did not start. Install/enable Chunky; setup will retry on next server load.')
    }
  }
})

PlayerEvents.loggedIn(event => {
  const player = event.player
  const data = player.persistentData
  if (!data.getBoolean('bureaucracy_chunks_claimed')) {
    // This grants four additional force-load slots; it does not claim chunks.
    // Players still select their 2x2 footprint with the FTB Chunks map.
    const safeName = String(player.username).replace(/[^A-Za-z0-9_]/g, '')
    if (safeName.length > 0) {
      const granted = event.server.runCommandSilent('ftbchunks admin extra_force_load_chunks ' + safeName + ' add 4')
      if (granted > 0) {
        event.server.runCommandSilent('tellraw ' + safeName + ' {"text":"Starting 2x2 factory zone: +4 force-load slots granted. Claim the four chunks in the FTB Chunks map.","color":"gold"}')
        data.putBoolean('bureaucracy_chunks_claimed', true)
      } else {
        console.warn('[Create: Bureaucracy] FTB Chunks did not grant the starting force-load slots; will retry on next login.')
      }
    }
  }
})

// TODO: AI_RESUME - Verify Chunky and FTB Chunks command behavior on the exact Forge 1.20.1 mod versions; add safe retry handling if dependencies are absent.
