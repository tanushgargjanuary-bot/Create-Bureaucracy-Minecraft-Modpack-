// Create: Bureaucracy — first-world setup and player onboarding
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

ServerEvents.loaded(event => {
  const data = event.server.persistentData
  if (!data.getBoolean('bureaucracy_world_init')) {
    event.server.runCommandSilent('gamerule spawnRadius 4')

    // Chunky is optional; never dispatch its commands when the mod is absent.
    if (Platform.isLoaded('chunky')) {
      event.server.runCommandSilent('chunky shape circle')
      event.server.runCommandSilent('chunky center 0 0')
      event.server.runCommandSilent('chunky radius 1000')
      event.server.runCommandSilent('chunky quiet 1')
      const started = event.server.runCommandSilent('chunky start')
      if (started > 0) {
        event.server.runCommandSilent('tellraw @a {"text":"[Create: Bureaucracy] World initialized; 1000-block background terrain pre-generation started.","color":"gold"}')
      } else {
        console.warn('[Create: Bureaucracy] Chunky is loaded but pre-generation did not start; check its command configuration.')
      }
    } else {
      console.warn('[Create: Bureaucracy] Chunky is not installed; skipping optional terrain pre-generation.')
    }

    data.putBoolean('bureaucracy_world_init', true)
  }
})

PlayerEvents.loggedIn(event => {
  const player = event.player
  const data = player.persistentData
  if (!data.getBoolean('bureaucracy_chunks_claimed')) {
    const username = String(player.username).replace(/[^A-Za-z0-9_]/g, '')
    if (username.length > 0) {
      let claimSlotsReady = data.getBoolean('bureaucracy_claim_slots_granted')
      if (!claimSlotsReady) {
        claimSlotsReady = event.server.runCommandSilent('ftbchunks admin extra_claim_chunks ' + username + ' add 4') > 0
        if (claimSlotsReady) data.putBoolean('bureaucracy_claim_slots_granted', true)
      }

      let forceSlotsReady = data.getBoolean('bureaucracy_force_slots_granted')
      if (!forceSlotsReady) {
        forceSlotsReady = event.server.runCommandSilent('ftbchunks admin extra_force_load_chunks ' + username + ' add 4') > 0
        if (forceSlotsReady) data.putBoolean('bureaucracy_force_slots_granted', true)
      }

      const claimed = event.server.runCommandSilent('ftbchunks admin claim_as ' + username + ' 32')
      if (claimSlotsReady && forceSlotsReady && claimed > 0) {
        event.server.runCommandSilent('tellraw ' + username + ' {"text":"Starting 2x2 factory zone automatically claimed and force-load capacity granted.","color":"gold"}')
        data.putBoolean('bureaucracy_chunks_claimed', true)
      } else {
        console.warn('[Create: Bureaucracy] FTB Chunks did not complete all starting-territory commands; will retry on next login.')
      }
    }
  }
})

// TODO: AI_RESUME - Verify FTB Chunks admin command syntax and the exact 2x2 claim footprint in Forge 1.20.1 runtime QA.
