use super::quests::{quest_block, require_quest_lines};
use super::ToolResult;
use std::fs;
use std::path::Path;

pub(super) fn check_chapter_two_agriculture_contract(
    repo_root: &Path,
    markdown: &str,
) -> ToolResult<usize> {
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

pub(super) fn check_chapter_four_to_six_key_task_contract(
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

pub(super) fn check_corporate_quest_contract(markdown: &str) -> ToolResult<usize> {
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

#[cfg(test)]
mod tests {
    use super::{
        check_chapter_four_to_six_key_task_contract, check_chapter_two_agriculture_contract,
        check_corporate_quest_contract,
    };
    use crate::audit::test_support::{canonical_quests, repo_root};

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
