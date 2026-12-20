use super::scripts::check_starting_factory_claim_contract;
use super::ToolResult;
use std::fs;
use std::path::Path;

pub(super) fn check_documentation_coherence(repo_root: &Path) -> ToolResult<()> {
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

#[cfg(test)]
mod tests {
    use super::check_documentation_coherence;
    use crate::audit::test_support::repo_root;

    #[test]
    fn documentation_coherence_passes_on_repository_root() {
        assert!(check_documentation_coherence(repo_root()).is_ok());
    }
}
