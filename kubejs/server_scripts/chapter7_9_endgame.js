// Create: Bureaucracy — Chapters 7–9 endgame virtualization and gates
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
//
// Pallets are stateless, NBT-free 64-item transport abstractions.
// Each cutting recipe returns both constituent batches in one operation.

ServerEvents.recipes(event => {
  // 64:1 Industrial Alloy Pallet: 32 Brass Ingots + 32 Sturdy Sheets.
  event.recipes.create.compacting(
    'kubejs:industrial_alloy_pallet',
    ['32x create:brass_ingot', '32x create:sturdy_sheet']
  )
  event.recipes.create.cutting(
    ['32x create:brass_ingot', '32x create:sturdy_sheet'],
    'kubejs:industrial_alloy_pallet'
  )

  // 64:1 Solid-Fuel Pallet: 32 Coal Blocks + 32 Dried Kelp Blocks.
  event.recipes.create.compacting(
    'kubejs:solid_fuel_pallet',
    ['32x minecraft:coal_block', '32x minecraft:dried_kelp_block']
  )
  event.recipes.create.cutting(
    ['32x minecraft:coal_block', '32x minecraft:dried_kelp_block'],
    'kubejs:solid_fuel_pallet'
  )

  // Chapter 7: Track Signals require the reusable Metropolis Charter.
  event.remove({ output: 'create:track_signal' })
  event.shaped('4x create:track_signal', [
    ' R ',
    'BPB',
    ' C '
  ], {
    B: 'create:brass_casing',
    P: 'create:precision_mechanism',
    R: 'minecraft:redstone_torch',
    C: 'kubejs:metropolis_charter'
  }).keepIngredient('kubejs:metropolis_charter')

  // Chapter 9: four-loop Capital Monument Core Sequenced Assembly.
  // Precision Mechanism is the third Deployer input to avoid an unstackable
  // mandate catalyst jamming automated Deployer cycles.
  event.recipes.create.sequenced_assembly(
    ['kubejs:capital_monument_core'],
    'create:railway_casing',
    [
      event.recipes.create.deploying(
        'create:railway_casing',
        ['create:railway_casing', 'kubejs:industrial_alloy_pallet']
      ),
      event.recipes.create.deploying(
        'create:railway_casing',
        ['create:railway_casing', 'kubejs:solid_fuel_pallet']
      ),
      event.recipes.create.deploying(
        'create:railway_casing',
        ['create:railway_casing', 'create:precision_mechanism']
      ),
      event.recipes.create.pressing(
        'create:railway_casing',
        'create:railway_casing'
      )
    ]
  ).transitionalItem('create:railway_casing').loops(4)
})

// TODO: AI_RESUME - Next step: Run cargo run --release --manifest-path tools/meta_chain/Cargo.toml -- --release and execute in-game QA benchmark.
