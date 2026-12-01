// Create: Bureaucracy — custom civic and currency items
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
//
// KubeJS generates placeholder textures until pack assets are supplied.

StartupEvents.registry('item', event => {
  event.create('blank_scrip')

  event.create('city_coin')

  event.create('stamped_charter')
    .unstackable()

  event.create('brass_permit')
    .unstackable()

  event.create('overtime_edict')
    .maxStackSize(16)
    .glow(true)

  event.create('sealed_ore_crate')

  event.create('sealed_ration_crate')

  event.create('boiler_license')

  event.create('railway_charter')

  event.create('logistics_edict')
    .maxStackSize(16)
    .glow(true)

  event.create('storage_charter')

  event.create('audit_edict')
    .maxStackSize(16)
    .glow(true)

  // Chapter 7–9 endgame progression items. These remain stateless and NBT-free.
  event.create('metropolis_charter')

  event.create('industrial_alloy_pallet')

  event.create('solid_fuel_pallet')

  event.create('megalopolis_mandate')

  event.create('capital_monument_core')

  event.create('sovereign_edict')
    .maxStackSize(16)
    .glow(true)
})

// TODO: AI_RESUME - Next step: Validate Chapter 7–9 item registration, pallet recipes, and sovereign edict in Forge 1.20.1.
