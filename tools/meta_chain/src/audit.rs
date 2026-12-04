use flate2::read::GzDecoder;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::io::Read;
use std::path::Path;
use walkdir::WalkDir;

type ToolResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

const CATALYSTS: [&str; 13] = [
    "stamped_charter",
    "brass_permit",
    "boiler_license",
    "railway_charter",
    "storage_charter",
    "metropolis_charter",
    "megalopolis_mandate",
    "crew_boss_badge",
    "dept_manager_seal",
    "plant_director_warrant",
    "regional_governor_commission",
    "vp_council_charter",
    "sovereign_ceo_decree",
];

const BULK_ITEMS: [&str; 5] = [
    "kubejs:sealed_ore_crate",
    "kubejs:sealed_ration_crate",
    "kubejs:city_coin",
    "kubejs:blank_scrip",
    "kubejs:industrial_alloy_pallet",
];

fn item_tokens(source: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = source;
    while let Some(index) = rest.find("kubejs:") {
        rest = &rest[index..];
        let token = rest
            .split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':')))
            .next()
            .unwrap_or_default();
        if token.len() > "kubejs:".len() {
            found.insert(token.to_owned());
        }
        rest = &rest["kubejs:".len().min(rest.len())..];
    }
    found
}

fn registered_items(source: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = source;
    while let Some(index) = rest.find("event.create('") {
        rest = &rest[index + "event.create('".len()..];
        if let Some(end) = rest.find('\'') {
            found.insert(format!("kubejs:{}", &rest[..end]));
            rest = &rest[end + 1..];
        } else {
            break;
        }
    }
    found
}

fn normalize_item(value: &str) -> &str {
    let value = value.trim();
    if let Some((count, item)) = value.split_once('x') {
        if count.trim().parse::<u32>().is_ok() {
            return item.trim();
        }
    }
    value
}

fn check_recovery_quests(markdown: &str) -> ToolResult<()> {
    for catalyst in CATALYSTS {
        let reward = format!("reward: kubejs:{catalyst} x ");
        let mut covered = false;
        for block in markdown.split("### @").skip(1) {
            let paper_task = block
                .lines()
                .any(|line| line.trim() == "task: minecraft:paper x 1");
            let gated = block
                .lines()
                .any(|line| line.trim_start().starts_with("requires: @"));
            if block.contains(&reward)
                && block.lines().any(|line| line.trim() == "repeatable: true")
                && paper_task
                && gated
            {
                covered = true;
                break;
            }
        }
        if !covered {
            return Err(format!(
                "catalyst kubejs:{catalyst} has no repeatable paper recovery quest"
            )
            .into());
        }
    }
    Ok(())
}

fn is_repository_script(repo_root: &Path, path: &Path, relative: &str) -> bool {
    path == repo_root.join(relative)
}

fn check_starter_kit_migration_contract(source: &str) -> ToolResult<()> {
    let legacy_guard = "if (!data.getBoolean('bureaucracy_starter_given') && data.getBoolean('bureaucracy_started'))";
    let Some(guard_offset) = source.find(legacy_guard) else {
        return Err(
            "auto_setup.js must recognize the legacy bureaucracy_started completion flag".into(),
        );
    };
    let Some(migration_offset) = source[guard_offset..]
        .find("data.putBoolean('bureaucracy_starter_given', true)")
        .map(|offset| guard_offset + offset)
    else {
        return Err(
            "auto_setup.js must migrate the legacy starter flag before kit delivery".into(),
        );
    };
    let Some(grant_gate_offset) = source.find("if (!data.getBoolean('bureaucracy_starter_given'))")
    else {
        return Err("auto_setup.js must retain the new one-time starter-kit gate".into());
    };
    let grant_source = &source[grant_gate_offset..];
    if migration_offset >= grant_gate_offset
        || !grant_source.contains("data.putBoolean('bureaucracy_starter_given', true)")
        || !grant_source.contains("data.putBoolean('bureaucracy_started', true)")
    {
        return Err("auto_setup.js must migrate legacy state before granting and preserve both completion flags".into());
    }
    Ok(())
}

fn scan_scripts(repo_root: &Path, registry: &BTreeSet<String>) -> ToolResult<()> {
    for entry in WalkDir::new(repo_root.join("kubejs"))
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if !entry.file_type().is_file() || path.extension().and_then(|s| s.to_str()) != Some("js") {
            continue;
        }
        let source = fs::read_to_string(path)?;
        let display = path
            .strip_prefix(repo_root)
            .unwrap_or(path)
            .display()
            .to_string();
        if path.file_name().and_then(|name| name.to_str()) == Some("entity_sweeper.js") {
            return Err(format!(
                "{display}: global entity/item sweeper scripts are prohibited by _RULES.md"
            )
            .into());
        }
        let is_syntax_reference = is_repository_script(
            repo_root,
            path,
            "kubejs/server_scripts/00_syntax_reference.js",
        );
        let is_manifest_loader =
            is_repository_script(repo_root, path, "kubejs/server_scripts/manifest_loader.js");
        if !is_syntax_reference
            && !source
                .lines()
                .last()
                .unwrap_or_default()
                .trim_start()
                .starts_with("// TODO: AI_RESUME")
        {
            return Err(format!(
                "{display}: active KubeJS file must end with a // TODO: AI_RESUME marker"
            )
            .into());
        }
        let lower = source.to_lowercase();
        if !is_syntax_reference {
            for item in item_tokens(&source) {
                if !registry.contains(&item) {
                    return Err(format!(
                        "{display}: {item} is referenced but not registered in 01_custom_items.js"
                    )
                    .into());
                }
            }
            if source.contains("event.recipes.create.") && !is_manifest_loader {
                return Err(format!("{display}: custom Create processing recipes must be owned by manifest_loader.js").into());
            }
        }
        if lower.contains("minecolonies") {
            return Err(format!("{display}: banned MineColonies reference").into());
        }
        if source.contains("ClientEvents.loggedIn") {
            return Err(format!("{display}: unsupported ClientEvents.loggedIn API").into());
        }
        if source.contains("Age:600s") {
            return Err(format!("{display}: exact-age NBT sweeper predicate is forbidden").into());
        }
        if source.contains(".withNBT(") && BULK_ITEMS.iter().any(|item| source.contains(item)) {
            return Err(format!("{display}: NBT attached to a stateless bulk item").into());
        }
        if !is_syntax_reference {
            for pattern in [
                "LevelEvents.tick",
                "PlayerEvents.tick",
                "ServerEvents.tick",
                "TickEvents",
            ] {
                if source.contains(pattern) {
                    return Err(format!(
                        "{display}: banned gameplay tick-polling pattern '{pattern}'"
                    )
                    .into());
                }
            }
            for pattern in [
                "PathNavigation",
                "PathfinderMob",
                "MoveControl",
                "navigation.moveTo",
            ] {
                if source.contains(pattern) {
                    return Err(format!(
                        "{display}: custom pathfinding NPC logic is prohibited ('{pattern}')"
                    )
                    .into());
                }
            }
        }
        let mut offset = 0usize;
        while let Some(index) = source[offset..].find(".keepIngredient(") {
            let absolute = offset + index;
            let start = absolute.saturating_sub(600);
            if source[start..absolute].contains("recipes.create") {
                return Err(
                    format!("{display}: .keepIngredient() used in a Create recipe chain").into(),
                );
            }
            offset = absolute + ".keepIngredient(".len();
        }
    }
    Ok(())
}

fn validate_manifest_item(value: &str, recipe_id: &str, field: &str) -> ToolResult<String> {
    let normalized = normalize_item(value).trim();
    if normalized.is_empty() {
        return Err(format!("{recipe_id}: empty item in {field}").into());
    }
    if let Some((count, _)) = value.split_once('x') {
        if let Ok(parsed) = count.trim().parse::<u64>() {
            if parsed == 0 {
                return Err(format!("{recipe_id}: zero item count in {field}: {value}").into());
            }
        }
    }
    if !(normalized.starts_with("minecraft:")
        || normalized.starts_with("create:")
        || normalized.starts_with("kubejs:")
        || normalized.starts_with('#'))
    {
        return Err(format!("{recipe_id}: invalid item namespace in {field}: {normalized}").into());
    }
    Ok(normalized.to_owned())
}

fn check_manifest(repo_root: &Path, registry: &BTreeSet<String>) -> ToolResult<()> {
    const MACHINES: [&str; 7] = [
        "cutting",
        "splashing",
        "smoking",
        "pressing",
        "mixing",
        "compacting",
        "sequenced_assembly",
    ];
    const SEQUENCE_MACHINES: [&str; 3] = ["deploying", "pressing", "cutting"];
    let loader = fs::read_to_string(repo_root.join("kubejs/server_scripts/manifest_loader.js"))?;
    for machine in MACHINES {
        if !loader.contains(&format!("'{machine}'")) {
            return Err(
                format!("manifest_loader.js does not declare supported machine {machine}").into(),
            );
        }
    }
    for machine in SEQUENCE_MACHINES {
        if !loader.contains(&format!("case '{machine}'")) {
            return Err(format!(
                "manifest_loader.js does not implement sequence machine {machine}"
            )
            .into());
        }
    }
    let path = repo_root.join("config/bureaucracy/recipes_manifest.json");
    let value: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let recipes = value
        .get("recipes")
        .and_then(|v| v.as_array())
        .ok_or("manifest has no recipes array")?;
    let mut ids = BTreeSet::new();
    for recipe in recipes {
        let id = recipe
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or("manifest recipe is missing id")?;
        if id.trim().is_empty() {
            return Err("manifest recipe has an empty id".into());
        }
        if !ids.insert(id.to_owned()) {
            return Err(format!("duplicate manifest recipe ID {id}").into());
        }
        let chapter = recipe
            .get("chapter")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| format!("{id}: missing numeric chapter"))?;
        if !(1..=9).contains(&chapter) {
            return Err(format!("{id}: chapter {chapter} is outside 1..=9").into());
        }
        let machine = recipe
            .get("machine")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("{id}: missing machine"))?;
        if !MACHINES.contains(&machine) {
            return Err(format!("{id}: unsupported machine {machine}").into());
        }

        let inputs = recipe
            .get("inputs")
            .and_then(|v| v.as_array())
            .ok_or_else(|| format!("{id}: inputs must be an array"))?;
        let outputs = recipe
            .get("outputs")
            .and_then(|v| v.as_array())
            .ok_or_else(|| format!("{id}: outputs must be an array"))?;
        if inputs.is_empty() || outputs.is_empty() {
            return Err(format!("{id}: inputs and outputs must both be non-empty").into());
        }
        for (field, items) in [("inputs", inputs), ("outputs", outputs)] {
            for item in items {
                let raw = item
                    .as_str()
                    .ok_or_else(|| format!("{id}: {field} entries must be strings"))?;
                let normalized = validate_manifest_item(raw, id, field)?;
                if normalized.starts_with("kubejs:") && !registry.contains(&normalized) {
                    return Err(
                        format!("{id}: {field} references unregistered item {normalized}").into(),
                    );
                }
            }
        }
        if let Some(catalyst) = recipe.get("catalyst") {
            let catalyst = catalyst
                .as_str()
                .ok_or_else(|| format!("{id}: catalyst must be a string"))?;
            let catalyst = validate_manifest_item(catalyst, id, "catalyst")?;
            if catalyst.starts_with("kubejs:") && !registry.contains(&catalyst) {
                return Err(format!("{id}: catalyst {catalyst} is not registered").into());
            }
            if !outputs
                .iter()
                .filter_map(|v| v.as_str())
                .any(|v| normalize_item(v) == catalyst)
            {
                return Err(format!("{id}: catalyst {catalyst} is not returned in outputs").into());
            }
            if !matches!(machine, "mixing" | "compacting" | "sequenced_assembly") {
                return Err(format!(
                    "{id}: manifest_loader.js cannot apply catalysts to {machine} recipes"
                )
                .into());
            }
        }
        if let Some(heated) = recipe.get("heated") {
            let heated = heated
                .as_bool()
                .ok_or_else(|| format!("{id}: heated must be boolean when present"))?;
            if heated && machine != "mixing" {
                return Err(
                    format!("{id}: only mixing recipes may request heated processing").into(),
                );
            }
        }
        let build_schematic = recipe
            .get("build_schematic")
            .and_then(|value| value.as_bool())
            .ok_or_else(|| format!("{id}: build_schematic must be present and boolean"))?;
        let _ = build_schematic;

        if matches!(machine, "cutting" | "splashing" | "smoking" | "pressing") && inputs.len() != 1
        {
            return Err(format!(
                "{id}: {machine} handler accepts exactly one input in manifest_loader.js"
            )
            .into());
        }
        if matches!(machine, "splashing" | "smoking") && outputs.len() != 1 {
            return Err(format!(
                "{id}: {machine} handler accepts exactly one output in manifest_loader.js"
            )
            .into());
        }

        if machine == "sequenced_assembly" {
            let loops = recipe
                .get("loops")
                .and_then(|value| value.as_u64())
                .ok_or_else(|| format!("{id}: sequenced_assembly requires positive loops"))?;
            if loops == 0 {
                return Err(
                    format!("{id}: sequenced_assembly loops must be greater than zero").into(),
                );
            }
            let transitional = recipe
                .get("transitional_item")
                .and_then(|v| v.as_str())
                .ok_or_else(|| format!("{id}: sequenced_assembly requires transitional_item"))?;
            let transitional = validate_manifest_item(transitional, id, "transitional_item")?;
            if transitional.starts_with("kubejs:") && !registry.contains(&transitional) {
                return Err(
                    format!("{id}: transitional item {transitional} is not registered").into(),
                );
            }
            let sequence = recipe
                .get("sequence")
                .and_then(|v| v.as_array())
                .ok_or_else(|| format!("{id}: sequenced_assembly requires sequence array"))?;
            if sequence.is_empty() {
                return Err(format!("{id}: sequence must not be empty").into());
            }
            for (index, step) in sequence.iter().enumerate() {
                let step_machine = step
                    .get("machine")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| format!("{id}: sequence step {index} is missing machine"))?;
                if !SEQUENCE_MACHINES.contains(&step_machine) {
                    return Err(format!(
                        "{id}: unsupported sequence machine {step_machine} at step {index}"
                    )
                    .into());
                }
                let step_inputs =
                    step.get("inputs")
                        .and_then(|v| v.as_array())
                        .ok_or_else(|| {
                            format!("{id}: sequence step {index} inputs must be an array")
                        })?;
                if step_inputs.is_empty() {
                    return Err(format!("{id}: sequence step {index} has no inputs").into());
                }
                if matches!(step_machine, "pressing" | "cutting") && step_inputs.len() != 1 {
                    return Err(format!("{id}: {step_machine} sequence step {index} accepts exactly one input in manifest_loader.js").into());
                }
                for item in step_inputs {
                    let raw = item.as_str().ok_or_else(|| {
                        format!("{id}: sequence step {index} inputs must be strings")
                    })?;
                    let normalized = validate_manifest_item(raw, id, "sequence inputs")?;
                    if normalized.starts_with("kubejs:") && !registry.contains(&normalized) {
                        return Err(format!(
                            "{id}: sequence step {index} references unregistered item {normalized}"
                        )
                        .into());
                    }
                }
            }
            if let Some(catalyst) = recipe.get("catalyst").and_then(|value| value.as_str()) {
                let catalyst_used = sequence.iter().any(|step| {
                    step.get("inputs")
                        .and_then(|value| value.as_array())
                        .into_iter()
                        .flatten()
                        .filter_map(|value| value.as_str())
                        .any(|value| normalize_item(value) == normalize_item(catalyst))
                });
                if !catalyst_used {
                    return Err(format!(
                        "{id}: sequenced catalyst {catalyst} is not used by any sequence step"
                    )
                    .into());
                }
            }
        } else if recipe.get("sequence").is_some() || recipe.get("transitional_item").is_some() {
            return Err(format!(
                "{id}: sequence/transitional_item fields are only valid for sequenced_assembly"
            )
            .into());
        }
    }
    Ok(())
}

fn recipe_by_id<'a>(
    recipes: &'a [serde_json::Value],
    id: &str,
) -> ToolResult<&'a serde_json::Value> {
    recipes
        .iter()
        .find(|recipe| recipe.get("id").and_then(|value| value.as_str()) == Some(id))
        .ok_or_else(|| format!("missing required Chapter 1/3 recipe {id}").into())
}

fn check_chapter_one_processing_contract(repo_root: &Path) -> ToolResult<usize> {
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

fn check_chapter_two_agriculture_contract(repo_root: &Path, markdown: &str) -> ToolResult<usize> {
    const CONTRACT: [(&str, &str, &str, &str, u64); 9] = [
        (
            "@ch2:hamlet_01",
            "F6887C8113A3DE77",
            "Establish the Hamlet farm",
            "minecraft:wheat",
            16,
        ),
        (
            "@ch2:hamlet_02",
            "F6887D8113A3E02A",
            "Build a water wheel",
            "create:water_wheel",
            1,
        ),
        (
            "@ch2:hamlet_03",
            "F6887E8113A3E1DD",
            "Automate wheat harvesting",
            "create:mechanical_harvester",
            1,
        ),
        (
            "@ch2:hamlet_04",
            "F688778113A3D5F8",
            "Mill wheat into flour",
            "create:millstone",
            1,
        ),
        (
            "@ch2:hamlet_14",
            "F68BFD8113A6EF81",
            "Build a second water-wheel supply",
            "create:large_water_wheel",
            1,
        ),
        (
            "@ch2:hamlet_16",
            "F68BFB8113A6EC1B",
            "Mechanize crop-row soil preparation",
            "create:mechanical_plough",
            1,
        ),
        (
            "@ch2:hamlet_19",
            "F68BF88113A6E702",
            "Add the farm clutch",
            "create:clutch",
            1,
        ),
        (
            "@ch2:hamlet_20",
            "F68F678113A9D976",
            "Tune stockpile hysteresis",
            "create:stockpile_switch",
            1,
        ),
        (
            "@ch2:hamlet_21",
            "F68F688113A9DB29",
            "Validate the Hamlet depot",
            "create:display_board",
            1,
        ),
    ];
    let chapter = fs::read_to_string(
        repo_root.join("config/ftbquests/quests/chapters/chapter_2_the_hamlet.snbt"),
    )?;
    let language = fs::read_to_string(repo_root.join("config/ftbquests/quests/lang/en_us.snbt"))?;
    for (slug, id, title, item, count) in CONTRACT {
        let header = format!("### {slug} [standard] {title}");
        let source_section = markdown
            .split(&header)
            .nth(1)
            .ok_or_else(|| format!("Chapter 2 agriculture quest is missing or misnamed: {slug}"))?;
        let expected_task = format!("task: {item} x {count}");
        if !source_section
            .lines()
            .take(4)
            .collect::<Vec<_>>()
            .join("\n")
            .contains(&expected_task)
        {
            return Err(format!("{slug}: canonical task does not require {item} x {count}").into());
        }
        let quest_marker = format!("id: \"{id}\"");
        let quest_id_offset = chapter.find(&quest_marker).ok_or_else(|| {
            format!("generated Chapter 2 quest artifact is missing {slug} ({id})")
        })?;
        let block_start = chapter[..quest_id_offset]
            .rfind("\n  {\n")
            .map(|offset| offset + 1)
            .ok_or_else(|| format!("generated quest {slug} has no top-level block"))?;
        let block_end = chapter[quest_id_offset..]
            .find("\n  }\n")
            .map(|offset| quest_id_offset + offset)
            .ok_or_else(|| format!("generated quest {slug} has no closing block"))?;
        let block = &chapter[block_start..block_end];
        let task_section = block
            .split("    rewards: [")
            .next()
            .ok_or_else(|| format!("generated quest {slug} has no rewards section"))?;
        if !task_section.contains(&format!("id: \"{item}\""))
            || !task_section.contains(&format!("count: {count}L"))
        {
            return Err(format!(
                "generated Chapter 2 quest {slug} does not match its canonical item task"
            )
            .into());
        }
        if !language.contains(&format!("quest.{id}.title: \"{title}\"")) {
            return Err(format!("Chapter 2 localization is missing or stale for {slug}").into());
        }
    }
    Ok(CONTRACT.len())
}

fn check_chapter_four_to_six_key_task_contract(
    repo_root: &Path,
    markdown: &str,
) -> ToolResult<usize> {
    const CONTRACT: [(&str, u8, &str, &str, &str, u64); 24] = [
        (
            "@ch4:factory_07",
            4,
            "763DCA5C18853400",
            "Add a steam engine",
            "create:steam_engine",
            1,
        ),
        (
            "@ch4:factory_12",
            4,
            "763ACD5C18830342",
            "Supply the primary Stockpile Switch",
            "create:stockpile_switch",
            1,
        ),
        (
            "@ch4:factory_13",
            4,
            "763ACE5C188304F5",
            "Supply the power-input Clutch",
            "create:clutch",
            1,
        ),
        (
            "@ch4:factory_14",
            4,
            "763AC75C1882F910",
            "Supply a second Stockpile Switch for 75 percent resume",
            "create:stockpile_switch",
            1,
        ),
        (
            "@ch4:factory_15",
            4,
            "763AC85C1882FAC3",
            "Supply a Display Link for the output monitor",
            "create:display_link",
            1,
        ),
        (
            "@ch4:factory_16",
            4,
            "763AC95C1882FC76",
            "Supply a Display Board for the full-output warning",
            "create:display_board",
            1,
        ),
        (
            "@ch4:factory_18",
            4,
            "763AD35C18830D74",
            "Supply Brass Funnels for the explicit junk allowlist",
            "create:brass_funnel",
            2,
        ),
        (
            "@ch5:railway_03",
            5,
            "7847B3148517FA92",
            "Unlock train controls",
            "create:controls",
            1,
        ),
        (
            "@ch5:railway_04",
            5,
            "7847AE148517F213",
            "Manufacture railway tracks",
            "create:track",
            8,
        ),
        (
            "@ch6:bureaucracy_02",
            6,
            "941C5C4078AA7615",
            "Pack raw iron into freight crates",
            "kubejs:sealed_ore_crate",
            1,
        ),
        (
            "@ch6:bureaucracy_03",
            6,
            "941C5B4078AA7462",
            "Unpack raw iron freight",
            "minecraft:raw_iron",
            64,
        ),
        (
            "@ch6:bureaucracy_04",
            6,
            "941C564078AA6BE3",
            "Pack bread into ration crates",
            "kubejs:sealed_ration_crate",
            1,
        ),
        (
            "@ch6:bureaucracy_05",
            6,
            "941C554078AA6A30",
            "Unpack ration freight",
            "minecraft:bread",
            64,
        ),
        (
            "@ch6:bureaucracy_07",
            6,
            "941C574078AA6D96",
            "Supply paper for the book assembly line",
            "minecraft:paper",
            2,
        ),
        (
            "@ch6:bureaucracy_08",
            6,
            "941C624078AA8047",
            "Press books at scale",
            "minecraft:book",
            2,
        ),
        (
            "@ch6:bureaucracy_09",
            6,
            "941C614078AA7E94",
            "Supply Item Vault modules",
            "create:item_vault",
            8,
        ),
        (
            "@ch6:bureaucracy_10",
            6,
            "9418D44078A75926",
            "Unlock the storage charter",
            "minecraft:paper",
            16,
        ),
        (
            "@ch6:bureaucracy_11",
            6,
            "9418D54078A75AD9",
            "Supply a Precision Mechanism for the optional digital-storage terminal",
            "create:precision_mechanism",
            1,
        ),
        (
            "@ch6:bureaucracy_12",
            6,
            "9418D24078A755C0",
            "Stock the citizen cake buffer",
            "minecraft:cake",
            32,
        ),
        (
            "@ch6:bureaucracy_13",
            6,
            "9418D34078A75773",
            "Stock citizen cake delivery orders",
            "minecraft:cake",
            8,
        ),
        (
            "@ch6:bureaucracy_15",
            6,
            "9418D94078A761A5",
            "Supply the warehouse power-input Clutch",
            "create:clutch",
            1,
        ),
        (
            "@ch6:bureaucracy_16",
            6,
            "9418D64078A75C8C",
            "Supply a Display Link for the warehouse monitor",
            "create:display_link",
            1,
        ),
        (
            "@ch6:bureaucracy_17",
            6,
            "9418D74078A75E3F",
            "Supply the Stockpile Switch for 95 percent stop",
            "create:stockpile_switch",
            1,
        ),
        (
            "@ch6:bureaucracy_18",
            6,
            "9418DC4078A766BE",
            "Supply a second Stockpile Switch for 75 percent restart",
            "create:stockpile_switch",
            1,
        ),
    ];
    let chapter_4 = fs::read_to_string(
        repo_root.join("config/ftbquests/quests/chapters/chapter_4_factory_district.snbt"),
    )?;
    let chapter_5 = fs::read_to_string(
        repo_root.join("config/ftbquests/quests/chapters/chapter_5_railway_boom.snbt"),
    )?;
    let chapter_6 = fs::read_to_string(
        repo_root.join("config/ftbquests/quests/chapters/chapter_6_bureaucracy.snbt"),
    )?;
    let language = fs::read_to_string(repo_root.join("config/ftbquests/quests/lang/en_us.snbt"))?;

    for (slug, chapter_number, id, title, item, count) in CONTRACT {
        let chapter = match chapter_number {
            4 => &chapter_4,
            5 => &chapter_5,
            6 => &chapter_6,
            _ => {
                return Err(
                    format!("unsupported chapter in task contract: {chapter_number}").into(),
                )
            }
        };
        let header_prefix = format!("### {slug} [");
        let header_start = markdown
            .find(&header_prefix)
            .ok_or_else(|| format!("canonical quest is missing: {slug}"))?;
        let header_end = markdown[header_start..]
            .find('\n')
            .map(|offset| header_start + offset)
            .ok_or_else(|| format!("canonical quest header is malformed: {slug}"))?;
        let header = &markdown[header_start..header_end];
        if !header.ends_with(title) {
            return Err(format!("{slug}: expected title '{title}', found '{header}'").into());
        }
        let source_section = markdown[header_end..]
            .split("\n### ")
            .next()
            .unwrap_or_default();
        let expected_task = format!("task: {item} x {count}");
        if !source_section
            .lines()
            .take(4)
            .any(|line| line.trim() == expected_task)
        {
            return Err(format!("{slug}: canonical task does not require {item} x {count}").into());
        }

        let marker = format!("id: \"{id}\"");
        let id_offset = chapter.find(&marker).ok_or_else(|| {
            format!("generated chapter {chapter_number} is missing {slug} ({id})")
        })?;
        let block_start = chapter[..id_offset]
            .rfind("\n  {\n")
            .map(|offset| offset + 1)
            .ok_or_else(|| format!("generated quest {slug} has no top-level block"))?;
        let block_end = chapter[id_offset..]
            .find("\n  }\n")
            .map(|offset| id_offset + offset)
            .ok_or_else(|| format!("generated quest {slug} has no closing block"))?;
        let block = &chapter[block_start..block_end];
        let task_section = block
            .split("    rewards: [")
            .next()
            .ok_or_else(|| format!("generated quest {slug} has no rewards section"))?;
        if !task_section.contains(&format!("id: \"{item}\""))
            || !task_section.contains(&format!("count: {count}L"))
        {
            return Err(format!(
                "generated quest {slug} does not match canonical task {item} x {count}"
            )
            .into());
        }
        if !language.contains(&format!("quest.{id}.title: \"{title}\"")) {
            return Err(format!("quest localization is missing or stale for {slug}").into());
        }
    }

    // The Charter must be obtainable before the Charter-gated Item Vault
    // recipe is needed. The reissue quest is a later recovery path only.
    let charter_marker = "id: \"9418D44078A75926\"";
    let charter_offset = chapter_6
        .find(charter_marker)
        .ok_or("generated Chapter 6 storage-charter quest is missing")?;
    let charter_start = chapter_6[..charter_offset]
        .rfind("\n  {\n")
        .map(|offset| offset + 1)
        .ok_or("storage-charter quest has no top-level block")?;
    let charter_end = chapter_6[charter_offset..]
        .find("\n  }\n")
        .map(|offset| charter_offset + offset)
        .ok_or("storage-charter quest has no closing block")?;
    let charter_block = &chapter_6[charter_start..charter_end];
    if !charter_block.contains("dependencies: [\"941C624078AA8047\"]")
        || !charter_block.contains("item: { count: 1, id: \"kubejs:storage_charter\" }")
    {
        return Err(
            "Chapter 6 storage charter must be rewarded after the book milestone and before Item Vault construction"
                .into(),
        );
    }

    let vault_marker = "id: \"941C614078AA7E94\"";
    let vault_offset = chapter_6
        .find(vault_marker)
        .ok_or("generated Chapter 6 Item Vault quest is missing")?;
    let vault_start = chapter_6[..vault_offset]
        .rfind("\n  {\n")
        .map(|offset| offset + 1)
        .ok_or("Item Vault quest has no top-level block")?;
    let vault_end = chapter_6[vault_offset..]
        .find("\n  }\n")
        .map(|offset| vault_offset + offset)
        .ok_or("Item Vault quest has no closing block")?;
    let vault_block = &chapter_6[vault_start..vault_end];
    if !vault_block.contains("dependencies: [\"9418D44078A75926\"]") {
        return Err("Chapter 6 Item Vault quest must depend on the Charter unlock quest".into());
    }

    for expected in [
        "### @ch6:bureaucracy_09 [standard] Supply Item Vault modules\nrequires: @ch6:bureaucracy_10",
        "### @ch6:bureaucracy_10 [permit] Unlock the storage charter\nrequires: @ch6:bureaucracy_08",
    ] {
        if !markdown.contains(expected) {
            return Err("Canonical Chapter 6 Charter/Item Vault dependencies are stale".into());
        }
    }

    Ok(CONTRACT.len())
}

fn check_chapter_three_minting_contract(repo_root: &Path) -> ToolResult<()> {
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

fn check_late_chapter_processing_contract(repo_root: &Path) -> ToolResult<usize> {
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

fn quest_block<'a>(markdown: &'a str, slug: &str) -> ToolResult<&'a str> {
    markdown
        .split("### @")
        .find(|block| block.starts_with(slug))
        .ok_or_else(|| format!("canonical quests are missing {slug}").into())
}

fn require_quest_lines(slug: &str, block: &str, required: &[&str]) -> ToolResult<()> {
    for line in required {
        if !block.lines().any(|actual| actual.trim() == *line) {
            return Err(format!("{slug}: missing canonical quest line: {line}").into());
        }
    }
    Ok(())
}

fn check_corporate_quest_contract(markdown: &str) -> ToolResult<usize> {
    let rungs = [
        (
            "corp:rung_1_solo_founder",
            &[
                "task: minecraft:bread x 16",
                "reward: minecraft:emerald x 8",
                "reward: minecraft:bread x 16",
            ][..],
        ),
        (
            "corp:rung_2_crew_boss",
            &[
                "requires: @corp:rung_1_solo_founder, @ch2:hamlet_22",
                "task: minecraft:bread x 128",
                "task: minecraft:oak_planks x 64",
                "reward: kubejs:crew_boss_badge x 1",
            ][..],
        ),
        (
            "corp:rung_3_department_manager",
            &[
                "requires: @corp:rung_2_crew_boss, @ch3:town_22",
                "task: kubejs:city_coin x 500",
                "task: minecraft:bread x 256",
                "reward: kubejs:dept_manager_seal x 1",
            ][..],
        ),
        (
            "corp:rung_4_plant_director",
            &[
                "requires: @corp:rung_3_department_manager, @ch4:factory_22",
                "task: create:precision_mechanism x 32",
                "task: create:stockpile_switch x 4",
                "reward: kubejs:plant_director_warrant x 1",
            ][..],
        ),
        (
            "corp:rung_5_regional_governor",
            &[
                "requires: @corp:rung_4_plant_director, @ch5:railway_22",
                "task: kubejs:city_coin x 2500",
                "task: kubejs:sealed_ration_crate x 16",
                "reward: kubejs:regional_governor_commission x 1",
                "command: /ftbchunks admin extra_force_load_chunks @p add 8",
                "elevate_perms: true",
            ][..],
        ),
        (
            "corp:rung_6_vp_council",
            &[
                "requires: @corp:rung_5_regional_governor, @ch7:metropolis_22",
                "task: kubejs:city_coin x 15000",
                "task: kubejs:provincial_tribute x 32",
                "reward: kubejs:vp_council_charter x 1",
            ][..],
        ),
        (
            "corp:rung_7_sovereign_ceo",
            &[
                "requires: @corp:rung_6_vp_council, @ch9:capital_22",
                "task: kubejs:city_coin x 50000",
                "task: kubejs:provincial_tribute x 64",
                "reward: kubejs:sovereign_ceo_decree x 1",
            ][..],
        ),
    ];
    let mut previous_position = 0usize;
    for (slug, required) in rungs {
        let block = quest_block(markdown, slug)?;
        require_quest_lines(slug, block, required)?;
        let position = markdown
            .find(&format!("### @{slug}"))
            .ok_or_else(|| format!("canonical quests are missing {slug}"))?;
        if position < previous_position {
            return Err(
                "Corporate Hierarchy rungs are not ordered from Founder to Sovereign CEO".into(),
            );
        }
        previous_position = position;
    }

    let reissues = [
        ("corp:reissue_crew_boss", "kubejs:crew_boss_badge"),
        (
            "corp:reissue_department_manager",
            "kubejs:dept_manager_seal",
        ),
        (
            "corp:reissue_plant_director",
            "kubejs:plant_director_warrant",
        ),
        (
            "corp:reissue_regional_governor",
            "kubejs:regional_governor_commission",
        ),
        ("corp:reissue_vp_council", "kubejs:vp_council_charter"),
        ("corp:reissue_sovereign_ceo", "kubejs:sovereign_ceo_decree"),
        ("corp:reissue_founder_charter", "kubejs:stamped_charter"),
    ];
    for (slug, credential) in reissues {
        let block = quest_block(markdown, slug)?;
        require_quest_lines(
            slug,
            block,
            &["task: minecraft:paper x 1", "repeatable: true"],
        )?;
        let reward_line = format!("reward: {credential} x 1");
        if !block.lines().any(|line| line.trim() == reward_line) {
            return Err(format!("{slug}: missing canonical quest line: {reward_line}").into());
        }
    }
    Ok(14)
}

fn check_quest_ids(repo_root: &Path) -> ToolResult<usize> {
    let dir = repo_root.join("config/ftbquests/quests/chapters");
    let mut ids = BTreeMap::<String, String>::new();
    for entry in WalkDir::new(dir).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("snbt") {
            continue;
        }
        let source = fs::read_to_string(path)?;
        for line in source.lines() {
            let trimmed = line.trim();
            if let Some(value) = trimmed
                .strip_prefix("id: \"")
                .and_then(|s| s.strip_suffix('"'))
            {
                if value.len() != 16
                    || !value
                        .chars()
                        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase())
                {
                    return Err(format!(
                        "{}: invalid 16-character uppercase hex ID {value}",
                        path.display()
                    )
                    .into());
                }
                let label = format!("{}:{}", path.display(), line.trim());
                if let Some(previous) = ids.insert(value.to_owned(), label.clone()) {
                    return Err(
                        format!("duplicate quest/SNBT ID {value}: {previous} and {label}").into(),
                    );
                }
            }
        }
    }
    Ok(ids.len())
}

fn check_png_textures(repo_root: &Path) -> ToolResult<usize> {
    let mut checked = 0usize;
    for root in [
        repo_root.join("kubejs/assets"),
        repo_root.join("resourcepacks"),
    ] {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
            let path = entry.path();
            if !entry.file_type().is_file()
                || path
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("png"))
                    != Some(true)
            {
                continue;
            }
            let (width, height) = image::image_dimensions(path)?;
            if width > 64 || height > 64 {
                return Err(format!(
                    "{}: texture is {}x{}; maximum is 64x64",
                    path.display(),
                    width,
                    height
                )
                .into());
            }
            checked += 1;
        }
    }
    Ok(checked)
}

fn check_numeric_limits(repo_root: &Path) -> ToolResult<()> {
    for root in [repo_root.join("config"), repo_root.join("schematics")] {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
            let path = entry.path();
            if !entry.file_type().is_file() {
                continue;
            }
            let extension = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if !["json", "snbt", "toml", "md", "txt"].contains(&extension) {
                continue;
            }
            let source = fs::read_to_string(path)?;
            for line in source.lines() {
                for (key, limit) in [("maxBlocksMoved", 256u64), ("maxBogeyCount", 12u64)] {
                    if let Some((_, value)) = line.split_once(key) {
                        let digits = value.trim_start_matches(|c: char| !c.is_ascii_digit());
                        if let Some(number) = digits
                            .split(|c: char| !c.is_ascii_digit())
                            .next()
                            .filter(|s| !s.is_empty())
                        {
                            let parsed = number.parse::<u64>()?;
                            if parsed > limit {
                                return Err(format!(
                                    "{}: {key} value {parsed} exceeds {limit}",
                                    path.display()
                                )
                                .into());
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

#[derive(Debug)]
struct StructureNbtSummary {
    size: [i32; 3],
    palette_entries: usize,
    blocks: usize,
    block_entities: usize,
}

#[allow(dead_code)]
#[derive(Debug)]
enum NbtValue {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<u8>),
    String(String),
    List(u8, Vec<NbtValue>),
    Compound(BTreeMap<String, NbtValue>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

struct NbtReader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> NbtReader<'a> {
    fn take(&mut self, length: usize) -> ToolResult<&'a [u8]> {
        let end = self
            .offset
            .checked_add(length)
            .ok_or("NBT offset overflow")?;
        let value = self
            .bytes
            .get(self.offset..end)
            .ok_or("truncated NBT document")?;
        self.offset = end;
        Ok(value)
    }

    fn read_u8(&mut self) -> ToolResult<u8> {
        Ok(self.take(1)?[0])
    }

    fn read_u16(&mut self) -> ToolResult<u16> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into()?))
    }

    fn read_u32(&mut self) -> ToolResult<u32> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into()?))
    }

    fn read_i32(&mut self) -> ToolResult<i32> {
        Ok(i32::from_be_bytes(self.take(4)?.try_into()?))
    }

    fn read_i64(&mut self) -> ToolResult<i64> {
        Ok(i64::from_be_bytes(self.take(8)?.try_into()?))
    }

    fn read_string(&mut self) -> ToolResult<String> {
        let length = self.read_u16()? as usize;
        Ok(std::str::from_utf8(self.take(length)?)?.to_owned())
    }

    fn read_length(&mut self, element_bytes: usize) -> ToolResult<usize> {
        let length = self.read_i32()?;
        if !(0..=1_000_000).contains(&length) {
            return Err(format!("invalid NBT collection length: {length}").into());
        }
        let length = length as usize;
        let required = length
            .checked_mul(element_bytes)
            .ok_or("NBT collection byte length overflow")?;
        if required > self.bytes.len().saturating_sub(self.offset) {
            return Err("NBT collection length exceeds remaining input".into());
        }
        Ok(length)
    }

    fn read_payload(&mut self, tag_type: u8, depth: usize) -> ToolResult<NbtValue> {
        if depth > 64 {
            return Err("NBT nesting depth exceeds 64".into());
        }
        match tag_type {
            1 => Ok(NbtValue::Byte(self.read_u8()? as i8)),
            2 => Ok(NbtValue::Short(i16::from_be_bytes(
                self.take(2)?.try_into()?,
            ))),
            3 => Ok(NbtValue::Int(self.read_i32()?)),
            4 => Ok(NbtValue::Long(self.read_i64()?)),
            5 => Ok(NbtValue::Float(f32::from_bits(self.read_u32()?))),
            6 => Ok(NbtValue::Double(f64::from_bits(self.read_i64()? as u64))),
            7 => {
                let length = self.read_length(1)?;
                Ok(NbtValue::ByteArray(self.take(length)?.to_vec()))
            }
            8 => Ok(NbtValue::String(self.read_string()?)),
            9 => {
                let element_type = self.read_u8()?;
                let length = self.read_length(1)?;
                if element_type == 0 && length != 0 {
                    return Err("non-empty NBT list cannot contain TAG_End".into());
                }
                let mut values = Vec::with_capacity(length);
                for _ in 0..length {
                    values.push(self.read_payload(element_type, depth + 1)?);
                }
                Ok(NbtValue::List(element_type, values))
            }
            10 => {
                let mut values = BTreeMap::new();
                loop {
                    let child_type = self.read_u8()?;
                    if child_type == 0 {
                        break;
                    }
                    let name = self.read_string()?;
                    let value = self.read_payload(child_type, depth + 1)?;
                    if values.insert(name.clone(), value).is_some() {
                        return Err(format!("duplicate NBT compound key: {name}").into());
                    }
                }
                Ok(NbtValue::Compound(values))
            }
            11 => {
                let length = self.read_length(4)?;
                let mut values = Vec::with_capacity(length);
                for _ in 0..length {
                    values.push(self.read_i32()?);
                }
                Ok(NbtValue::IntArray(values))
            }
            12 => {
                let length = self.read_length(8)?;
                let mut values = Vec::with_capacity(length);
                for _ in 0..length {
                    values.push(self.read_i64()?);
                }
                Ok(NbtValue::LongArray(values))
            }
            _ => Err(format!("unsupported NBT tag type: {tag_type}").into()),
        }
    }
}

fn parse_nbt_document(bytes: &[u8]) -> ToolResult<NbtValue> {
    let mut reader = NbtReader { bytes, offset: 0 };
    let root_type = reader.read_u8()?;
    if root_type != 10 {
        return Err(format!("NBT root must be TAG_Compound, found {root_type}").into());
    }
    let _root_name = reader.read_string()?;
    let root = reader.read_payload(root_type, 0)?;
    if reader.offset != bytes.len() {
        return Err(format!(
            "NBT document has {} trailing byte(s)",
            bytes.len() - reader.offset
        )
        .into());
    }
    Ok(root)
}

fn nbt_compound<'a>(
    value: &'a NbtValue,
    context: &str,
) -> ToolResult<&'a BTreeMap<String, NbtValue>> {
    match value {
        NbtValue::Compound(values) => Ok(values),
        _ => Err(format!("{context} must be a compound").into()),
    }
}

fn validate_structure_nbt(bytes: &[u8]) -> ToolResult<StructureNbtSummary> {
    const MINECRAFT_1_20_1_DATA_VERSION: i32 = 3465;
    const MAX_DECOMPRESSED_BYTES: usize = 16 * 1024 * 1024;
    if bytes.len() > MAX_DECOMPRESSED_BYTES {
        return Err(
            format!("decompressed structure NBT exceeds {MAX_DECOMPRESSED_BYTES} bytes").into(),
        );
    }

    let root = parse_nbt_document(bytes)?;
    let root = nbt_compound(&root, "structure root")?;
    match root.get("DataVersion") {
        Some(NbtValue::Int(version)) if *version == MINECRAFT_1_20_1_DATA_VERSION => {}
        Some(NbtValue::Int(version)) => {
            return Err(format!(
                "structure DataVersion {version} does not match Minecraft 1.20.1 ({MINECRAFT_1_20_1_DATA_VERSION})"
            )
            .into());
        }
        _ => return Err("structure NBT is missing an integer DataVersion".into()),
    }

    let size = match root.get("size") {
        Some(NbtValue::IntArray(values)) if values.len() == 3 => [values[0], values[1], values[2]],
        _ => return Err("structure NBT is missing a three-element size int-array".into()),
    };
    if size[0] <= 0 || size[1] <= 0 || size[2] <= 0 || size[0] > 32 || size[1] > 64 || size[2] > 32
    {
        return Err(format!("structure footprint {size:?} is invalid or exceeds 32x64x32").into());
    }

    let palette = match root.get("palette") {
        Some(NbtValue::List(10, entries)) if !entries.is_empty() => entries,
        _ => return Err("structure NBT requires a non-empty compound palette list".into()),
    };
    for (index, entry) in palette.iter().enumerate() {
        let entry = nbt_compound(entry, "palette entry")?;
        match entry.get("Name") {
            Some(NbtValue::String(name))
                if name.contains(':')
                    && name.split_once(':').is_some_and(|(namespace, path)| {
                        !namespace.is_empty() && !path.is_empty()
                    }) => {}
            _ => {
                return Err(
                    format!("palette entry {index} has no valid namespaced Name string").into(),
                );
            }
        }
        if let Some(properties) = entry.get("Properties") {
            nbt_compound(properties, "palette Properties")?;
        }
    }

    let blocks = match root.get("blocks") {
        Some(NbtValue::List(10, entries)) if !entries.is_empty() => entries,
        _ => return Err("structure NBT requires a non-empty compound blocks list".into()),
    };
    let mut positions = BTreeSet::new();
    let mut block_entities = 0usize;
    for (index, block) in blocks.iter().enumerate() {
        let block = nbt_compound(block, "structure block entry")?;
        let position = match block.get("pos") {
            Some(NbtValue::IntArray(values)) if values.len() == 3 => {
                [values[0], values[1], values[2]]
            }
            _ => {
                return Err(
                    format!("structure block {index} has no three-element pos int-array").into(),
                );
            }
        };
        if position
            .iter()
            .zip(size.iter())
            .any(|(coordinate, limit)| *coordinate < 0 || *coordinate >= *limit)
        {
            return Err(format!(
                "structure block {index} position {position:?} is outside size {size:?}"
            )
            .into());
        }
        if !positions.insert(position) {
            return Err(format!("duplicate structure block position: {position:?}").into());
        }

        match block.get("state") {
            Some(NbtValue::Int(state)) if *state >= 0 && (*state as usize) < palette.len() => {}
            Some(NbtValue::Int(state)) => {
                return Err(format!(
                    "structure block {index} palette state {state} is outside 0..{}",
                    palette.len()
                )
                .into());
            }
            _ => return Err(format!("structure block {index} has no integer state").into()),
        }

        if let Some(block_nbt) = block.get("nbt") {
            nbt_compound(block_nbt, "block entity payload")?;
            block_entities += 1;
        }
    }

    if let Some(entities) = root.get("entities") {
        match entities {
            NbtValue::List(10, values) if values.is_empty() => {}
            NbtValue::List(10, values) => {
                return Err(format!(
                    "structural blueprint contains {} entity payload(s); entities are not permitted",
                    values.len()
                )
                .into());
            }
            _ => return Err("structure entities must be a compound list".into()),
        }
    }

    if let Some(entities) = root.get("block_entities") {
        match entities {
            NbtValue::List(10, values) => block_entities += values.len(),
            _ => return Err("structure block_entities must be a compound list".into()),
        }
    }

    Ok(StructureNbtSummary {
        size,
        palette_entries: palette.len(),
        blocks: blocks.len(),
        block_entities,
    })
}

fn check_schematic_footprints(repo_root: &Path) -> ToolResult<usize> {
    const MAX_DECOMPRESSED_BYTES: u64 = 16 * 1024 * 1024;
    let root = repo_root.join("schematics");
    if !root.exists() {
        return Ok(0);
    }

    let mut checked = 0usize;
    for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if !entry.file_type().is_file() || path.extension().and_then(|s| s.to_str()) != Some("nbt")
        {
            continue;
        }

        let decoder = GzDecoder::new(fs::File::open(path)?);
        let mut decoded = Vec::new();
        decoder
            .take(MAX_DECOMPRESSED_BYTES + 1)
            .read_to_end(&mut decoded)?;
        if decoded.len() as u64 > MAX_DECOMPRESSED_BYTES {
            return Err(format!(
                "{}: decompressed structure NBT exceeds {} MiB",
                path.display(),
                MAX_DECOMPRESSED_BYTES / (1024 * 1024)
            )
            .into());
        }

        let summary = validate_structure_nbt(&decoded)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        println!(
            "[Schematic Audit] {}: {} blocks, {} palette entries, size {:?}, {} block-entity payload(s)",
            path.display(),
            summary.blocks,
            summary.palette_entries,
            summary.size,
            summary.block_entities
        );
        checked += 1;
    }
    Ok(checked)
}

fn quest_ids_from_snbt(source: &str) -> BTreeSet<String> {
    let lines = source.lines().collect::<Vec<_>>();
    let mut ids = BTreeSet::new();
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let Some(id) = trimmed
            .strip_prefix("id: \"")
            .and_then(|value| value.strip_suffix('"'))
        else {
            continue;
        };
        let is_quest = lines
            .iter()
            .skip(index + 1)
            .take(2)
            .any(|next| next.trim_start().starts_with("shape:"));
        if is_quest {
            ids.insert(id.to_owned());
        }
    }
    ids
}

fn check_quest_artifact_coherence(repo_root: &Path, markdown: &str) -> ToolResult<()> {
    const CHAPTER_FILES: [&str; 9] = [
        "chapter_1_the_outpost",
        "chapter_2_the_hamlet",
        "chapter_3_the_town",
        "chapter_4_factory_district",
        "chapter_5_railway_boom",
        "chapter_6_bureaucracy",
        "chapter_7_metropolis",
        "chapter_8_megalopolis",
        "chapter_9_capital",
    ];
    let chapter_dir = repo_root.join("config/ftbquests/quests/chapters");
    let mut current_ids = BTreeSet::new();
    for (index, filename) in CHAPTER_FILES.iter().enumerate() {
        let prefix = format!("### @ch{}:", index + 1);
        let expected = markdown
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .count();
        let source = fs::read_to_string(chapter_dir.join(format!("{filename}.snbt")))?;
        let actual = source
            .lines()
            .filter(|line| line.trim_start().starts_with("shape:"))
            .count();
        if expected != actual {
            return Err(format!(
                "{filename}: generated {actual} quests but canonical Markdown defines {expected}"
            )
            .into());
        }
        if !source.contains("group: \"0000000000000001\"") {
            return Err(
                format!("{filename}: main progression chapter must belong to Group 1").into(),
            );
        }
        current_ids.extend(quest_ids_from_snbt(&source));
    }

    for (filename, prefix, expected_group) in [
        ("governance_shop", "### @gov:", "0000000000000002"),
        ("corporate_hierarchy", "### @corp:", "0000000000000002"),
    ] {
        let expected = markdown
            .lines()
            .filter(|line| line.starts_with(prefix))
            .count();
        let source = fs::read_to_string(chapter_dir.join(format!("{filename}.snbt")))?;
        let actual = source
            .lines()
            .filter(|line| line.trim_start().starts_with("shape:"))
            .count();
        if expected != actual {
            return Err(format!(
                "{filename}: generated {actual} quests but canonical Markdown defines {expected}"
            )
            .into());
        }
        if !source.contains(&format!("group: \"{expected_group}\"")) {
            return Err(format!("{filename}: expected chapter group {expected_group}").into());
        }
        current_ids.extend(quest_ids_from_snbt(&source));
    }

    if current_ids.len() != 227 {
        return Err(format!(
            "generated chapter files contain {} unique quest IDs; expected 227",
            current_ids.len()
        )
        .into());
    }
    let groups = fs::read_to_string(repo_root.join("config/ftbquests/quests/chapter_groups.snbt"))?;
    if !groups.contains("0000000000000001") || !groups.contains("0000000000000002") {
        return Err(
            "chapter_groups.snbt is missing Main Progression or Governance/Corporate Group IDs"
                .into(),
        );
    }

    let language = fs::read_to_string(repo_root.join("config/ftbquests/quests/lang/en_us.snbt"))?;
    let mut title_ids = BTreeSet::new();
    let mut subtitle_ids = BTreeSet::new();
    for line in language.lines() {
        let key = line.trim_start().split(':').next().unwrap_or_default();
        if let Some(id) = key
            .strip_prefix("quest.")
            .and_then(|value| value.strip_suffix(".title"))
        {
            title_ids.insert(id.to_owned());
        }
        if let Some(id) = key
            .strip_prefix("quest.")
            .and_then(|value| value.strip_suffix(".quest_subtitle"))
        {
            subtitle_ids.insert(id.to_owned());
        }
    }
    if title_ids != current_ids {
        return Err(format!("FTB Quests title localization IDs do not match generated quest IDs ({} titles vs {} quests)", title_ids.len(), current_ids.len()).into());
    }
    if !subtitle_ids.is_subset(&current_ids) {
        return Err(
            "FTB Quests localization contains subtitles for retired/nonexistent quest IDs".into(),
        );
    }
    for group_id in ["0000000000000001", "0000000000000002"] {
        if !language.contains(&format!("chapter_group.{group_id}.title:")) {
            return Err(format!(
                "FTB Quests localization is missing chapter group title {group_id}"
            )
            .into());
        }
    }
    Ok(())
}

fn check_custom_item_localization(repo_root: &Path, registry: &BTreeSet<String>) -> ToolResult<()> {
    let language: serde_json::Value = serde_json::from_str(&fs::read_to_string(
        repo_root.join("kubejs/assets/kubejs/lang/en_us.json"),
    )?)?;
    let tooltip = fs::read_to_string(repo_root.join("kubejs/client_scripts/ui_tooltips.js"))?;
    for item in registry {
        let key = format!("item.{}", item.replace(':', "."));
        if language
            .get(&key)
            .and_then(|value| value.as_str())
            .is_none()
        {
            return Err(
                format!("{item}: registered custom item is missing {key} in en_us.json").into(),
            );
        }
        if !tooltip.contains(item) {
            return Err(
                format!("{item}: registered custom item is missing tooltip coverage").into(),
            );
        }
    }
    Ok(())
}

fn check_starting_factory_claim_contract(script: &str) -> ToolResult<()> {
    const ANCHORS: [(&str, i32, i32); 4] = [
        ("bureaucracy_factory_chunk_00_claimed", 8, 8),
        ("bureaucracy_factory_chunk_10_claimed", 24, 8),
        ("bureaucracy_factory_chunk_01_claimed", 8, 24),
        ("bureaucracy_factory_chunk_11_claimed", 24, 24),
    ];

    for (flag, x, z) in ANCHORS {
        let expected = format!("{{ flag: '{flag}', x: {x}, z: {z} }}");
        if !script.contains(&expected) {
            return Err(
                format!("starting 2x2 claim is missing anchor {flag} at ({x}, {z})").into(),
            );
        }
    }

    let claim_command = "ftbchunks admin claim_as ' + username + ' 0 ' + chunk.x + ' ' + chunk.z";
    if script.matches(claim_command).count() != 1 {
        return Err(
            "starting claim must use one radius-0 command over the four explicit X/Z anchors"
                .into(),
        );
    }
    if script.contains("ftbchunks admin claim_as ' + username + ' 32") {
        return Err(
            "starting claim must not use radius 32: FTB Chunks expands that to a 5x5 chunk square"
                .into(),
        );
    }
    if !script.contains("bureaucracy_claim_layout_2x2")
        || !script.contains("bureaucracy_legacy_claim_notice")
        || !script.contains("bureaucracy_legacy_claim_notice', true")
        || !script.contains("will not delete existing claims automatically")
    {
        return Err(
            "starting claim must persist its 2x2 layout and warn without deleting legacy claims"
                .into(),
        );
    }
    Ok(())
}

fn check_permanent_quest_slug_ids(repo_root: &Path, markdown: &str) -> ToolResult<usize> {
    const CHAPTERS: [&str; 9] = [
        "chapter_1_the_outpost",
        "chapter_2_the_hamlet",
        "chapter_3_the_town",
        "chapter_4_factory_district",
        "chapter_5_railway_boom",
        "chapter_6_bureaucracy",
        "chapter_7_metropolis",
        "chapter_8_megalopolis",
        "chapter_9_capital",
    ];

    let mut generated = BTreeMap::<String, String>::new();
    for (index, filename) in CHAPTERS.iter().enumerate() {
        let key = format!("@ch{}:", index + 1);
        generated.insert(
            key,
            fs::read_to_string(
                repo_root.join(format!("config/ftbquests/quests/chapters/{filename}.snbt")),
            )?,
        );
    }
    generated.insert(
        "@gov:".to_owned(),
        fs::read_to_string(
            repo_root.join("config/ftbquests/quests/chapters/governance_shop.snbt"),
        )?,
    );
    generated.insert(
        "@corp:".to_owned(),
        fs::read_to_string(
            repo_root.join("config/ftbquests/quests/chapters/corporate_hierarchy.snbt"),
        )?,
    );
    let language = fs::read_to_string(repo_root.join("config/ftbquests/quests/lang/en_us.snbt"))?;

    let mut checked = 0usize;
    let mut seen_slugs = BTreeSet::new();
    for line in markdown.lines().filter(|line| line.starts_with("### @")) {
        let header = line
            .strip_prefix("### ")
            .ok_or("malformed canonical quest heading")?;
        let slug = header.split_whitespace().next().unwrap_or_default();
        if slug.is_empty() || !seen_slugs.insert(slug.to_owned()) {
            return Err(format!("missing or duplicate permanent quest slug: {slug}").into());
        }

        let generated_file = if slug.starts_with("@gov:") {
            generated.get("@gov:")
        } else if slug.starts_with("@corp:") {
            generated.get("@corp:")
        } else if let Some(rest) = slug.strip_prefix("@ch") {
            let chapter_text = rest.split(':').next().unwrap_or_default();
            let chapter = chapter_text
                .parse::<u8>()
                .map_err(|_| format!("invalid chapter namespace in permanent quest slug {slug}"))?;
            generated.get(&format!("@ch{chapter}:"))
        } else {
            None
        }
        .ok_or_else(|| format!("no generated chapter file for permanent quest slug {slug}"))?;

        let expected_id = format!("{:016X}", crate::quest_compiler::fnv1a64(slug));
        let generated_id = format!("id: \"{expected_id}\"");
        if generated_file.matches(&generated_id).count() != 1 {
            return Err(format!(
                "{slug}: generated quest ID is missing or no longer matches its permanent FNV-1a slug ID {expected_id}"
            )
            .into());
        }
        let language_key = format!("quest.{expected_id}.title:");
        if language.matches(&language_key).count() != 1 {
            return Err(format!(
                "{slug}: localization title is missing or duplicated for permanent ID {expected_id}"
            )
            .into());
        }
        checked += 1;
    }

    if checked != 227 {
        return Err(
            format!("permanent quest ID audit checked {checked} slugs; expected 227").into(),
        );
    }
    Ok(checked)
}

fn check_documentation_coherence(repo_root: &Path) -> ToolResult<()> {
    let readme = fs::read_to_string(repo_root.join("README.md"))?;
    let wip = fs::read_to_string(repo_root.join("WIP.md"))?;
    let sync = fs::read_to_string(repo_root.join("_AI_SYNC.md"))?;
    let rules = fs::read_to_string(repo_root.join("_RULES.md"))?;
    let matrix = fs::read_to_string(repo_root.join("COHESION_MATRIX.md"))?;
    let prompt = fs::read_to_string(repo_root.join("COHESION_PROCESS_PROMPT.md"))?;
    let report = fs::read_to_string(repo_root.join("COHESION_AUDIT_REPORT.md"))?;
    let sync_engine = fs::read_to_string(repo_root.join("tools/sync_pack.ps1"))?;
    let offline_validator = fs::read_to_string(repo_root.join("tools/validator/src/main.rs"))?;
    let starter = fs::read_to_string(repo_root.join("kubejs/server_scripts/auto_setup.js"))?;
    check_starting_factory_claim_contract(&starter)?;
    let manifest: serde_json::Value = serde_json::from_str(&fs::read_to_string(
        repo_root.join("config/bureaucracy/recipes_manifest.json"),
    )?)?;
    let recipe_count = manifest
        .get("recipes")
        .and_then(|v| v.as_array())
        .ok_or("manifest has no recipes array")?
        .len();
    let quests = fs::read_to_string(repo_root.join("config/bureaucracy/Quests.md"))?;
    let quest_count = quests
        .lines()
        .filter(|line| line.starts_with("### @"))
        .count();

    if recipe_count != 65 || !wip.contains("65 manifest entries") || !sync.contains("65-entry") {
        return Err(format!("recipe-count documentation drift: manifest has {recipe_count}; update WIP.md and _AI_SYNC.md").into());
    }
    if quest_count != 227
        || !readme.contains("227 canonical quests")
        || !readme.contains("198 chapter quests")
        || !readme.contains("15 Governance/recovery quests")
        || !readme.contains("14 Corporate Hierarchy quests")
        || !wip.contains("227 canonical quests")
        || !sync.contains("227-quest Markdown source")
    {
        return Err(format!("quest-count documentation drift: canonical source has {quest_count}; update README.md and quest summaries").into());
    }
    if !rules.contains("comment-only immutable reference file `kubejs/server_scripts/00_syntax_reference.js` is exempt") {
        return Err("_RULES.md TODO-marker policy does not match the active-script audit exception".into());
    }
    if !wip.contains(
        "- [x] Enforce a final `// TODO: AI_RESUME` marker on every active gameplay KubeJS script",
    ) {
        return Err("WIP.md does not reflect the active-script TODO-marker audit".into());
    }
    if readme.contains("210-quest") || wip.contains("chapter1_outpost.snbt") {
        return Err(
            "stale quest count or generated SNBT path found in project documentation".into(),
        );
    }
    if readme.contains("3-hour QoL Edicts") || !readme.contains("60-minute timed QoL Edicts") {
        return Err(
            "README.md Edict duration must match the implemented 60-minute timed effects".into(),
        );
    }
    if !readme.contains("COHESION_MATRIX.md")
        || !readme.contains("COHESION_PROCESS_PROMPT.md")
        || !wip.contains("COHESION_AUDIT_REPORT.md")
        || !sync.contains("Historical log note")
        || !matrix.contains("227 canonical entries")
        || !matrix.contains("65 entries")
        || !prompt.contains("Mandatory source-of-truth hierarchy")
        || !report.contains("Remaining runtime acceptance")
    {
        return Err(
            "cohesion prompt, matrix, report, and current documentation links are incomplete"
                .into(),
        );
    }
    if !sync_engine.contains("Global entity/item sweeper script(s) are forbidden")
        || !sync_engine.contains("LevelEvents|PlayerEvents|ServerEvents")
        || !offline_validator.contains(r#"Some("entity_sweeper.js")"#)
        || !offline_validator.contains("LevelEvents.tick")
        || !offline_validator.contains("PlayerEvents.tick")
        || !offline_validator.contains("ServerEvents.tick")
        || !readme.contains("adds no NPCs or pathfinding entities")
        || !matrix.contains("no custom pathfinding NPCs")
        || !offline_validator.contains("PathNavigation")
        || !offline_validator.contains("PathfinderMob")
        || !offline_validator.contains("MoveControl")
        || !offline_validator.contains("navigation.moveTo")
    {
        return Err("cross-tool policy must enforce no sweepers, no gameplay tick polling, and no custom pathfinding NPCs".into());
    }

    let starter_items = [
        ("Item.of('ftbquests:book')", "1 FTB Quests book"),
        ("Item.of('create:wrench')", "1 Create Wrench"),
        ("Item.of('minecraft:emerald', 2)", "2 Emeralds"),
        ("Item.of('minecraft:bread', 16)", "16 Bread"),
    ];
    for (grant, label) in starter_items {
        if !starter.contains(grant) || !readme.contains(label) {
            return Err(format!(
                "starter-kit documentation drift: {label} ({grant}) is not reflected in README.md"
            )
            .into());
        }
    }
    if readme.contains("Foreman's Clipboard") || readme.contains("Worker Spawn Egg") {
        return Err(
            "README.md describes starter items that are not granted by auto_setup.js".into(),
        );
    }
    if readme.contains("Plant Director/Regional Governor provincial imports")
        || !readme.contains("Regional Governor provincial imports")
        || !readme.contains("Plant Director authority is represented by its separate Precision Mechanism and Smart Halt quest gate")
    {
        return Err("README.md management authority does not match the Regional Governor recipe catalyst and separate Plant Director milestone".into());
    }
    if !readme.contains("fresh-world delivery, repeat-login idempotency, and inventory-full handling still require Forge runtime validation")
        || !readme.contains("Verify this behavior in the exact installed mod build; do not reimplement it in KubeJS")
        || !readme.contains("exact command semantics and resulting 2x2 footprint still require in-game verification")
        || !readme.contains("full digital-storage integration remains unfinished")
        || !readme.contains("working block-entity filters and redstone wiring still require in-game setup and validation")
    {
        return Err("README.md must preserve explicit runtime-pending caveats for starter kit, Villager Workers, FTB Chunks, storage and Smart Halt".into());
    }
    Ok(())
}

pub fn run(repo_root: &Path) -> ToolResult<()> {
    let startup = fs::read_to_string(repo_root.join("kubejs/startup_scripts/01_custom_items.js"))?;
    let registry = registered_items(&startup);
    let markdown = fs::read_to_string(repo_root.join("config/bureaucracy/Quests.md"))?;
    check_recovery_quests(&markdown)?;
    check_corporate_quest_contract(&markdown)?;
    check_manifest(repo_root, &registry)?;
    let chapter_one_recipes = check_chapter_one_processing_contract(repo_root)?;
    let chapter_two_agriculture = check_chapter_two_agriculture_contract(repo_root, &markdown)?;
    let chapter_four_to_six_tasks =
        check_chapter_four_to_six_key_task_contract(repo_root, &markdown)?;
    check_chapter_three_minting_contract(repo_root)?;
    let late_chapter_recipes = check_late_chapter_processing_contract(repo_root)?;
    check_quest_artifact_coherence(repo_root, &markdown)?;
    check_custom_item_localization(repo_root, &registry)?;
    check_permanent_quest_slug_ids(repo_root, &markdown)?;
    let auto_setup = fs::read_to_string(repo_root.join("kubejs/server_scripts/auto_setup.js"))?;
    check_starter_kit_migration_contract(&auto_setup)?;
    check_documentation_coherence(repo_root)?;

    for relative in [
        "config/bureaucracy/Quests.md",
        "kubejs/client_scripts/ui_tooltips.js",
        "kubejs/server_scripts/dev_benchmark.js",
    ] {
        let source = fs::read_to_string(repo_root.join(relative))?;
        for item in item_tokens(&source) {
            if !registry.contains(&item) {
                return Err(format!(
                    "{relative}: {item} is referenced but not registered in 01_custom_items.js"
                )
                .into());
            }
        }
    }

    scan_scripts(repo_root, &registry)?;
    let ids = check_quest_ids(repo_root)?;
    let textures = check_png_textures(repo_root)?;
    let schematics = check_schematic_footprints(repo_root)?;
    check_numeric_limits(repo_root)?;
    println!("[Static Audit] PASS: {} registered custom items, all 13 catalyst recovery paths, manifest catalysts returned, {} Chapter 1 recipes, {} Chapter 2 agriculture quest artifacts, {} Chapter 4–6 milestone quest artifacts, Chapter 3 minting/catalyst contract, {} late-chapter/management recipe contracts, 14 Corporate Hierarchy rung/reissue contracts, {} unique SNBT IDs, {} PNG textures <=64x64, {} schematic footprints <=32x32, maxBlocksMoved/maxBogeyCount limits, banned API scan clean.", registry.len(), chapter_one_recipes, chapter_two_agriculture, chapter_four_to_six_tasks, late_chapter_recipes, ids, textures, schematics);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        check_chapter_four_to_six_key_task_contract, check_chapter_two_agriculture_contract,
        check_corporate_quest_contract, check_late_chapter_processing_contract,
        check_permanent_quest_slug_ids, check_starter_kit_migration_contract,
        check_starting_factory_claim_contract, is_repository_script, validate_structure_nbt,
    };
    use std::path::Path;

    fn repo_root() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|path| path.parent())
            .expect("Meta-Chain must be nested under tools/")
    }

    fn canonical_quests() -> &'static str {
        include_str!("../../../config/bureaucracy/Quests.md")
    }

    #[test]
    fn script_owner_exemptions_use_platform_path_semantics() {
        let root = Path::new("repo-root");
        let loader = root.join("kubejs/server_scripts/manifest_loader.js");
        let syntax = root.join("kubejs/server_scripts/00_syntax_reference.js");
        assert!(is_repository_script(
            root,
            &loader,
            "kubejs/server_scripts/manifest_loader.js"
        ));
        assert!(is_repository_script(
            root,
            &syntax,
            "kubejs/server_scripts/00_syntax_reference.js"
        ));
        assert!(!is_repository_script(
            root,
            &loader,
            "kubejs/server_scripts/00_syntax_reference.js"
        ));
    }

    #[test]
    fn starter_kit_migration_preserves_legacy_completion_state() {
        let script = include_str!("../../../kubejs/server_scripts/auto_setup.js");
        assert!(check_starter_kit_migration_contract(script).is_ok());
        let changed = script.replace(
            "if (!data.getBoolean('bureaucracy_starter_given') && data.getBoolean('bureaucracy_started'))",
            "if (false)",
        );
        assert!(check_starter_kit_migration_contract(&changed).is_err());
    }

    #[test]
    fn starting_factory_claim_has_exactly_four_one_chunk_anchors() {
        let script = include_str!("../../../kubejs/server_scripts/auto_setup.js");
        assert!(check_starting_factory_claim_contract(script).is_ok());
    }

    #[test]
    fn starting_factory_claim_rejects_the_old_25_chunk_radius() {
        let script = include_str!("../../../kubejs/server_scripts/auto_setup.js");
        let old_radius = script.replace(
            "ftbchunks admin claim_as ' + username + ' 0 ' + chunk.x + ' ' + chunk.z",
            "ftbchunks admin claim_as ' + username + ' 32",
        );
        assert!(check_starting_factory_claim_contract(&old_radius).is_err());
    }

    fn push_nbt_string(output: &mut Vec<u8>, value: &str) {
        output.extend_from_slice(&(value.len() as u16).to_be_bytes());
        output.extend_from_slice(value.as_bytes());
    }

    fn push_nbt_int_array(output: &mut Vec<u8>, name: &str, values: &[i32]) {
        output.push(11);
        push_nbt_string(output, name);
        output.extend_from_slice(&(values.len() as i32).to_be_bytes());
        for value in values {
            output.extend_from_slice(&value.to_be_bytes());
        }
    }

    fn structure_nbt_fixture(
        size: [i32; 3],
        blocks: &[([i32; 3], i32)],
        data_version: i32,
        entity_count: usize,
    ) -> Vec<u8> {
        let mut output = vec![10];
        push_nbt_string(&mut output, "");

        output.push(3);
        push_nbt_string(&mut output, "DataVersion");
        output.extend_from_slice(&data_version.to_be_bytes());

        push_nbt_int_array(&mut output, "size", &size);

        output.push(9);
        push_nbt_string(&mut output, "palette");
        output.push(10);
        output.extend_from_slice(&1i32.to_be_bytes());
        output.push(8);
        push_nbt_string(&mut output, "Name");
        push_nbt_string(&mut output, "minecraft:polished_andesite");
        output.push(0);

        output.push(9);
        push_nbt_string(&mut output, "blocks");
        output.push(10);
        output.extend_from_slice(&(blocks.len() as i32).to_be_bytes());
        for (position, state) in blocks {
            push_nbt_int_array(&mut output, "pos", position);
            output.push(3);
            push_nbt_string(&mut output, "state");
            output.extend_from_slice(&state.to_be_bytes());
            output.push(0);
        }

        output.push(9);
        push_nbt_string(&mut output, "entities");
        output.push(10);
        output.extend_from_slice(&(entity_count as i32).to_be_bytes());
        output.extend(std::iter::repeat_n(0, entity_count));

        output.push(0);
        output
    }

    #[test]
    fn structure_nbt_audit_checks_palette_and_block_positions() {
        let bytes = structure_nbt_fixture([2, 2, 2], &[([0, 0, 0], 0), ([1, 1, 1], 0)], 3465, 0);
        let summary = validate_structure_nbt(&bytes).unwrap();
        assert_eq!(summary.size, [2, 2, 2]);
        assert_eq!(summary.palette_entries, 1);
        assert_eq!(summary.blocks, 2);
        assert_eq!(summary.block_entities, 0);
    }

    #[test]
    fn structure_nbt_rejects_duplicate_positions() {
        let bytes = structure_nbt_fixture([2, 2, 2], &[([1, 0, 0], 0), ([1, 0, 0], 0)], 3465, 0);
        assert!(validate_structure_nbt(&bytes).is_err());
    }

    #[test]
    fn structure_nbt_rejects_out_of_bounds_positions() {
        let bytes = structure_nbt_fixture([2, 2, 2], &[([2, 0, 0], 0)], 3465, 0);
        assert!(validate_structure_nbt(&bytes).is_err());
    }

    #[test]
    fn structure_nbt_rejects_invalid_palette_indices() {
        let bytes = structure_nbt_fixture([2, 2, 2], &[([0, 0, 0], 1)], 3465, 0);
        assert!(validate_structure_nbt(&bytes).is_err());
    }

    #[test]
    fn structure_nbt_rejects_wrong_minecraft_data_version() {
        let bytes = structure_nbt_fixture([2, 2, 2], &[([0, 0, 0], 0)], 3700, 0);
        assert!(validate_structure_nbt(&bytes).is_err());
    }

    #[test]
    fn structure_nbt_rejects_embedded_entities() {
        let bytes = structure_nbt_fixture([2, 2, 2], &[([0, 0, 0], 0)], 3465, 1);
        assert!(validate_structure_nbt(&bytes).is_err());
    }

    #[test]
    fn all_227_permanent_quest_slugs_match_generated_fnv_ids_and_titles() {
        assert_eq!(
            check_permanent_quest_slug_ids(repo_root(), canonical_quests()).unwrap(),
            227
        );
    }

    #[test]
    fn permanent_quest_slug_change_is_rejected_without_a_migration() {
        let changed = canonical_quests().replacen("@ch2:hamlet_02", "@ch2:hamlet_02_renamed", 1);
        assert!(check_permanent_quest_slug_ids(repo_root(), &changed).is_err());
    }

    #[test]
    fn chapters_four_to_six_key_tasks_match_generated_quests_and_localization() {
        assert_eq!(
            check_chapter_four_to_six_key_task_contract(repo_root(), canonical_quests()).unwrap(),
            24
        );
    }

    #[test]
    fn chapter_two_agriculture_tasks_match_generated_quests_and_localization() {
        assert_eq!(
            check_chapter_two_agriculture_contract(repo_root(), canonical_quests()).unwrap(),
            9
        );
    }

    #[test]
    fn all_eighteen_late_chapter_and_management_recipe_contracts_match() {
        assert_eq!(
            check_late_chapter_processing_contract(repo_root()).unwrap(),
            18
        );
    }

    #[test]
    fn all_fourteen_corporate_rung_and_reissue_contracts_match() {
        assert_eq!(
            check_corporate_quest_contract(canonical_quests()).unwrap(),
            14
        );
    }

    #[test]
    fn corporate_audit_rejects_a_stale_city_coin_cost() {
        let changed = canonical_quests().replace(
            "task: kubejs:city_coin x 500",
            "task: kubejs:city_coin x 501",
        );
        assert!(check_corporate_quest_contract(&changed).is_err());
    }

    #[test]
    fn corporate_audit_rejects_a_missing_promotion_prerequisite() {
        let changed = canonical_quests().replace(
            "requires: @corp:rung_2_crew_boss, @ch3:town_22",
            "requires: @corp:rung_2_crew_boss",
        );
        assert!(check_corporate_quest_contract(&changed).is_err());
    }

    #[test]
    fn corporate_audit_rejects_a_missing_promotion_credential() {
        let changed = canonical_quests().replace(
            "reward: kubejs:plant_director_warrant x 1",
            "reward: kubejs:brass_permit x 1",
        );
        assert!(check_corporate_quest_contract(&changed).is_err());
    }

    #[test]
    fn corporate_audit_rejects_an_unprivileged_governor_command() {
        let changed = canonical_quests().replace("elevate_perms: true", "elevate_perms: false");
        assert!(check_corporate_quest_contract(&changed).is_err());
    }

    #[test]
    fn corporate_audit_rejects_nonrepeatable_promotion_reissues() {
        let changed = canonical_quests().replace(
            "reward: kubejs:crew_boss_badge x 1\nrepeatable: true",
            "reward: kubejs:crew_boss_badge x 1",
        );
        assert!(check_corporate_quest_contract(&changed).is_err());
    }

    #[test]
    fn corporate_audit_rejects_a_reissue_without_paper_payment() {
        let changed = canonical_quests().replace(
            "task: minecraft:paper x 1\nreward: kubejs:regional_governor_commission x 1",
            "task: minecraft:dirt x 1\nreward: kubejs:regional_governor_commission x 1",
        );
        assert!(check_corporate_quest_contract(&changed).is_err());
    }
}
