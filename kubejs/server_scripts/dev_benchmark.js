// Create: Bureaucracy — synthetic progression QA and Spark benchmark commands
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
// Admin-only test tooling. No tick handlers or persistent gameplay state. Chunk pre-generation is explicit.

const BUREAUCRACY_BENCH_KITS = {
  1: [
    ['kubejs:stamped_charter', 1], ['kubejs:city_coin', 64],
    ['minecraft:oak_log', 64], ['minecraft:bread', 64],
    ['minecraft:raw_iron', 64], ['minecraft:cobblestone', 64]
  ],
  2: [
    ['kubejs:crew_boss_badge', 1], ['kubejs:provincial_tribute', 16],
    ['kubejs:stamped_charter', 1], ['kubejs:city_coin', 64],
    ['create:water_wheel', 4], ['create:andesite_casing', 16],
    ['minecraft:wheat', 64], ['minecraft:paper', 64]
  ],
  3: [
    ['kubejs:crew_boss_badge', 1], ['kubejs:dept_manager_seal', 1], ['kubejs:provincial_tribute', 16],
    ['kubejs:stamped_charter', 1], ['kubejs:brass_permit', 1],
    ['kubejs:blank_scrip', 64], ['kubejs:city_coin', 64],
    ['minecraft:copper_ingot', 64], ['create:zinc_ingot', 64],
    ['minecraft:gold_nugget', 64], ['minecraft:black_dye', 64]
  ],
  4: [
    ['kubejs:crew_boss_badge', 1], ['kubejs:dept_manager_seal', 1], ['kubejs:plant_director_warrant', 1], ['kubejs:provincial_tribute', 16],
    ['kubejs:stamped_charter', 1], ['kubejs:brass_permit', 1],
    ['kubejs:boiler_license', 1], ['kubejs:overtime_edict', 4],
    ['create:steam_engine', 4], ['create:precision_mechanism', 64], ['create:precision_mechanism', 36],
    ['create:brass_casing', 64], ['create:brass_casing', 64], ['create:brass_casing', 64], ['create:brass_casing', 64], ['create:brass_ingot', 64]
  ],
  5: [
    ['kubejs:crew_boss_badge', 1], ['kubejs:dept_manager_seal', 1], ['kubejs:plant_director_warrant', 1], ['kubejs:regional_governor_commission', 1], ['kubejs:provincial_tribute', 32],
    ['kubejs:stamped_charter', 1], ['kubejs:brass_permit', 1],
    ['kubejs:boiler_license', 1], ['kubejs:railway_charter', 1],
    ['kubejs:logistics_edict', 4], ['create:track', 64],
    ['create:track_signal', 32], ['create:sturdy_sheet', 64],
    ['create:railway_casing', 64], ['create:schedule', 4],
    ['create:train_door', 4], ['create:controls', 1],
    ['minecraft:iron_ingot', 64], ['minecraft:iron_ingot', 64], ['minecraft:iron_ingot', 64], ['minecraft:iron_ingot', 64],
    ['minecraft:iron_ingot', 64], ['minecraft:iron_ingot', 64], ['minecraft:iron_ingot', 64], ['minecraft:iron_ingot', 64],
    ['create:zinc_ingot', 64], ['create:zinc_ingot', 64], ['create:zinc_ingot', 64], ['create:zinc_ingot', 64],
    ['minecraft:quartz', 64], ['minecraft:quartz', 64]
  ],
  6: [
    ['kubejs:crew_boss_badge', 1], ['kubejs:dept_manager_seal', 1], ['kubejs:plant_director_warrant', 1], ['kubejs:regional_governor_commission', 1], ['kubejs:provincial_tribute', 32],
    ['kubejs:stamped_charter', 1], ['kubejs:brass_permit', 1],
    ['kubejs:boiler_license', 1], ['kubejs:railway_charter', 1],
    ['kubejs:storage_charter', 1], ['kubejs:audit_edict', 4],
    ['kubejs:sealed_ore_crate', 64], ['kubejs:sealed_ration_crate', 64],
    ['minecraft:leather', 64], ['minecraft:paper', 64],
    ['create:item_vault', 27], ['minecraft:book', 64], ['minecraft:book', 64], ['minecraft:cake', 16]
  ],
  7: [
    ['kubejs:crew_boss_badge', 1], ['kubejs:dept_manager_seal', 1], ['kubejs:plant_director_warrant', 1], ['kubejs:regional_governor_commission', 1], ['kubejs:vp_council_charter', 1], ['kubejs:provincial_tribute', 64],
    ['kubejs:stamped_charter', 1], ['kubejs:brass_permit', 1],
    ['kubejs:boiler_license', 1], ['kubejs:railway_charter', 1],
    ['kubejs:storage_charter', 1], ['kubejs:metropolis_charter', 1],
    ['kubejs:sovereign_edict', 8], ['kubejs:city_coin', 64], ['kubejs:industrial_alloy_pallet', 64],
    ['kubejs:sealed_ore_crate', 64], ['create:track_signal', 32],
    ['create:train_observer', 4], ['create:schedule', 4],
    ['create:display_link', 8], ['create:brass_ingot', 64],
    ['create:sturdy_sheet', 64], ['create:precision_mechanism', 64]
  ],
  8: [
    ['kubejs:crew_boss_badge', 1], ['kubejs:dept_manager_seal', 1], ['kubejs:plant_director_warrant', 1], ['kubejs:regional_governor_commission', 1], ['kubejs:vp_council_charter', 1], ['kubejs:provincial_tribute', 64],
    ['kubejs:stamped_charter', 1], ['kubejs:brass_permit', 1],
    ['kubejs:boiler_license', 1], ['kubejs:railway_charter', 1],
    ['kubejs:storage_charter', 1], ['kubejs:metropolis_charter', 1],
    ['kubejs:megalopolis_mandate', 1], ['kubejs:sovereign_edict', 8], ['kubejs:city_coin', 64],
    ['kubejs:industrial_alloy_pallet', 64], ['kubejs:sealed_ore_crate', 64],
    ['kubejs:solid_fuel_pallet', 64], ['kubejs:solid_fuel_pallet', 64],
    ['kubejs:sealed_ration_crate', 64], ['kubejs:sealed_ration_crate', 64],
    ['create:redstone_link', 8], ['create:stockpile_switch', 8],
    ['create:item_vault', 27], ['create:brass_funnel', 16],
    ['minecraft:coal_block', 64], ['minecraft:dried_kelp_block', 64]
  ],
  9: [
    ['kubejs:crew_boss_badge', 1], ['kubejs:dept_manager_seal', 1], ['kubejs:plant_director_warrant', 1], ['kubejs:regional_governor_commission', 1], ['kubejs:vp_council_charter', 1], ['kubejs:sovereign_ceo_decree', 1], ['kubejs:provincial_tribute', 64],
    ['kubejs:stamped_charter', 1], ['kubejs:brass_permit', 1],
    ['kubejs:boiler_license', 1], ['kubejs:railway_charter', 1],
    ['kubejs:storage_charter', 1], ['kubejs:metropolis_charter', 1],
    ['kubejs:megalopolis_mandate', 1], ['kubejs:city_coin', 64], ['kubejs:capital_monument_core', 64],
    ['kubejs:industrial_alloy_pallet', 64], ['kubejs:industrial_alloy_pallet', 64], ['kubejs:industrial_alloy_pallet', 64], ['kubejs:industrial_alloy_pallet', 64],
    ['kubejs:solid_fuel_pallet', 64], ['kubejs:solid_fuel_pallet', 64], ['kubejs:solid_fuel_pallet', 64], ['kubejs:solid_fuel_pallet', 64],
    ['kubejs:sealed_ore_crate', 64], ['kubejs:sealed_ration_crate', 64], ['kubejs:sealed_ration_crate', 64],
    ['kubejs:sovereign_edict', 16], ['create:railway_casing', 64],
    ['create:precision_mechanism', 64], ['create:precision_mechanism', 64], ['create:precision_mechanism', 64], ['create:precision_mechanism', 64], ['create:steam_engine', 32],
    ['create:blaze_burner', 64], ['minecraft:nether_star', 1],
    ['minecraft:coal_block', 64], ['minecraft:dried_kelp_block', 64]
  ]
}

ServerEvents.commandRegistry(event => {
  const { commands: Commands, arguments: Arguments } = event

  event.register(
    Commands.literal('bureaucracy_bench')
      .requires(source => source.hasPermission(2))
      .then(
        Commands.literal('kit')
          .then(
            Commands.argument('chapter_num', Arguments.INTEGER.create(event))
              .executes(ctx => {
                const chapter = Arguments.INTEGER.getResult(ctx, 'chapter_num')
                if (chapter < 1 || chapter > 9) {
                  ctx.source.sendFailure(Text.red('Chapter must be an integer from 1 through 9.'))
                  return 0
                }

                const player = ctx.source.getPlayerOrException()
                const kit = BUREAUCRACY_BENCH_KITS[chapter]
                for (const entry of kit) {
                  player.give(Item.of(entry[0], entry[1]))
                }

                ctx.source.sendSuccess(Text.gold('Granted Chapter ' + chapter + ' synthetic QA kit.'), false)
                return 1
              })
          )
      )
      .then(
        Commands.literal('pregen')
          .executes(ctx => {
            const player = ctx.source.getPlayerOrException()
            const server = ctx.source.getServer()
            if (!Platform.isLoaded('chunky')) {
              player.tell(Text.red('Chunky is not installed; pre-generation was not started.'))
              return 0
            }
            server.runCommandSilent('chunky shape circle')
            server.runCommandSilent('chunky center 0 0')
            server.runCommandSilent('chunky radius 1000')
            server.runCommandSilent('chunky quiet 1')
            const started = server.runCommandSilent('chunky start')
            if (started > 0) {
              player.tell(Text.gold('Chunky 1000-block circular pre-generation started. This is a substantial disk/CPU workload.'))
              return 1
            }
            player.tell(Text.red('Chunky did not start; inspect its command output and configuration.'))
            return 0
          })
      )
      .then(
        Commands.literal('profile')
          .executes(ctx => {
            const player = ctx.source.getPlayerOrException()
            const server = ctx.source.getServer()
            server.runCommandSilent('spark tps')
            server.runCommandSilent('spark gc')
            server.runCommandSilent('spark profiler start --timeout 15')
            player.tell(Text.gold('Spark 15-second MSPT/GC benchmark started. Stand near your test factory.'))
            return 1
          })
      )
  )
})

// TODO: AI_RESUME - Next step: Run the synthetic kits and Spark profile in a Forge 1.20.1 test world.
