mod assets;
mod docs;
mod items;
mod quest_contracts;
mod quests;
mod recipe_contracts;
mod recipe_manifest;
mod schematics;
mod scripts;

use std::error::Error;
use std::fs;
use std::path::Path;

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

pub fn run(repo_root: &Path) -> ToolResult<()> {
    let startup = fs::read_to_string(repo_root.join("kubejs/startup_scripts/01_custom_items.js"))?;
    let registry = items::registered_items(&startup);
    let markdown = fs::read_to_string(repo_root.join("config/bureaucracy/Quests.md"))?;
    quests::check_recovery_quests(&markdown)?;
    quest_contracts::check_corporate_quest_contract(&markdown)?;
    recipe_manifest::check_manifest(repo_root, &registry)?;
    let chapter_one_recipes = recipe_contracts::check_chapter_one_processing_contract(repo_root)?;
    let chapter_two_agriculture =
        quest_contracts::check_chapter_two_agriculture_contract(repo_root, &markdown)?;
    let chapter_four_to_six_tasks =
        quest_contracts::check_chapter_four_to_six_key_task_contract(repo_root, &markdown)?;
    recipe_contracts::check_chapter_three_minting_contract(repo_root)?;
    let late_chapter_recipes =
        recipe_contracts::check_late_chapter_processing_contract(repo_root)?;
    quests::check_quest_artifact_coherence(repo_root, &markdown)?;
    items::check_custom_item_localization(repo_root, &registry)?;
    quests::check_permanent_quest_slug_ids(repo_root, &markdown)?;
    let auto_setup = fs::read_to_string(repo_root.join("kubejs/server_scripts/auto_setup.js"))?;
    scripts::check_starter_kit_migration_contract(&auto_setup)?;
    docs::check_documentation_coherence(repo_root)?;

    for relative in [
        "config/bureaucracy/Quests.md",
        "kubejs/client_scripts/ui_tooltips.js",
        "kubejs/server_scripts/dev_benchmark.js",
    ] {
        let source = fs::read_to_string(repo_root.join(relative))?;
        for item in items::item_tokens(&source) {
            if !registry.contains(&item) {
                return Err(format!(
                    "{relative}: {item} is referenced but not registered in 01_custom_items.js"
                )
                .into());
            }
        }
    }

    scripts::scan_scripts(repo_root, &registry)?;
    let ids = quests::check_quest_ids(repo_root)?;
    let textures = assets::check_png_textures(repo_root)?;
    let schematics = schematics::check_schematic_footprints(repo_root)?;
    assets::check_numeric_limits(repo_root)?;
    println!("[Static Audit] PASS: {} registered custom items, all 13 catalyst recovery paths, manifest catalysts returned, {} Chapter 1 recipes, {} Chapter 2 agriculture quest artifacts, {} Chapter 4–6 milestone quest artifacts, Chapter 3 minting/catalyst contract, {} late-chapter/management recipe contracts, 14 Corporate Hierarchy rung/reissue contracts, {} unique SNBT IDs, {} PNG textures <=64x64, {} schematic footprints <=32x32, maxBlocksMoved/maxBogeyCount limits, banned API scan clean.", registry.len(), chapter_one_recipes, chapter_two_agriculture, chapter_four_to_six_tasks, late_chapter_recipes, ids, textures, schematics);
    Ok(())
}

#[cfg(test)]
mod test_support {
    use std::path::{Path, PathBuf};

    pub(super) fn repo_root() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|path| path.parent())
            .expect("Meta-Chain must be nested under tools/")
    }

    pub(super) fn canonical_quests() -> &'static str {
        include_str!("../../../../config/bureaucracy/Quests.md")
    }

    pub(super) fn temp_dir(prefix: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("{prefix}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("temp directory should be created");
        path
    }
}
