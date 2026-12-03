# Bureaucracy Quest Source

> Canonical quest outline. Permanent slugs are immutable save identifiers; do not rename a published `@slug`.

> Format: `### @slug [kind] Title`, followed by `requires: @slug, ...`, `task: namespace:item x count`, `reward: namespace:item x count`, and optional `repeatable: true`.

## Chapter 1 — The Outpost

### @ch1:outpost_01 [standard] Establish the five-villager outpost
task: minecraft:raw_iron x 8
reward: create:water_wheel x 1

### @ch1:outpost_02 [standard] Build the hand-crank production bench
requires: @ch1:outpost_01
task: minecraft:wheat x 16
reward: create:mechanical_press x 1

### @ch1:outpost_03 [standard] Cut local timber into planks
requires: @ch1:outpost_02
task: create:wheat_flour x 24
reward: create:mechanical_saw x 1

### @ch1:outpost_04 [standard] Secure stone and andesite alloy
requires: @ch1:outpost_03
task: create:dough x 32
reward: create:brass_funnel x 2

### @ch1:outpost_05 [standard] Start a reliable bread supply
requires: @ch1:outpost_04
task: minecraft:bread x 8
reward: create:clutch x 1

### @ch1:outpost_06 [standard] Automate flour washing
requires: @ch1:outpost_05
task: minecraft:bread x 16
reward: create:stockpile_switch x 1

### @ch1:outpost_07 [standard] Smoke bread at scale
requires: @ch1:outpost_06
task: minecraft:bread x 24
reward: create:display_link x 1

### @ch1:outpost_08 [standard] Build the first worker depot
requires: @ch1:outpost_07
task: minecraft:raw_iron x 32
reward: create:display_board x 1

### @ch1:outpost_09 [standard] Route food to worker storage
requires: @ch1:outpost_08
task: create:crushed_raw_iron x 8
reward: create:goggles x 1

### @ch1:outpost_10 [permit] Prove the worker food buffer
requires: @ch1:outpost_09
task: minecraft:iron_ingot x 16
reward: create:extendo_grip x 1

### @ch1:outpost_11 [standard] Crush raw iron for processing
requires: @ch1:outpost_10, @ch1:outpost_09
task: minecraft:oak_log x 24
reward: create:brown_toolbox x 1

### @ch1:outpost_12 [standard] Wash crushed ore
requires: @ch1:outpost_11
task: create:andesite_casing x 32
reward: kubejs:overtime_edict x 2

### @ch1:outpost_13 [standard] Store processed metal safely
requires: @ch1:outpost_12
task: create:item_vault x 8
reward: kubejs:logistics_edict x 2

### @ch1:outpost_14 [standard] Build the starter saw line
requires: @ch1:outpost_13
task: create:shaft x 16
reward: kubejs:audit_edict x 2

### @ch1:outpost_15 [standard] Install the input vault
requires: @ch1:outpost_14
task: create:stockpile_switch x 24
reward: kubejs:sovereign_edict x 1

### @ch1:outpost_16 [standard] Install the output vault
requires: @ch1:outpost_15
task: create:stockpile_switch x 32
reward: minecraft:emerald x 8

### @ch1:outpost_17 [standard] Add the power-input clutch
requires: @ch1:outpost_16
task: create:display_link x 8
reward: minecraft:gold_ingot x 4

### @ch1:outpost_18 [permit] Wire the stockpile switch
requires: @ch1:outpost_17, @ch1:outpost_16
task: create:display_board x 16
reward: create:shaft x 8

### @ch1:outpost_19 [standard] Set the 95 percent stop threshold
requires: @ch1:outpost_18
task: minecraft:paper x 24
reward: create:cogwheel x 8

### @ch1:outpost_20 [standard] Test the 75 percent restart threshold
requires: @ch1:outpost_19
task: minecraft:oak_log x 32
reward: create:andesite_alloy x 16

### @ch1:outpost_21 [standard] Pair the full-output display
requires: @ch1:outpost_20
task: minecraft:cobblestone x 8
reward: create:andesite_casing x 4

### @ch1:outpost_22 [gate] Pass the Outpost charter audit
requires: @ch1:outpost_21
task: minecraft:oak_planks x 16
reward: minecraft:bread x 16

## Chapter 2 — The Hamlet

### @ch2:hamlet_01 [standard] Establish the Hamlet farm
requires: @ch1:outpost_22
task: minecraft:wheat x 16
reward: create:stockpile_switch x 1

### @ch2:hamlet_02 [standard] Build a water wheel
requires: @ch2:hamlet_01
task: create:water_wheel x 1
reward: create:display_link x 1

### @ch2:hamlet_03 [standard] Automate wheat harvesting
requires: @ch2:hamlet_02
task: create:mechanical_harvester x 1
reward: create:display_board x 1

### @ch2:hamlet_04 [standard] Mill wheat into flour
requires: @ch2:hamlet_03
task: create:millstone x 1
reward: create:goggles x 1

### @ch2:hamlet_05 [standard] Expand bread throughput
requires: @ch2:hamlet_04
task: minecraft:raw_iron x 8
reward: create:extendo_grip x 1

### @ch2:hamlet_06 [standard] Build a compact food buffer
requires: @ch2:hamlet_05
task: create:crushed_raw_iron x 16
reward: create:brown_toolbox x 1

### @ch2:hamlet_07 [standard] Construct the Schematicannon
requires: @ch2:hamlet_06
task: minecraft:iron_ingot x 24
reward: kubejs:overtime_edict x 2

### @ch2:hamlet_08 [standard] Print the first approved layout
requires: @ch2:hamlet_07
task: minecraft:oak_log x 32
reward: kubejs:logistics_edict x 2

### @ch2:hamlet_09 [standard] Align the footprint to one chunk
requires: @ch2:hamlet_08
task: create:andesite_casing x 8
reward: kubejs:audit_edict x 2

### @ch2:hamlet_10 [permit] Build the first belt interface
requires: @ch2:hamlet_09
task: create:item_vault x 16
reward: kubejs:sovereign_edict x 1

### @ch2:hamlet_11 [standard] Add an overflow-safe output
requires: @ch2:hamlet_10, @ch2:hamlet_09
task: create:shaft x 24
reward: minecraft:emerald x 8

### @ch2:hamlet_12 [standard] Install the Smart Halt display
requires: @ch2:hamlet_11
task: create:stockpile_switch x 32
reward: minecraft:gold_ingot x 4

### @ch2:hamlet_13 [standard] Test chunk-boundary item transfer
requires: @ch2:hamlet_12
task: create:stockpile_switch x 8
reward: create:shaft x 8

### @ch2:hamlet_14 [standard] Build a second water-wheel supply
requires: @ch2:hamlet_13
task: create:large_water_wheel x 1
reward: create:cogwheel x 8

### @ch2:hamlet_15 [standard] Route food to worker housing
requires: @ch2:hamlet_14
task: create:display_board x 24
reward: create:andesite_alloy x 16

### @ch2:hamlet_16 [standard] Mechanize crop-row soil preparation
requires: @ch2:hamlet_15
task: create:mechanical_plough x 1
reward: create:andesite_casing x 4

### @ch2:hamlet_17 [standard] Build the farm input vault
requires: @ch2:hamlet_16
task: minecraft:oak_log x 8
reward: minecraft:bread x 16

### @ch2:hamlet_18 [permit] Build the farm output vault
requires: @ch2:hamlet_17, @ch2:hamlet_16
task: minecraft:cobblestone x 16
reward: create:water_wheel x 1

### @ch2:hamlet_19 [standard] Add the farm clutch
requires: @ch2:hamlet_18
task: create:clutch x 1
reward: create:mechanical_press x 1

### @ch2:hamlet_20 [standard] Tune stockpile hysteresis
requires: @ch2:hamlet_19
task: create:stockpile_switch x 1
reward: create:mechanical_saw x 1

### @ch2:hamlet_21 [standard] Validate the Hamlet depot
requires: @ch2:hamlet_20
task: create:display_board x 1
reward: create:brass_funnel x 2

### @ch2:hamlet_22 [gate] Pass the Hamlet charter audit
requires: @ch2:hamlet_21
task: create:wheat_flour x 16
reward: create:clutch x 1

## Chapter 3 — The Town

### @ch3:town_01 [standard] Establish the Town paper mill
requires: @ch2:hamlet_22
task: minecraft:bread x 8
reward: create:brown_toolbox x 1

### @ch3:town_02 [standard] Automate paper production
requires: @ch3:town_01
task: minecraft:raw_iron x 16
reward: kubejs:overtime_edict x 2

### @ch3:town_03 [standard] Automate black dye supply
requires: @ch3:town_02
task: create:crushed_raw_iron x 24
reward: kubejs:logistics_edict x 2

### @ch3:town_04 [standard] Create blank scrip
requires: @ch3:town_03
task: minecraft:iron_ingot x 32
reward: kubejs:audit_edict x 2

### @ch3:town_05 [standard] Build the Royal Mint basin
requires: @ch3:town_04
task: minecraft:oak_log x 8
reward: kubejs:sovereign_edict x 1

### @ch3:town_06 [standard] Install the minting press
requires: @ch3:town_05
task: create:andesite_casing x 16
reward: minecraft:emerald x 8

### @ch3:town_07 [standard] Deploy gold onto blank scrip
requires: @ch3:town_06
task: create:item_vault x 24
reward: minecraft:gold_ingot x 4

### @ch3:town_08 [standard] Press City Coins
requires: @ch3:town_07
task: create:shaft x 32
reward: create:shaft x 8

### @ch3:town_09 [standard] Return the Brass Permit catalyst
requires: @ch3:town_08
task: create:stockpile_switch x 8
reward: create:cogwheel x 8

### @ch3:town_10 [permit] Build the brass mixing line
requires: @ch3:town_09
task: create:stockpile_switch x 16
reward: create:andesite_alloy x 16

### @ch3:town_11 [standard] Heat the brass basin
requires: @ch3:town_10, @ch3:town_09
task: create:display_link x 24
reward: create:andesite_casing x 4

### @ch3:town_12 [standard] Buffer brass ingots
requires: @ch3:town_11
task: create:display_board x 32
reward: minecraft:bread x 16

### @ch3:town_13 [standard] Automate ink logistics
requires: @ch3:town_12
task: minecraft:paper x 8
reward: create:water_wheel x 1

### @ch3:town_14 [standard] Build the mint input vault
requires: @ch3:town_13
task: minecraft:oak_log x 16
reward: create:mechanical_press x 1

### @ch3:town_15 [standard] Build the mint output vault
requires: @ch3:town_14
task: minecraft:cobblestone x 24
reward: create:mechanical_saw x 1

### @ch3:town_16 [standard] Add Smart Halt control
requires: @ch3:town_15
task: minecraft:oak_planks x 32
reward: create:brass_funnel x 2

### @ch3:town_17 [standard] Add the full-output display
requires: @ch3:town_16
task: minecraft:raw_iron x 8
reward: create:clutch x 1

### @ch3:town_18 [permit] Create a permit recovery route
requires: @ch3:town_17, @ch3:town_16
task: minecraft:wheat x 16
reward: create:stockpile_switch x 1

### @ch3:town_19 [standard] Expand worker payroll
requires: @ch3:town_18
task: create:wheat_flour x 24
reward: create:display_link x 1

### @ch3:town_20 [standard] Automate coin transport
requires: @ch3:town_19
task: create:dough x 32
reward: create:display_board x 1

### @ch3:town_21 [standard] Audit mint throughput
requires: @ch3:town_20
task: minecraft:bread x 8
reward: create:goggles x 1

### @ch3:town_22 [gate] Pass the Town charter audit
requires: @ch3:town_21
task: minecraft:bread x 16
reward: create:extendo_grip x 1

## Chapter 4 — Factory District

### @ch4:factory_01 [standard] Establish the Factory District
requires: @ch3:town_22
task: minecraft:iron_ingot x 8
reward: minecraft:emerald x 8

### @ch4:factory_02 [standard] Build a linear belt bus
requires: @ch4:factory_01
task: minecraft:oak_log x 16
reward: minecraft:gold_ingot x 4

### @ch4:factory_03 [standard] Install the mechanical press
requires: @ch4:factory_02
task: create:andesite_casing x 24
reward: create:shaft x 8

### @ch4:factory_04 [standard] Automate sheet production
requires: @ch4:factory_03
task: create:item_vault x 32
reward: create:cogwheel x 8

### @ch4:factory_05 [standard] Build a mechanical saw cell
requires: @ch4:factory_04
task: create:shaft x 8
reward: create:andesite_alloy x 16

### @ch4:factory_06 [standard] Install a mechanical arm
requires: @ch4:factory_05
task: create:stockpile_switch x 16
reward: create:andesite_casing x 4

### @ch4:factory_07 [standard] Add a steam engine
requires: @ch4:factory_06
task: create:steam_engine x 1
reward: minecraft:bread x 16

### @ch4:factory_08 [standard] Automate boiler fuel delivery
requires: @ch4:factory_07
task: create:display_link x 32
reward: create:water_wheel x 1

### @ch4:factory_09 [standard] Build a basin processing cell
requires: @ch4:factory_08
task: create:display_board x 8
reward: create:mechanical_press x 1

### @ch4:factory_10 [permit] Route machine outputs to vaults
requires: @ch4:factory_09
task: minecraft:paper x 16
reward: create:mechanical_saw x 1

### @ch4:factory_11 [standard] Add the external clutch drive
requires: @ch4:factory_10, @ch4:factory_09
task: minecraft:oak_log x 24
reward: create:brass_funnel x 2

### @ch4:factory_12 [standard] Supply the primary Stockpile Switch
requires: @ch4:factory_11
task: create:stockpile_switch x 1
reward: create:clutch x 1

### @ch4:factory_13 [standard] Supply the power-input Clutch
requires: @ch4:factory_12
task: create:clutch x 1
reward: create:stockpile_switch x 1

### @ch4:factory_14 [standard] Supply a second Stockpile Switch for 75 percent resume
requires: @ch4:factory_13
task: create:stockpile_switch x 1
reward: create:display_link x 1

### @ch4:factory_15 [standard] Supply a Display Link for the output monitor
requires: @ch4:factory_14
task: create:display_link x 1
reward: create:display_board x 1

### @ch4:factory_16 [standard] Supply a Display Board for the full-output warning
requires: @ch4:factory_15
task: create:display_board x 1
reward: create:goggles x 1

### @ch4:factory_17 [standard] Build a second production lane
requires: @ch4:factory_16
task: create:dough x 8
reward: create:extendo_grip x 1

### @ch4:factory_18 [permit] Supply Brass Funnels for the explicit junk allowlist
requires: @ch4:factory_17, @ch4:factory_16
task: create:brass_funnel x 2
reward: create:brown_toolbox x 1

### @ch4:factory_19 [standard] Test a blocked rare-item route
requires: @ch4:factory_18
task: minecraft:bread x 24
reward: kubejs:overtime_edict x 2

### @ch4:factory_20 [standard] Buffer factory inputs
requires: @ch4:factory_19
task: minecraft:bread x 32
reward: kubejs:logistics_edict x 2

### @ch4:factory_21 [standard] Measure factory throughput
requires: @ch4:factory_20
task: minecraft:raw_iron x 8
reward: kubejs:audit_edict x 2

### @ch4:factory_22 [gate] Pass the Factory District audit
requires: @ch4:factory_21
task: create:crushed_raw_iron x 16
reward: kubejs:sovereign_edict x 1

## Chapter 5 — Railway Boom

### @ch5:railway_01 [standard] Survey the depleted starter ore zone
requires: @ch4:factory_22
task: create:item_vault x 8
reward: create:andesite_casing x 4

### @ch5:railway_02 [standard] Build the railway charter office
requires: @ch5:railway_01
task: create:shaft x 16
reward: minecraft:bread x 16

### @ch5:railway_03 [standard] Unlock train controls
requires: @ch5:railway_02
task: create:controls x 1
reward: create:water_wheel x 1

### @ch5:railway_04 [standard] Manufacture railway tracks
requires: @ch5:railway_03
task: create:track x 8
reward: create:mechanical_press x 1

### @ch5:railway_05 [standard] Assemble the first locomotive
requires: @ch5:railway_04
task: create:display_link x 8
reward: create:mechanical_saw x 1

### @ch5:railway_06 [standard] Build a loading station
requires: @ch5:railway_05
task: create:display_board x 16
reward: create:brass_funnel x 2

### @ch5:railway_07 [standard] Build an unloading station
requires: @ch5:railway_06
task: minecraft:paper x 24
reward: create:clutch x 1

### @ch5:railway_08 [standard] Automate raw ore loading
requires: @ch5:railway_07
task: minecraft:oak_log x 32
reward: create:stockpile_switch x 1

### @ch5:railway_09 [standard] Automate ore unloading
requires: @ch5:railway_08
task: minecraft:cobblestone x 8
reward: create:display_link x 1

### @ch5:railway_10 [permit] Build a rail-side item vault
requires: @ch5:railway_09
task: minecraft:oak_planks x 16
reward: create:display_board x 1

### @ch5:railway_11 [standard] Add a train schedule
requires: @ch5:railway_10, @ch5:railway_09
task: minecraft:raw_iron x 24
reward: create:goggles x 1

### @ch5:railway_12 [standard] Test scheduled freight delivery
requires: @ch5:railway_11
task: minecraft:wheat x 32
reward: create:extendo_grip x 1

### @ch5:railway_13 [standard] Build a chunk-aligned transfer
requires: @ch5:railway_12
task: create:wheat_flour x 8
reward: create:brown_toolbox x 1

### @ch5:railway_14 [standard] Install the outpost clutch
requires: @ch5:railway_13
task: create:dough x 16
reward: kubejs:overtime_edict x 2

### @ch5:railway_15 [standard] Add the stockpile switch
requires: @ch5:railway_14
task: minecraft:bread x 24
reward: kubejs:logistics_edict x 2

### @ch5:railway_16 [standard] Configure 95/75 hysteresis
requires: @ch5:railway_15
task: minecraft:bread x 32
reward: kubejs:audit_edict x 2

### @ch5:railway_17 [standard] Pair the station display
requires: @ch5:railway_16
task: minecraft:bread x 8
reward: kubejs:sovereign_edict x 1

### @ch5:railway_18 [permit] Build a filtered overflow funnel
requires: @ch5:railway_17, @ch5:railway_16
task: minecraft:raw_iron x 16
reward: minecraft:emerald x 8

### @ch5:railway_19 [standard] Test a stalled freight route
requires: @ch5:railway_18
task: create:crushed_raw_iron x 24
reward: minecraft:gold_ingot x 4

### @ch5:railway_20 [standard] Recover a lost railway charter
requires: @ch5:railway_19
task: minecraft:iron_ingot x 32
reward: create:shaft x 8

### @ch5:railway_21 [standard] Automate railway maintenance
requires: @ch5:railway_20
task: minecraft:oak_log x 8
reward: create:cogwheel x 8

### @ch5:railway_22 [gate] Pass the Railway Boom audit
requires: @ch5:railway_21
task: create:andesite_casing x 16
reward: create:andesite_alloy x 16

## Chapter 6 — Bureaucracy

### @ch6:bureaucracy_01 [standard] Establish the Bureaucracy warehouse
requires: @ch5:railway_22
task: create:stockpile_switch x 8
reward: create:brass_funnel x 2

### @ch6:bureaucracy_02 [standard] Pack raw iron into freight crates
requires: @ch6:bureaucracy_01
task: kubejs:sealed_ore_crate x 1
reward: create:clutch x 1

### @ch6:bureaucracy_03 [standard] Unpack raw iron freight
requires: @ch6:bureaucracy_02
task: minecraft:raw_iron x 64
reward: create:stockpile_switch x 1

### @ch6:bureaucracy_04 [standard] Pack bread into ration crates
requires: @ch6:bureaucracy_03
task: kubejs:sealed_ration_crate x 1
reward: create:display_link x 1

### @ch6:bureaucracy_05 [standard] Unpack ration freight
requires: @ch6:bureaucracy_04
task: minecraft:bread x 64
reward: create:display_board x 1

### @ch6:bureaucracy_06 [standard] Automate leather supply
requires: @ch6:bureaucracy_05
task: minecraft:cobblestone x 16
reward: create:goggles x 1

### @ch6:bureaucracy_07 [standard] Supply paper for the book assembly line
requires: @ch6:bureaucracy_06
task: minecraft:paper x 2
reward: create:extendo_grip x 1

### @ch6:bureaucracy_08 [standard] Press books at scale
requires: @ch6:bureaucracy_07
task: minecraft:book x 2
reward: create:brown_toolbox x 1

### @ch6:bureaucracy_09 [standard] Supply Item Vault modules
requires: @ch6:bureaucracy_10
task: create:item_vault x 8
reward: kubejs:overtime_edict x 2

### @ch6:bureaucracy_10 [permit] Unlock the storage charter
requires: @ch6:bureaucracy_08
task: minecraft:paper x 16
reward: kubejs:storage_charter x 1

### @ch6:bureaucracy_11 [standard] Supply a Precision Mechanism for the optional digital-storage terminal
requires: @ch6:bureaucracy_10, @ch6:bureaucracy_09
task: create:precision_mechanism x 1
reward: kubejs:audit_edict x 2

### @ch6:bureaucracy_12 [standard] Stock the citizen cake buffer
requires: @ch6:bureaucracy_11
task: minecraft:cake x 32
reward: kubejs:sovereign_edict x 1

### @ch6:bureaucracy_13 [standard] Stock citizen cake delivery orders
requires: @ch6:bureaucracy_12
task: minecraft:cake x 8
reward: minecraft:emerald x 8

### @ch6:bureaucracy_14 [standard] Buffer worker rations
requires: @ch6:bureaucracy_13
task: minecraft:bread x 16
reward: minecraft:gold_ingot x 4

### @ch6:bureaucracy_15 [standard] Supply the warehouse power-input Clutch
requires: @ch6:bureaucracy_14
task: create:clutch x 1
reward: create:shaft x 8

### @ch6:bureaucracy_16 [standard] Supply a Display Link for the warehouse monitor
requires: @ch6:bureaucracy_15
task: create:display_link x 1
reward: create:cogwheel x 8

### @ch6:bureaucracy_17 [standard] Supply the Stockpile Switch for 95 percent stop
requires: @ch6:bureaucracy_16
task: create:stockpile_switch x 1
reward: create:andesite_alloy x 16

### @ch6:bureaucracy_18 [permit] Supply a second Stockpile Switch for 75 percent restart
requires: @ch6:bureaucracy_17, @ch6:bureaucracy_16
task: create:stockpile_switch x 1
reward: create:andesite_casing x 4

### @ch6:bureaucracy_19 [standard] Add a filtered overflow route
requires: @ch6:bureaucracy_18
task: create:andesite_casing x 24
reward: minecraft:bread x 16

### @ch6:bureaucracy_20 [standard] Test freight crate throughput
requires: @ch6:bureaucracy_19
task: create:item_vault x 32
reward: create:water_wheel x 1

### @ch6:bureaucracy_21 [standard] Audit the logistics network
requires: @ch6:bureaucracy_20
task: create:shaft x 8
reward: create:mechanical_press x 1

### @ch6:bureaucracy_22 [gate] Pass the Bureaucracy charter audit
requires: @ch6:bureaucracy_21
task: create:stockpile_switch x 16
reward: create:mechanical_saw x 1

## Chapter 7 — Metropolis

### @ch7:metropolis_01 [standard] Establish the Metropolis rail grid
requires: @ch6:bureaucracy_22
task: minecraft:paper x 8
reward: create:goggles x 1

### @ch7:metropolis_02 [standard] Build the first multi-train junction
requires: @ch7:metropolis_01
task: minecraft:oak_log x 16
reward: create:extendo_grip x 1

### @ch7:metropolis_03 [standard] Add train signal control
requires: @ch7:metropolis_02
task: minecraft:cobblestone x 24
reward: create:brown_toolbox x 1

### @ch7:metropolis_04 [standard] Automate track-signal production
requires: @ch7:metropolis_03
task: minecraft:oak_planks x 32
reward: kubejs:overtime_edict x 2

### @ch7:metropolis_05 [standard] Build a regional freight hub
requires: @ch7:metropolis_04
task: minecraft:raw_iron x 8
reward: kubejs:logistics_edict x 2

### @ch7:metropolis_06 [standard] Build an alloy pallet cell
requires: @ch7:metropolis_05
task: minecraft:wheat x 16
reward: kubejs:audit_edict x 2

### @ch7:metropolis_07 [standard] Pack brass and sturdy sheets
requires: @ch7:metropolis_06
task: create:wheat_flour x 24
reward: kubejs:sovereign_edict x 1

### @ch7:metropolis_08 [standard] Unpack alloy pallets
requires: @ch7:metropolis_07
task: create:dough x 32
reward: minecraft:emerald x 8

### @ch7:metropolis_09 [standard] Schedule inbound freight
requires: @ch7:metropolis_08
task: minecraft:bread x 8
reward: minecraft:gold_ingot x 4

### @ch7:metropolis_10 [permit] Schedule outbound freight
requires: @ch7:metropolis_09
task: minecraft:bread x 16
reward: create:shaft x 8

### @ch7:metropolis_11 [standard] Build demand-driven outpost sleep
requires: @ch7:metropolis_10, @ch7:metropolis_09
task: minecraft:bread x 24
reward: create:cogwheel x 8

### @ch7:metropolis_12 [standard] Wire the outpost chunk loader
requires: @ch7:metropolis_11
task: minecraft:raw_iron x 32
reward: create:andesite_alloy x 16

### @ch7:metropolis_13 [standard] Add train-triggered wake-up
requires: @ch7:metropolis_12
task: create:crushed_raw_iron x 8
reward: create:andesite_casing x 4

### @ch7:metropolis_14 [standard] Test wake-up lead time
requires: @ch7:metropolis_13
task: minecraft:iron_ingot x 16
reward: minecraft:bread x 16

### @ch7:metropolis_15 [standard] Install outpost Smart Halt
requires: @ch7:metropolis_14
task: minecraft:oak_log x 24
reward: create:water_wheel x 1

### @ch7:metropolis_16 [standard] Tune 95/75 hysteresis
requires: @ch7:metropolis_15
task: create:andesite_casing x 32
reward: create:mechanical_press x 1

### @ch7:metropolis_17 [standard] Pair the remote Display Link
requires: @ch7:metropolis_16
task: create:item_vault x 8
reward: create:mechanical_saw x 1

### @ch7:metropolis_18 [permit] Test chunk unload boundaries
requires: @ch7:metropolis_17, @ch7:metropolis_16
task: create:shaft x 16
reward: create:brass_funnel x 2

### @ch7:metropolis_19 [standard] Test train arrival under load
requires: @ch7:metropolis_18
task: create:stockpile_switch x 24
reward: create:clutch x 1

### @ch7:metropolis_20 [standard] Build a rail dispatch board
requires: @ch7:metropolis_19
task: create:stockpile_switch x 32
reward: create:stockpile_switch x 1

### @ch7:metropolis_21 [standard] Claim the Metropolis force-load grid
requires: @ch7:metropolis_20
task: create:display_link x 8
reward: create:display_link x 1

### @ch7:metropolis_22 [gate] Pass the Metropolis charter audit
requires: @ch7:metropolis_21
task: create:display_board x 16
reward: create:display_board x 1

## Chapter 8 — Megalopolis

### @ch8:megalopolis_01 [standard] Establish the Megalopolis district grid
requires: @ch7:metropolis_22
task: minecraft:oak_planks x 8
reward: kubejs:audit_edict x 2

### @ch8:megalopolis_02 [standard] Print a 2x2 chunk blueprint
requires: @ch8:megalopolis_01
task: minecraft:raw_iron x 16
reward: kubejs:sovereign_edict x 1

### @ch8:megalopolis_03 [standard] Build the bulk fuel pallet cell
requires: @ch8:megalopolis_02
task: minecraft:wheat x 24
reward: minecraft:emerald x 8

### @ch8:megalopolis_04 [standard] Pack coal and kelp blocks
requires: @ch8:megalopolis_03
task: create:wheat_flour x 32
reward: minecraft:gold_ingot x 4

### @ch8:megalopolis_05 [standard] Unpack bulk fuel pallets
requires: @ch8:megalopolis_04
task: create:dough x 8
reward: create:shaft x 8

### @ch8:megalopolis_06 [standard] Build the regional food depot
requires: @ch8:megalopolis_05
task: minecraft:bread x 16
reward: create:cogwheel x 8

### @ch8:megalopolis_07 [standard] Scale worker housing above 100 NPCs
requires: @ch8:megalopolis_06
task: minecraft:bread x 24
reward: create:andesite_alloy x 16

### @ch8:megalopolis_08 [standard] Automate bulk ration delivery
requires: @ch8:megalopolis_07
task: minecraft:bread x 32
reward: create:andesite_casing x 4

### @ch8:megalopolis_09 [standard] Build parallel factory buses
requires: @ch8:megalopolis_08
task: minecraft:raw_iron x 8
reward: minecraft:bread x 16

### @ch8:megalopolis_10 [permit] Install district input vaults
requires: @ch8:megalopolis_09
task: create:crushed_raw_iron x 16
reward: create:water_wheel x 1

### @ch8:megalopolis_11 [standard] Install district output vaults
requires: @ch8:megalopolis_10, @ch8:megalopolis_09
task: minecraft:iron_ingot x 24
reward: create:mechanical_press x 1

### @ch8:megalopolis_12 [standard] Add district Smart Halt control
requires: @ch8:megalopolis_11
task: minecraft:oak_log x 32
reward: create:mechanical_saw x 1

### @ch8:megalopolis_13 [standard] Pair district Display Links
requires: @ch8:megalopolis_12
task: create:andesite_casing x 8
reward: create:brass_funnel x 2

### @ch8:megalopolis_14 [standard] Set 95 percent stop behavior
requires: @ch8:megalopolis_13
task: create:item_vault x 16
reward: create:clutch x 1

### @ch8:megalopolis_15 [standard] Set 75 percent resume behavior
requires: @ch8:megalopolis_14
task: create:shaft x 24
reward: create:stockpile_switch x 1

### @ch8:megalopolis_16 [standard] Build a safe filtered waste lane
requires: @ch8:megalopolis_15
task: create:stockpile_switch x 32
reward: create:display_link x 1

### @ch8:megalopolis_17 [standard] Test four-chunk belt interfaces
requires: @ch8:megalopolis_16
task: create:stockpile_switch x 8
reward: create:display_board x 1

### @ch8:megalopolis_18 [permit] Test district train handoffs
requires: @ch8:megalopolis_17, @ch8:megalopolis_16
task: create:display_link x 16
reward: create:goggles x 1

### @ch8:megalopolis_19 [standard] Schedule demand-driven loading
requires: @ch8:megalopolis_18
task: create:display_board x 24
reward: create:extendo_grip x 1

### @ch8:megalopolis_20 [standard] Add remote outpost sleep
requires: @ch8:megalopolis_19
task: minecraft:paper x 32
reward: create:brown_toolbox x 1

### @ch8:megalopolis_21 [standard] Audit city-scale throughput
requires: @ch8:megalopolis_20
task: minecraft:oak_log x 8
reward: kubejs:overtime_edict x 2

### @ch8:megalopolis_22 [gate] Pass the Megalopolis charter audit
requires: @ch8:megalopolis_21
task: minecraft:cobblestone x 16
reward: kubejs:logistics_edict x 2

## Chapter 9 — The Capital

### @ch9:capital_01 [standard] Establish the Capital foundation
requires: @ch8:megalopolis_22
task: create:wheat_flour x 8
reward: create:cogwheel x 8

### @ch9:capital_02 [standard] Build the Monument power ring
requires: @ch9:capital_01
task: create:dough x 16
reward: create:andesite_alloy x 16

### @ch9:capital_03 [standard] Expand the solid-fuel pallet line
requires: @ch9:capital_02
task: minecraft:bread x 24
reward: create:andesite_casing x 4

### @ch9:capital_04 [standard] Deliver coal-block pallets
requires: @ch9:capital_03
task: minecraft:bread x 32
reward: minecraft:bread x 16

### @ch9:capital_05 [standard] Deliver dried-kelp pallets
requires: @ch9:capital_04
task: minecraft:bread x 8
reward: create:water_wheel x 1

### @ch9:capital_06 [standard] Build the Blaze Burner array
requires: @ch9:capital_05
task: minecraft:raw_iron x 16
reward: create:mechanical_press x 1

### @ch9:capital_07 [standard] Install Steam Engine distribution
requires: @ch9:capital_06
task: create:crushed_raw_iron x 24
reward: create:mechanical_saw x 1

### @ch9:capital_08 [standard] Balance rotational power
requires: @ch9:capital_07
task: minecraft:iron_ingot x 32
reward: create:brass_funnel x 2

### @ch9:capital_09 [standard] Build the Monument input vault
requires: @ch9:capital_08
task: minecraft:oak_log x 8
reward: create:clutch x 1

### @ch9:capital_10 [permit] Build the Monument output vault
requires: @ch9:capital_09
task: create:andesite_casing x 16
reward: create:stockpile_switch x 1

### @ch9:capital_11 [standard] Add the Monument clutch
requires: @ch9:capital_10, @ch9:capital_09
task: create:item_vault x 24
reward: create:display_link x 1

### @ch9:capital_12 [standard] Install the Stockpile Switch
requires: @ch9:capital_11
task: create:shaft x 32
reward: create:display_board x 1

### @ch9:capital_13 [standard] Set 95 percent stop threshold
requires: @ch9:capital_12
task: create:stockpile_switch x 8
reward: create:goggles x 1

### @ch9:capital_14 [standard] Set 75 percent restart threshold
requires: @ch9:capital_13
task: create:stockpile_switch x 16
reward: create:extendo_grip x 1

### @ch9:capital_15 [standard] Pair the Monument Display Link
requires: @ch9:capital_14
task: create:display_link x 24
reward: create:brown_toolbox x 1

### @ch9:capital_16 [standard] Display the full-output warning
requires: @ch9:capital_15
task: create:display_board x 32
reward: kubejs:overtime_edict x 2

### @ch9:capital_17 [standard] Build redundant fuel transport
requires: @ch9:capital_16
task: minecraft:paper x 8
reward: kubejs:logistics_edict x 2

### @ch9:capital_18 [permit] Test fuel starvation recovery
requires: @ch9:capital_17, @ch9:capital_16
task: minecraft:oak_log x 16
reward: kubejs:audit_edict x 2

### @ch9:capital_19 [standard] Test full-capacity shutdown
requires: @ch9:capital_18
task: minecraft:cobblestone x 24
reward: kubejs:sovereign_edict x 1

### @ch9:capital_20 [standard] Test resumed production
requires: @ch9:capital_19
task: minecraft:oak_planks x 32
reward: minecraft:emerald x 8

### @ch9:capital_21 [standard] Complete the Capital Monument Core
requires: @ch9:capital_20
task: minecraft:raw_iron x 8
reward: minecraft:gold_ingot x 4

### @ch9:capital_22 [gate] Pass the final Capital audit
requires: @ch9:capital_21
task: minecraft:wheat x 16
reward: create:shaft x 8

## Governance & Lost-Permit Recovery

### @gov:two_hour_shift [standard] Two-hour shift bounty
requires: @ch1:outpost_22
task: minecraft:bread x 128
reward: kubejs:overtime_edict x 1
repeatable: true

### @gov:two_hour_logistics [standard] Two-hour logistics bounty
requires: @ch4:factory_22
task: create:andesite_casing x 64
reward: kubejs:logistics_edict x 1
repeatable: true

### @gov:two_hour_audit [standard] Two-hour audit bounty
requires: @ch6:bureaucracy_22
task: minecraft:book x 64
reward: kubejs:audit_edict x 1
repeatable: true

### @gov:two_hour_goggles [standard] Two-hour inspection bounty
requires: @ch3:town_22
task: create:precision_mechanism x 32
reward: create:goggles x 1
repeatable: true

### @gov:two_hour_extendo [standard] Two-hour reach bounty
requires: @ch5:railway_22
task: create:brass_sheet x 64
reward: create:extendo_grip x 1
repeatable: true

### @gov:two_hour_toolbox [standard] Two-hour toolbox bounty
requires: @ch6:bureaucracy_22
task: create:brass_ingot x 64
reward: create:brown_toolbox x 1
repeatable: true

### @gov:force_load_slots [permit] District force-load allowance
requires: @ch7:metropolis_22
task: minecraft:emerald x 64
reward: minecraft:emerald_block x 4
repeatable: true

### @gov:lost_outpost_permit [permit] Recover the Outpost Charter
requires: @ch1:outpost_22
task: minecraft:paper x 1
reward: kubejs:stamped_charter x 1
repeatable: true

### @gov:lost_brass_permit [permit] Recover the Brass Permit
requires: @ch3:town_22
task: minecraft:paper x 1
reward: kubejs:brass_permit x 1
repeatable: true

### @gov:lost_boiler_license [permit] Recover the Boiler License
requires: @ch4:factory_22
task: minecraft:paper x 1
reward: kubejs:boiler_license x 1
repeatable: true

### @gov:lost_railway_charter [permit] Recover the Railway Charter
requires: @ch5:railway_22
task: minecraft:paper x 1
reward: kubejs:railway_charter x 1
repeatable: true

### @gov:lost_storage_charter [permit] Recover the Storage Charter
requires: @ch6:bureaucracy_22
task: minecraft:paper x 1
reward: kubejs:storage_charter x 1
repeatable: true

// Corporate Hierarchy — canonical FNV-1a quest source

### @corp:rung_1_solo_founder [standard] Rung 1 — Solo Founder
task: minecraft:bread x 16
reward: minecraft:emerald x 8
reward: minecraft:bread x 16

### @corp:rung_2_crew_boss [permit] Rung 2 — Crew Boss
requires: @corp:rung_1_solo_founder, @ch2:hamlet_22
task: minecraft:bread x 128
task: minecraft:oak_planks x 64
reward: kubejs:crew_boss_badge x 1
reward: create:brass_funnel x 2

### @corp:rung_3_department_manager [permit] Rung 3 — Department Manager
requires: @corp:rung_2_crew_boss, @ch3:town_22
task: kubejs:city_coin x 500
task: minecraft:bread x 256
reward: kubejs:dept_manager_seal x 1
reward: kubejs:overtime_edict x 1

### @corp:rung_4_plant_director [permit] Rung 4 — Plant Director
requires: @corp:rung_3_department_manager, @ch4:factory_22
task: create:precision_mechanism x 32
task: create:stockpile_switch x 4
reward: kubejs:plant_director_warrant x 1
reward: create:item_vault x 2

### @corp:rung_5_regional_governor [permit] Rung 5 — Regional Governor
requires: @corp:rung_4_plant_director, @ch5:railway_22
task: kubejs:city_coin x 2500
task: kubejs:sealed_ration_crate x 16
reward: kubejs:regional_governor_commission x 1
command: /ftbchunks admin extra_force_load_chunks @p add 8
elevate_perms: true

### @corp:rung_6_vp_council [permit] Rung 6 — Chief Executive / VP Council
requires: @corp:rung_5_regional_governor, @ch7:metropolis_22
task: kubejs:city_coin x 15000
task: kubejs:provincial_tribute x 32
reward: kubejs:vp_council_charter x 1
reward: kubejs:sovereign_edict x 2

### @corp:rung_7_sovereign_ceo [gate] Rung 7 — Sovereign CEO / Emperor
requires: @corp:rung_6_vp_council, @ch9:capital_22
task: kubejs:city_coin x 50000
task: kubejs:provincial_tribute x 64
reward: kubejs:sovereign_ceo_decree x 1
reward: kubejs:sovereign_edict x 16

### @corp:reissue_crew_boss [standard] Lost Promotion Reissue — Crew Boss Badge
requires: @corp:rung_2_crew_boss
task: minecraft:paper x 1
reward: kubejs:crew_boss_badge x 1
repeatable: true

### @corp:reissue_department_manager [standard] Lost Promotion Reissue — Department Manager Seal
requires: @corp:rung_3_department_manager
task: minecraft:paper x 1
reward: kubejs:dept_manager_seal x 1
repeatable: true

### @corp:reissue_plant_director [standard] Lost Promotion Reissue — Plant Director Warrant
requires: @corp:rung_4_plant_director
task: minecraft:paper x 1
reward: kubejs:plant_director_warrant x 1
repeatable: true

### @corp:reissue_regional_governor [standard] Lost Promotion Reissue — Regional Governor Commission
requires: @corp:rung_5_regional_governor
task: minecraft:paper x 1
reward: kubejs:regional_governor_commission x 1
repeatable: true

### @corp:reissue_vp_council [standard] Lost Promotion Reissue — VP Council Charter
requires: @corp:rung_6_vp_council
task: minecraft:paper x 1
reward: kubejs:vp_council_charter x 1
repeatable: true

### @corp:reissue_sovereign_ceo [standard] Lost Promotion Reissue — Sovereign CEO Decree
requires: @corp:rung_7_sovereign_ceo
task: minecraft:paper x 1
reward: kubejs:sovereign_ceo_decree x 1
repeatable: true

### @corp:reissue_founder_charter [standard] Lost Promotion Reissue — Founder Charter
requires: @corp:rung_1_solo_founder
task: minecraft:paper x 1
reward: kubejs:stamped_charter x 1
repeatable: true

### @gov:lost_metropolis_charter [permit] Recover the Metropolis Charter
requires: @ch7:metropolis_22
task: minecraft:paper x 1
reward: kubejs:metropolis_charter x 1
repeatable: true

### @gov:lost_megalopolis_mandate [permit] Recover the Megalopolis Mandate
requires: @ch8:megalopolis_22
task: minecraft:paper x 1
reward: kubejs:megalopolis_mandate x 1
repeatable: true

### @gov:emergency_starter_kit [standard] Emergency Starter Kit — First-Spawn Recovery
task: minecraft:dirt x 1
reward: create:mechanical_saw x 1
reward: create:hand_crank x 1
reward: minecraft:oak_planks x 16
reward: minecraft:bread x 16
repeatable: true
