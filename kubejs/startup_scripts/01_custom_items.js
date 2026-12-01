// Create: Bureaucracy — custom civic and currency items
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
//
// KubeJS generates placeholder textures until pack assets are supplied.

StartupEvents.registry('item', event => {
  event.create('blank_scrip')
    .displayName('Blank Scrip')

  event.create('city_coin')
    .displayName('City Coin')

  event.create('stamped_charter')
    .displayName('Stamped Outpost Charter')
    .unstackable()

  event.create('brass_permit')
    .displayName('Brass Industrial Permit')
    .unstackable()

  event.create('overtime_edict')
    .displayName('Edict: Mandatory Overtime')
    .maxStackSize(16)
    .glow(true)

  event.create('sealed_ore_crate')
    .displayName('Sealed Ore Crate (64x)')

  event.create('sealed_ration_crate')
    .displayName('Sealed Ration Crate (64x)')

  event.create('boiler_license')
    .displayName('Industrial Boiler License')

  event.create('railway_charter')
    .displayName('Railway Right-of-Way Charter')

  event.create('logistics_edict')
    .displayName('Edict: Express Rail Priority')
    .maxStackSize(16)
    .glow(true)

  event.create('storage_charter')
    .displayName('Municipal Logistics & Storage Charter')

  event.create('audit_edict')
    .displayName('Edict: Supply Chain Audit')
    .maxStackSize(16)
    .glow(true)
})

// TODO: AI_RESUME - Next step: Validate Chapter 6 storage charter and audit edict registration in Forge 1.20.1.
