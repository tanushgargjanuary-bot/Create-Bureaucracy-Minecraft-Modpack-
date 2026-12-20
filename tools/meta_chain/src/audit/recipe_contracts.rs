use super::ToolResult;
use std::fs;
use std::path::Path;

fn recipe_by_id<'a>(
    recipes: &'a [serde_json::Value],
    id: &str,
) -> ToolResult<&'a serde_json::Value> {
    recipes
        .iter()
        .find(|recipe| recipe.get("id").and_then(|value| value.as_str()) == Some(id))
        .ok_or_else(|| format!("missing required Chapter 1/3 recipe {id}").into())
}

pub(super) fn check_chapter_one_processing_contract(repo_root: &Path) -> ToolResult<usize> {
    let manifest: serde_json::Value = serde_json::from_str(&fs::read_to_string(
        repo_root.join("config/bureaucracy/recipes_manifest.json"),
    )?)?;
    let recipes = manifest
        .get("recipes")
        .and_then(|value| value.as_array())
        .ok_or("manifest has no recipes array")?;
    if recipes.len() != 65 {
        return Err(format!(
            "recipe manifest contains {} entries; expected 65 canonical recipes",
            recipes.len()
        )
        .into());
    }
    let chapter_one = recipes
        .iter()
        .filter(|recipe| recipe.get("chapter").and_then(|value| value.as_u64()) == Some(1))
        .cloned()
        .collect::<Vec<_>>();
    if chapter_one.len() != 45 {
        return Err(format!(
            "Chapter 1 manifest has {} entries; expected 45 (43 cutting + flour washing + bread smoking)",
            chapter_one.len()
        )
        .into());
    }

    let check_recipe = |id: &str, machine: &str, input: &str, output: &str| -> ToolResult<()> {
        let recipe = recipe_by_id(&chapter_one, id)?;
        let actual_machine = recipe.get("machine").and_then(|value| value.as_str());
        let actual_input = recipe
            .get("inputs")
            .and_then(|value| value.as_array())
            .and_then(|items| items.first())
            .and_then(|value| value.as_str());
        let actual_output = recipe
            .get("outputs")
            .and_then(|value| value.as_array())
            .and_then(|items| items.first())
            .and_then(|value| value.as_str());
        if actual_machine != Some(machine)
            || actual_input != Some(input)
            || actual_output != Some(output)
        {
            return Err(format!(
                "{id}: expected {machine} {input} -> {output}; found {actual_machine:?} {actual_input:?} -> {actual_output:?}"
            )
            .into());
        }
        Ok(())
    };

    const WOOD_FAMILIES: [&str; 8] = [
        "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry",
    ];
    let mut checked = 0usize;
    for family in WOOD_FAMILIES {
        for input_kind in ["log", "stripped_log", "wood", "stripped_wood"] {
            let input_id = match input_kind {
                "log" => format!("minecraft:{family}_log"),
                "stripped_log" => format!("minecraft:stripped_{family}_log"),
                "wood" => format!("minecraft:{family}_wood"),
                "stripped_wood" => format!("minecraft:stripped_{family}_wood"),
                _ => unreachable!(),
            };
            let id = match input_kind {
                "log" => format!("ch1_{family}_log_planks"),
                "stripped_log" => format!("ch1_stripped_{family}_log_planks"),
                "wood" => format!("ch1_{family}_wood_planks"),
                "stripped_wood" => format!("ch1_stripped_{family}_wood_planks"),
                _ => unreachable!(),
            };
            check_recipe(
                &id,
                "cutting",
                &input_id,
                &format!("6x minecraft:{family}_planks"),
            )?;
            checked += 1;
        }
    }

    for (family, base, plank) in [
        ("crimson", "stem", "crimson_planks"),
        ("crimson", "hyphae", "crimson_planks"),
        ("warped", "stem", "warped_planks"),
        ("warped", "hyphae", "warped_planks"),
    ] {
        for stripped in [false, true] {
            let input_id = if stripped {
                format!("minecraft:stripped_{family}_{base}")
            } else {
                format!("minecraft:{family}_{base}")
            };
            let id = if stripped {
                format!("ch1_stripped_{family}_{base}_planks")
            } else {
                format!("ch1_{family}_{base}_planks")
            };
            check_recipe(&id, "cutting", &input_id, &format!("6x minecraft:{plank}"))?;
            checked += 1;
        }
    }

    for (id, input) in [
        ("ch1_bamboo_planks", "minecraft:bamboo_block"),
        (
            "ch1_stripped_bamboo_planks",
            "minecraft:stripped_bamboo_block",
        ),
    ] {
        check_recipe(id, "cutting", input, "3x minecraft:bamboo_planks")?;
        checked += 1;
    }
    check_recipe(
        "ch1_sticks",
        "cutting",
        "#minecraft:planks",
        "4x minecraft:stick",
    )?;
    checked += 1;
    check_recipe(
        "ch1_dough",
        "splashing",
        "create:wheat_flour",
        "create:dough",
    )?;
    checked += 1;
    check_recipe("ch1_bread", "smoking", "create:dough", "2x minecraft:bread")?;
    checked += 1;

    let loader = fs::read_to_string(repo_root.join("kubejs/server_scripts/manifest_loader.js"))?;
    if !loader.contains("event.smoking(outputs[0], inputs[0])")
        || loader.contains("event.recipes.create.smoking")
    {
        return Err(
            "manifest_loader.js must dispatch smoking recipes through RecipesEventJS.event.smoking, not a nonexistent Create smoking method"
                .into(),
        );
    }

    let gates = fs::read_to_string(repo_root.join("kubejs/server_scripts/chapter1_2_gates.js"))?;
    if gates.contains("event.remove({ output: '#minecraft:planks' })") {
        return Err(
            "Chapter 1 plank removal must not use an unrestricted output-only filter".into(),
        );
    }
    for required in [
        "event.remove({ mod: 'minecraft', type: 'minecraft:crafting_shaped', output: '#minecraft:planks' })",
        "event.remove({ type: 'minecraft:crafting_shaped', output: 'minecraft:stick' })",
        "event.remove({ type: 'minecraft:crafting_shaped', output: 'minecraft:bread' })",
        "event.remove({ id: 'create:splashing/wheat_flour' })",
        "'minecraft:raw_iron'",
        "'minecraft:raw_copper'",
        "'minecraft:smelting'",
        "'minecraft:blasting'",
    ] {
        if !gates.contains(required) {
            return Err(
                format!("Chapter 1 recipe gate is missing expected rule: {required}").into(),
            );
        }
    }

    let baseline = fs::read_to_string(repo_root.join("CHAPTER1_CREATE_RECIPE_BASELINE.md"))?;
    for required in [
        "create:crushing/raw_iron",
        "create:splashing/crushed_raw_iron",
        "create:crushing/raw_copper",
        "create:splashing/crushed_raw_copper",
        "create:milling/wheat",
        "create:splashing/wheat_flour",
        "Create 6.0.8",
        "not a declaration that the user's installed mod JAR is Create 6.0.8",
    ] {
        if !baseline.contains(required) {
            return Err(format!("Chapter 1 Create recipe baseline is missing: {required}").into());
        }
    }
    Ok(checked)
}

pub(super) fn check_chapter_three_minting_contract(repo_root: &Path) -> ToolResult<()> {
    let manifest: serde_json::Value = serde_json::from_str(&fs::read_to_string(
        repo_root.join("config/bureaucracy/recipes_manifest.json"),
    )?)?;
    let recipes = manifest
        .get("recipes")
        .and_then(|value| value.as_array())
        .ok_or("manifest has no recipes array")?;

    let coin = recipe_by_id(recipes, "ch3_city_coin")?;
    if coin.get("machine").and_then(|value| value.as_str()) != Some("sequenced_assembly")
        || coin
            .get("transitional_item")
            .and_then(|value| value.as_str())
            != Some("kubejs:blank_scrip")
        || coin
            .get("outputs")
            .and_then(|value| value.as_array())
            .map(|values| {
                values
                    .iter()
                    .any(|value| value.as_str() == Some("kubejs:city_coin"))
            })
            != Some(true)
    {
        return Err(
            "ch3_city_coin must be a Blank Scrip Sequenced Assembly that outputs City Coin".into(),
        );
    }
    let coin_sequence = coin
        .get("sequence")
        .and_then(|value| value.as_array())
        .ok_or("ch3_city_coin has no sequence")?;
    let expected_steps = [
        (
            "deploying",
            vec!["kubejs:blank_scrip", "minecraft:gold_nugget"],
        ),
        ("pressing", vec!["kubejs:blank_scrip"]),
    ];
    if coin_sequence.len() != expected_steps.len() {
        return Err("ch3_city_coin must have exactly two Deploying/Pressing steps".into());
    }
    for (index, (machine, expected_inputs)) in expected_steps.iter().enumerate() {
        let step = &coin_sequence[index];
        let actual_machine = step.get("machine").and_then(|value| value.as_str());
        let actual_inputs = step
            .get("inputs")
            .and_then(|value| value.as_array())
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if actual_machine != Some(*machine) || actual_inputs != expected_inputs.to_vec() {
            return Err(format!("ch3_city_coin sequence step {index} does not match the approved Deploying/Pressing contract").into());
        }
    }

    let brass = recipe_by_id(recipes, "ch3_brass")?;
    let brass_outputs = brass
        .get("outputs")
        .and_then(|value| value.as_array())
        .ok_or("ch3_brass has no outputs array")?;
    let permit_returned = brass_outputs
        .iter()
        .any(|value| value.as_str() == Some("kubejs:brass_permit"));
    let brass_inputs = brass
        .get("inputs")
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let brass_heated = brass.get("heated").and_then(|value| value.as_bool()) == Some(true);
    let brass_ingot_returned = brass_outputs
        .iter()
        .any(|value| value.as_str() == Some("2x create:brass_ingot"));
    if brass.get("machine").and_then(|value| value.as_str()) != Some("mixing")
        || brass.get("catalyst").and_then(|value| value.as_str()) != Some("kubejs:brass_permit")
        || !permit_returned
        || !brass_ingot_returned
        || !brass_heated
        || brass_inputs != ["minecraft:copper_ingot", "create:zinc_ingot"]
    {
        return Err(
            "ch3_brass must heat copper/zinc mixing, return two brass ingots, and return the Brass Permit catalyst"
                .into(),
        );
    }
    Ok(())
}

fn recipe_string_list(
    recipe: &serde_json::Value,
    id: &str,
    field: &str,
) -> ToolResult<Vec<String>> {
    let values = recipe
        .get(field)
        .and_then(|value| value.as_array())
        .ok_or_else(|| format!("{id}: {field} must be an array"))?;
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{id}: {field}[{index}] must be a string").into())
        })
        .collect()
}

fn check_recipe_contract(
    recipes: &[serde_json::Value],
    id: &str,
    chapter: u64,
    machine: &str,
    inputs: &[&str],
    outputs: &[&str],
) -> ToolResult<()> {
    let recipe = recipe_by_id(recipes, id)?;
    if recipe.get("chapter").and_then(|value| value.as_u64()) != Some(chapter)
        || recipe.get("machine").and_then(|value| value.as_str()) != Some(machine)
    {
        return Err(format!("{id}: expected Chapter {chapter} {machine} recipe").into());
    }
    let actual_inputs = recipe_string_list(recipe, id, "inputs")?;
    let actual_outputs = recipe_string_list(recipe, id, "outputs")?;
    let expected_inputs = inputs
        .iter()
        .map(|value| (*value).to_owned())
        .collect::<Vec<_>>();
    let expected_outputs = outputs
        .iter()
        .map(|value| (*value).to_owned())
        .collect::<Vec<_>>();
    if actual_inputs != expected_inputs || actual_outputs != expected_outputs {
        return Err(format!(
            "{id}: recipe inputs/outputs changed; expected {expected_inputs:?} -> {expected_outputs:?}, got {actual_inputs:?} -> {actual_outputs:?}"
        )
        .into());
    }
    Ok(())
}

fn check_sequenced_recipe_contract(
    recipes: &[serde_json::Value],
    id: &str,
    chapter: u64,
    inputs: &[&str],
    outputs: &[&str],
    sequence_meta: (u64, &str),
    expected_steps: &[(&str, &[&str])],
) -> ToolResult<()> {
    let (loops, transitional_item) = sequence_meta;
    check_recipe_contract(recipes, id, chapter, "sequenced_assembly", inputs, outputs)?;
    let recipe = recipe_by_id(recipes, id)?;
    if recipe.get("loops").and_then(|value| value.as_u64()) != Some(loops)
        || recipe
            .get("transitional_item")
            .and_then(|value| value.as_str())
            != Some(transitional_item)
    {
        return Err(format!(
            "{id}: expected {loops} loops and transitional item {transitional_item}"
        )
        .into());
    }
    let steps = recipe
        .get("sequence")
        .and_then(|value| value.as_array())
        .ok_or_else(|| format!("{id}: sequence must be an array"))?;
    if steps.len() != expected_steps.len() {
        return Err(format!(
            "{id}: expected {} sequence steps, found {}",
            expected_steps.len(),
            steps.len()
        )
        .into());
    }
    for (index, (step, (expected_machine, expected_inputs))) in
        steps.iter().zip(expected_steps).enumerate()
    {
        let machine = step.get("machine").and_then(|value| value.as_str());
        let actual_inputs = recipe_string_list(step, id, "inputs")?;
        let expected_inputs = expected_inputs
            .iter()
            .map(|value| (*value).to_owned())
            .collect::<Vec<_>>();
        if machine != Some(*expected_machine) || actual_inputs != expected_inputs {
            return Err(format!(
                "{id}: sequence step {index} expected {expected_machine} {expected_inputs:?}, got {machine:?} {actual_inputs:?}"
            )
            .into());
        }
    }
    Ok(())
}

fn check_recipe_catalyst(
    recipes: &[serde_json::Value],
    id: &str,
    expected_catalyst: &str,
) -> ToolResult<()> {
    let recipe = recipe_by_id(recipes, id)?;
    if recipe.get("catalyst").and_then(|value| value.as_str()) != Some(expected_catalyst) {
        return Err(format!("{id}: expected catalyst {expected_catalyst}").into());
    }
    Ok(())
}

pub(super) fn check_late_chapter_processing_contract(repo_root: &Path) -> ToolResult<usize> {
    let manifest: serde_json::Value = serde_json::from_str(&fs::read_to_string(
        repo_root.join("config/bureaucracy/recipes_manifest.json"),
    )?)?;
    let recipes = manifest
        .get("recipes")
        .and_then(|value| value.as_array())
        .ok_or("manifest has no recipes array")?;

    // Tom's Simple Storage is an optional external integration. Keep the
    // recipe behind Platform.isLoaded and use the registry ID, not the old
    // pre-rename ts.storage_terminal identifier.
    let logistics_script =
        fs::read_to_string(repo_root.join("kubejs/server_scripts/chapter6_logistics.js"))?;
    if !logistics_script.contains("Platform.isLoaded('toms_storage')")
        || logistics_script
            .matches("toms_storage:storage_terminal")
            .count()
            != 3
        || logistics_script.contains("toms_storage:ts.storage_terminal")
    {
        return Err(
            "Chapter 6 optional Tom's Storage recipe must be mod-guarded and use toms_storage:storage_terminal"
                .into(),
        );
    }

    // Chapter 4: the manifest remains the sole owner of the two custom processing recipes.
    check_recipe_contract(
        recipes,
        "ch4_steam_press",
        4,
        "pressing",
        &["create:andesite_alloy"],
        &["create:iron_sheet"],
    )?;
    check_recipe_contract(
        recipes,
        "ch4_splashing",
        4,
        "splashing",
        &["minecraft:gravel"],
        &["minecraft:flint"],
    )?;

    // Chapter 5: one track recipe consumes one slab and a nugget per looped sequence.
    check_sequenced_recipe_contract(
        recipes,
        "ch5_track",
        5,
        &["minecraft:smooth_stone_slab", "minecraft:iron_nugget"],
        &["8x create:track"],
        (1, "minecraft:smooth_stone_slab"),
        &[
            (
                "deploying",
                &["minecraft:smooth_stone_slab", "minecraft:iron_nugget"],
            ),
            (
                "deploying",
                &["minecraft:smooth_stone_slab", "minecraft:iron_nugget"],
            ),
            ("pressing", &["minecraft:smooth_stone_slab"]),
        ],
    )?;

    // Chapter 6: freight packing and unpacking must conserve their 64-item payloads.
    check_recipe_contract(
        recipes,
        "ch6_ore_crate_pack",
        6,
        "compacting",
        &["64x minecraft:raw_iron"],
        &["kubejs:sealed_ore_crate"],
    )?;
    check_recipe_contract(
        recipes,
        "ch6_ore_crate_unpack",
        6,
        "cutting",
        &["kubejs:sealed_ore_crate"],
        &["64x minecraft:raw_iron"],
    )?;
    check_recipe_contract(
        recipes,
        "ch6_ration_pack",
        6,
        "compacting",
        &["64x minecraft:bread"],
        &["kubejs:sealed_ration_crate"],
    )?;
    check_recipe_contract(
        recipes,
        "ch6_ration_unpack",
        6,
        "cutting",
        &["kubejs:sealed_ration_crate"],
        &["64x minecraft:bread"],
    )?;
    check_sequenced_recipe_contract(
        recipes,
        "ch6_books",
        6,
        &["minecraft:leather", "minecraft:paper"],
        &["2x minecraft:book"],
        (1, "minecraft:leather"),
        &[
            ("deploying", &["minecraft:leather", "minecraft:paper"]),
            ("deploying", &["minecraft:leather", "minecraft:paper"]),
            ("pressing", &["minecraft:leather"]),
        ],
    )?;

    // Chapter 7 and 8 pallet pairs must round-trip their exact bulk inputs.
    check_recipe_contract(
        recipes,
        "ch7_alloy_pallet",
        7,
        "compacting",
        &["32x create:brass_ingot", "32x create:sturdy_sheet"],
        &["kubejs:industrial_alloy_pallet"],
    )?;
    check_recipe_contract(
        recipes,
        "ch7_alloy_unpack",
        7,
        "cutting",
        &["kubejs:industrial_alloy_pallet"],
        &["32x create:brass_ingot", "32x create:sturdy_sheet"],
    )?;
    check_recipe_contract(
        recipes,
        "ch8_fuel_pallet",
        8,
        "compacting",
        &["32x minecraft:coal_block", "32x minecraft:dried_kelp_block"],
        &["kubejs:solid_fuel_pallet"],
    )?;
    check_recipe_contract(
        recipes,
        "ch8_fuel_unpack",
        8,
        "cutting",
        &["kubejs:solid_fuel_pallet"],
        &["32x minecraft:coal_block", "32x minecraft:dried_kelp_block"],
    )?;

    // Chapter 9: the final monument core is a four-loop, four-stage assembly.
    check_sequenced_recipe_contract(
        recipes,
        "ch9_monument_core",
        9,
        &[
            "create:railway_casing",
            "kubejs:industrial_alloy_pallet",
            "kubejs:solid_fuel_pallet",
            "create:precision_mechanism",
        ],
        &["kubejs:capital_monument_core"],
        (4, "create:railway_casing"),
        &[
            (
                "deploying",
                &["create:railway_casing", "kubejs:industrial_alloy_pallet"],
            ),
            (
                "deploying",
                &["create:railway_casing", "kubejs:solid_fuel_pallet"],
            ),
            (
                "deploying",
                &["create:railway_casing", "create:precision_mechanism"],
            ),
            ("pressing", &["create:railway_casing"]),
        ],
    )?;

    // The corporate management recipes retain their credentials as returned catalysts.
    check_recipe_contract(
        recipes,
        "mgmt_crew_ration_unpack",
        2,
        "mixing",
        &["kubejs:sealed_ration_crate"],
        &[
            "64x minecraft:bread",
            "8x minecraft:cooked_beef",
            "kubejs:crew_boss_badge",
        ],
    )?;
    check_recipe_catalyst(recipes, "mgmt_crew_ration_unpack", "kubejs:crew_boss_badge")?;

    check_recipe_contract(
        recipes,
        "mgmt_department_ration_unpack",
        3,
        "mixing",
        &["kubejs:sealed_ration_crate"],
        &[
            "64x minecraft:bread",
            "8x minecraft:cooked_beef",
            "kubejs:dept_manager_seal",
        ],
    )?;
    check_recipe_catalyst(
        recipes,
        "mgmt_department_ration_unpack",
        "kubejs:dept_manager_seal",
    )?;

    check_recipe_contract(
        recipes,
        "mgmt_provincial_imports",
        5,
        "mixing",
        &["kubejs:sealed_ration_crate", "16x kubejs:city_coin"],
        &[
            "2x kubejs:sealed_ore_crate",
            "kubejs:provincial_tribute",
            "kubejs:regional_governor_commission",
        ],
    )?;
    check_recipe_catalyst(
        recipes,
        "mgmt_provincial_imports",
        "kubejs:regional_governor_commission",
    )?;

    check_recipe_contract(
        recipes,
        "mgmt_vp_executive_tribute",
        7,
        "compacting",
        &["4x kubejs:provincial_tribute"],
        &[
            "kubejs:industrial_alloy_pallet",
            "128x kubejs:city_coin",
            "kubejs:vp_council_charter",
        ],
    )?;
    check_recipe_catalyst(
        recipes,
        "mgmt_vp_executive_tribute",
        "kubejs:vp_council_charter",
    )?;

    check_sequenced_recipe_contract(
        recipes,
        "mgmt_sovereign_fuel_assembly",
        9,
        &[
            "kubejs:provincial_tribute",
            "kubejs:sovereign_ceo_decree",
            "kubejs:city_coin",
        ],
        &["kubejs:solid_fuel_pallet", "kubejs:sovereign_ceo_decree"],
        (1, "kubejs:provincial_tribute"),
        &[
            (
                "deploying",
                &["kubejs:provincial_tribute", "kubejs:sovereign_ceo_decree"],
            ),
            (
                "deploying",
                &["kubejs:provincial_tribute", "kubejs:city_coin"],
            ),
            ("pressing", &["kubejs:provincial_tribute"]),
        ],
    )?;
    check_recipe_catalyst(
        recipes,
        "mgmt_sovereign_fuel_assembly",
        "kubejs:sovereign_ceo_decree",
    )?;

    Ok(18)
}

#[cfg(test)]
mod tests {
    use super::{
        check_chapter_one_processing_contract, check_chapter_three_minting_contract,
        check_late_chapter_processing_contract, check_recipe_catalyst, check_recipe_contract,
        recipe_string_list,
    };
    use crate::audit::test_support::repo_root;
    use serde_json::json;

    #[test]
    fn all_eighteen_late_chapter_and_management_recipe_contracts_match() {
        assert_eq!(
            check_late_chapter_processing_contract(repo_root()).unwrap(),
            18
        );
    }

    #[test]
    fn chapter_one_and_three_recipe_contracts_match_repository() {
        assert_eq!(check_chapter_one_processing_contract(repo_root()).unwrap(), 45);
        assert!(check_chapter_three_minting_contract(repo_root()).is_ok());
    }

    #[test]
    fn recipe_helpers_reject_non_string_entries_and_mismatched_catalyst() {
        let bad_recipe = json!({
            "id": "r_bad",
            "chapter": 4,
            "machine": "pressing",
            "inputs": [123],
            "outputs": ["create:iron_sheet"],
            "catalyst": "kubejs:wrong_permit"
        });
        assert!(recipe_string_list(&bad_recipe, "r_bad", "inputs").is_err());
        assert!(check_recipe_contract(
            std::slice::from_ref(&bad_recipe),
            "r_bad",
            4,
            "pressing",
            &["create:andesite_alloy"],
            &["create:iron_sheet"],
        )
        .is_err());
        assert!(check_recipe_catalyst(
            &[bad_recipe],
            "r_bad",
            "kubejs:brass_permit"
        )
        .is_err());
    }
}
