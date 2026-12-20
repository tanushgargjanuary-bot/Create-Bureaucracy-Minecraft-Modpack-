use super::{ToolResult, CATALYSTS};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

pub(super) fn check_recovery_quests(markdown: &str) -> ToolResult<()> {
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

pub(super) fn quest_block<'a>(markdown: &'a str, slug: &str) -> ToolResult<&'a str> {
    markdown
        .split("### @")
        .find(|block| block.starts_with(slug))
        .ok_or_else(|| format!("canonical quests are missing {slug}").into())
}

pub(super) fn require_quest_lines(slug: &str, block: &str, required: &[&str]) -> ToolResult<()> {
    for line in required {
        if !block.lines().any(|actual| actual.trim() == *line) {
            return Err(format!("{slug}: missing canonical quest line: {line}").into());
        }
    }
    Ok(())
}

pub(super) fn check_quest_ids(repo_root: &Path) -> ToolResult<usize> {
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

pub(super) fn quest_ids_from_snbt(source: &str) -> BTreeSet<String> {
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

pub(super) fn check_quest_artifact_coherence(repo_root: &Path, markdown: &str) -> ToolResult<()> {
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

pub(super) fn check_permanent_quest_slug_ids(
    repo_root: &Path,
    markdown: &str,
) -> ToolResult<usize> {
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

#[cfg(test)]
mod tests {
    use super::{
        check_permanent_quest_slug_ids, check_quest_artifact_coherence, check_quest_ids,
        check_recovery_quests, quest_ids_from_snbt,
    };
    use crate::audit::test_support::{canonical_quests, repo_root, temp_dir};
    use std::collections::BTreeSet;
    use std::fs;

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
    fn quest_artifact_coherence_passes_on_repository_root() {
        assert!(check_quest_artifact_coherence(repo_root(), canonical_quests()).is_ok());
    }

    #[test]
    fn recovery_quests_reject_missing_paper_task_or_non_repeatable() {
        assert!(check_recovery_quests(canonical_quests()).is_ok());
        let missing_paper = canonical_quests().replace(
            "task: minecraft:paper x 1\nreward: kubejs:stamped_charter x 1",
            "task: minecraft:stone x 1\nreward: kubejs:stamped_charter x 1",
        );
        assert!(check_recovery_quests(&missing_paper).is_err());
    }

    #[test]
    fn quest_ids_from_snbt_filters_to_entries_followed_by_shape() {
        let snbt = r#"
  {
    id: "0123456789ABCDEF"
    shape: "square"
  }
  {
    id: "FEDCBA9876543210"
    type: "item"
  }
"#;
        assert_eq!(
            quest_ids_from_snbt(snbt),
            BTreeSet::from(["0123456789ABCDEF".to_owned()])
        );
    }

    #[test]
    fn check_quest_ids_rejects_lowercase_short_and_duplicate_ids() {
        let root = temp_dir("bureaucracy_quest_ids_test");
        let chapters = root.join("config/ftbquests/quests/chapters");
        fs::create_dir_all(&chapters).unwrap();

        fs::write(
            chapters.join("ok.snbt"),
            "  id: \"0123456789ABCDEF\"\n  id: \"FEDCBA9876543210\"\n",
        )
        .unwrap();
        assert_eq!(check_quest_ids(&root).unwrap(), 2);

        fs::write(chapters.join("lower.snbt"), "  id: \"0123456789abcdef\"\n").unwrap();
        assert!(check_quest_ids(&root).is_err());
        fs::remove_file(chapters.join("lower.snbt")).unwrap();

        fs::write(chapters.join("short.snbt"), "  id: \"012345\"\n").unwrap();
        assert!(check_quest_ids(&root).is_err());
        fs::remove_file(chapters.join("short.snbt")).unwrap();

        fs::write(
            chapters.join("dup.snbt"),
            "  id: \"0123456789ABCDEF\"\n",
        )
        .unwrap();
        assert!(check_quest_ids(&root).is_err());

        let _ = fs::remove_dir_all(root);
    }
}
