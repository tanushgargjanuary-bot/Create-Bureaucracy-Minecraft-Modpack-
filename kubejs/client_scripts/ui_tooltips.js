// Create: Bureaucracy — custom item lore and role hints
// Target: Minecraft 1.20.1 / Forge / KubeJS 6

ItemEvents.tooltip(event => {
  event.add('#minecraft:logs', Text.gold('Industrial timber input'))
  event.add('#minecraft:logs', Text.aqua('Process logs through the Chapter 1 Create sawmill; manual crafting is not the progression route.'))
  event.add('minecraft:raw_iron', Text.gold('Unprocessed industrial ore'))
  event.add('minecraft:raw_iron', Text.aqua('Use the required Create crushing/washing chain; vanilla furnace smelting is gated.'))
  event.add('minecraft:raw_copper', Text.gold('Unprocessed industrial ore'))
  event.add('minecraft:raw_copper', Text.aqua('Use the required Create processing chain; vanilla furnace smelting is gated.'))
  event.add('minecraft:wheat', Text.gold('Worker food-chain input'))
  event.add('minecraft:wheat', Text.aqua('Convert through the automated flour and bread supply chain.'))
  event.add('minecraft:bread', Text.gold('Villager Worker operating supply'))
  event.add('minecraft:bread', Text.aqua('Battery Mode is native to Villager Workers: depleted food pauses work safely; restore bread to resume.'))

  event.add('kubejs:city_coin', Text.gold('Municipal currency'))
  event.add('kubejs:city_coin', Text.aqua('Payment for high-tier workers, permits, and civic services'))
  event.add('kubejs:blank_scrip', Text.gold('Unminted currency stock'))
  event.add('kubejs:blank_scrip', Text.aqua('Paper-based input for the automated City Coin mint'))
  event.add('kubejs:stamped_charter', Text.gold('Outpost authorization'))
  event.add('kubejs:stamped_charter', Text.aqua('Chapter 1 completion credential'))
  event.add('kubejs:brass_permit', Text.gold('Reusable industrial permit'))
  event.add('kubejs:brass_permit', Text.aqua('Non-consumed Basin Catalyst for Brass progression'))
  event.add('kubejs:boiler_license', Text.gold('Reusable boiler license'))
  event.add('kubejs:boiler_license', Text.aqua('Non-consumed catalyst for Steam Engine crafting'))
  event.add('kubejs:railway_charter', Text.gold('Railway operating charter'))
  event.add('kubejs:railway_charter', Text.aqua('Non-consumed catalyst for Train Controls crafting'))
  event.add('kubejs:storage_charter', Text.gold('Municipal storage authorization'))
  event.add('kubejs:storage_charter', Text.aqua('Non-consumed catalyst for Item Vault and optional terminal crafting'))
  event.add('kubejs:sealed_ore_crate', Text.gold('64:1 Compressed Freight'))
  event.add('kubejs:sealed_ore_crate', Text.aqua('Contains 64 raw iron; Create machinery packs and unpacks it'))
  event.add('kubejs:sealed_ration_crate', Text.gold('64:1 Compressed Freight'))
  event.add('kubejs:sealed_ration_crate', Text.aqua('Contains 64 bread; Create machinery packs and unpacks it'))
  event.add('kubejs:overtime_edict', Text.gold('Timed civic work order'))
  event.add('kubejs:overtime_edict', Text.aqua('Applies Haste II and Speed I for 60 minutes'))
  event.add('kubejs:logistics_edict', Text.gold('Timed rail-priority order'))
  event.add('kubejs:logistics_edict', Text.aqua('Applies Speed II for 60 minutes; Saturation is applied on use'))
  event.add('kubejs:audit_edict', Text.gold('Timed supply-chain audit'))
  event.add('kubejs:audit_edict', Text.aqua('Applies Haste II and Night Vision for 60 minutes; Saturation is applied on use'))
  event.add('kubejs:metropolis_charter', Text.gold('Reusable metropolitan transit charter'))
  event.add('kubejs:metropolis_charter', Text.aqua('Non-consumed catalyst for Chapter 7 track-signal crafting'))

  event.add('kubejs:industrial_alloy_pallet', Text.gold('64:1 Industrial Alloy Pallet'))
  event.add('kubejs:industrial_alloy_pallet', Text.aqua('Compresses 32 Brass Ingots + 32 Sturdy Sheets; cutting restores both batches'))

  event.add('kubejs:solid_fuel_pallet', Text.gold('64:1 Solid-Fuel Pallet'))
  event.add('kubejs:solid_fuel_pallet', Text.aqua('Compresses 32 Coal Blocks + 32 Dried Kelp Blocks; cutting restores both batches'))

  event.add('kubejs:megalopolis_mandate', Text.gold('Non-consumed Chapter 8 sovereign credential'))
  event.add('kubejs:megalopolis_mandate', Text.aqua('Quest reward documenting Megalopolis authority; not consumed by the issuing quest'))

  event.add('kubejs:capital_monument_core', Text.gold('Capital Monument assembly core'))
  event.add('kubejs:capital_monument_core', Text.aqua('Sequenced Assembly output; final monument construction component'))

  event.add('kubejs:sovereign_edict', Text.gold('60-minute Sovereign Overdrive'))
  event.add('kubejs:sovereign_edict', Text.aqua('Consumes one edict; grants Speed III, Haste III, Night Vision, and an instant Saturation pulse'))

  // Corporate management credentials and virtualized workforce delegation.
  event.add('kubejs:crew_boss_badge', Text.gold('Tier 2 — Crew Boss'))
  event.add('kubejs:crew_boss_badge', Text.aqua('Unlocks crew-level ration delegation; reusable promotion catalyst for the off-screen worker cell.'))

  event.add('kubejs:dept_manager_seal', Text.gold('Tier 3 — Department Manager'))
  event.add('kubejs:dept_manager_seal', Text.aqua('Unlocks department-scale food logistics; reusable credential for automated worker-cell provisioning.'))

  event.add('kubejs:plant_director_warrant', Text.gold('Tier 4 — Plant Director'))
  event.add('kubejs:plant_director_warrant', Text.aqua('Authorizes factory-wide production standards; promotion credential for Precision Mechanism and Smart Halt milestones.'))

  event.add('kubejs:regional_governor_commission', Text.gold('Tier 5 — Regional Governor'))
  event.add('kubejs:regional_governor_commission', Text.aqua('Unlocks off-screen provincial workforce imports; returned by the recipe as a reusable catalyst.'))

  event.add('kubejs:vp_council_charter', Text.gold('Tier 6 — Chief Executive / VP Council'))
  event.add('kubejs:vp_council_charter', Text.aqua('Authorizes executive tribute conversion; reusable catalyst for alloy-pallet and city-coin taxation.'))

  event.add('kubejs:sovereign_ceo_decree', Text.gold('Tier 7 — Sovereign CEO / Emperor'))
  event.add('kubejs:sovereign_ceo_decree', Text.aqua('Unlocks sovereign fuel-pallet assembly; reusable executive authority for delegated production.'))

  event.add('kubejs:provincial_tribute', Text.gold('Provincial Tax Tribute'))
  event.add('kubejs:provincial_tribute', Text.aqua('Stateless bulk tribute from virtualized regional workforces; executive input for national production.'))
})

// TODO: AI_RESUME - Next step: Validate client tooltip rendering and localized names in Forge 1.20.1.
