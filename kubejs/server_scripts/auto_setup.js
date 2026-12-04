// Create: Bureaucracy — first-world setup and player onboarding
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

ServerEvents.loaded(event => {
  const data = event.server.persistentData
  if (!data.getBoolean('bureaucracy_world_init')) {
    event.server.runCommandSilent('gamerule spawnRadius 4')

    // Terrain pre-generation is an explicit operator action via /bureaucracy_bench pregen.
    data.putBoolean('bureaucracy_world_init', true)
  }
})

PlayerEvents.loggedIn(event => {
  const player = event.player
  const data = player.persistentData
  // Previous pack versions used bureaucracy_started for starter-kit completion.
  // Migrate that state before evaluating the new flag to prevent duplicate delivery.
  if (!data.getBoolean('bureaucracy_starter_given') && data.getBoolean('bureaucracy_started')) {
    data.putBoolean('bureaucracy_starter_given', true)
  }

  if (!data.getBoolean('bureaucracy_starter_given')) {
    // Cold-open kit: enough to establish the first worker station without bypassing progression.
    player.give(Item.of('ftbquests:book'))
    player.give(Item.of('create:wrench'))
    player.give(Item.of('minecraft:emerald', 2))
    player.give(Item.of('minecraft:bread', 16))
    data.putBoolean('bureaucracy_starter_given', true)
    data.putBoolean('bureaucracy_started', true)
  }

  const username = String(player.username).replace(/[^A-Za-z0-9_]/g, '')
  if (username.length > 0) {
    // Old builds used radius 32, which FTB Chunks expands into a 5x5 chunk
    // square. Never unclaim that legacy area automatically: it may contain
    // player-built claims. Tell returning players to inspect it manually.
    if (
      data.getBoolean('bureaucracy_chunks_claimed') &&
      !data.getBoolean('bureaucracy_claim_layout_2x2') &&
      !data.getBoolean('bureaucracy_legacy_claim_notice')
    ) {
      event.server.runCommandSilent(
        'tellraw ' + username + ' {"text":"Your existing automatic factory claim predates the 2x2 layout. Inspect the FTB Chunks map and manually remove any unwanted extra claims; the pack will not delete existing claims automatically.","color":"yellow"}'
      )
      data.putBoolean('bureaucracy_legacy_claim_notice', true)
    }

    if (!data.getBoolean('bureaucracy_chunks_claimed')) {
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

      // FTB Chunks radius is in blocks and expands to an odd square.
      // Radius 0 + explicit X/Z column anchors claims exactly one chunk.
      // Four chunk centers at (8,8), (24,8), (8,24), (24,24) form a 2x2
      // starting footprint at the world-origin spawn area.
      const factoryChunks = [
        { flag: 'bureaucracy_factory_chunk_00_claimed', x: 8, z: 8 },
        { flag: 'bureaucracy_factory_chunk_10_claimed', x: 24, z: 8 },
        { flag: 'bureaucracy_factory_chunk_01_claimed', x: 8, z: 24 },
        { flag: 'bureaucracy_factory_chunk_11_claimed', x: 24, z: 24 }
      ]

      let factoryAreaReady = true
      for (let i = 0; i < factoryChunks.length; i++) {
        const chunk = factoryChunks[i]
        if (!data.getBoolean(chunk.flag)) {
          const claimResult = event.server.runCommandSilent(
            'ftbchunks admin claim_as ' + username + ' 0 ' + chunk.x + ' ' + chunk.z
          )
          if (claimResult > 0) data.putBoolean(chunk.flag, true)
        }
        if (!data.getBoolean(chunk.flag)) factoryAreaReady = false
      }

      if (claimSlotsReady && forceSlotsReady && factoryAreaReady) {
        event.server.runCommandSilent('tellraw ' + username + ' {"text":"Starting 2x2 factory zone automatically claimed and force-load capacity granted.","color":"gold"}')
        data.putBoolean('bureaucracy_claim_layout_2x2', true)
        data.putBoolean('bureaucracy_chunks_claimed', true)
      } else {
        console.warn('[Create: Bureaucracy] FTB Chunks did not complete every starting-territory step; only successful per-chunk claims are persisted and missing steps will retry on next login.')
      }
    }
  }
})

// TODO: AI_RESUME - Verify FTB Chunks admin command syntax, exact 2x2 claim footprint, and first-join inventory delivery in Forge 1.20.1 runtime QA.
