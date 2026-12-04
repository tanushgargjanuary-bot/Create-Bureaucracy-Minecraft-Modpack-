use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::error::Error;
use std::fs;
use std::path::Path;

type ToolResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Clone, Debug)]
struct Quest {
    slug: String,
    chapter: usize,
    kind: String,
    title: String,
    requires: Vec<String>,
    tasks: Vec<(String, u64)>,
    rewards: Vec<(String, u64)>,
    command: Option<String>,
    command_seen: bool,
    elevate_perms: bool,
    elevate_perms_seen: bool,
    repeatable: bool,
    repeatable_seen: bool,
    requires_seen: bool,
    id: u64,
    depth: usize,
    x: f64,
    y: f64,
}

const CHAPTERS: [(&str, &str, &str); 9] = [
    (
        "chapter_1_the_outpost",
        "1000000000000000",
        "create:hand_crank",
    ),
    (
        "chapter_2_the_hamlet",
        "2000000000000000",
        "create:water_wheel",
    ),
    ("chapter_3_the_town", "3000000000000000", "kubejs:city_coin"),
    (
        "chapter_4_factory_district",
        "4000000000000000",
        "create:steam_engine",
    ),
    ("chapter_5_railway_boom", "5000000000000000", "create:track"),
    (
        "chapter_6_bureaucracy",
        "6000000000000000",
        "create:item_vault",
    ),
    (
        "chapter_7_metropolis",
        "7000000000000000",
        "create:track_signal",
    ),
    (
        "chapter_8_megalopolis",
        "8000000000000000",
        "kubejs:solid_fuel_pallet",
    ),
    (
        "chapter_9_capital",
        "9000000000000000",
        "kubejs:capital_monument_core",
    ),
];

pub(crate) fn fnv1a64(value: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in value.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn snbt_quote(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

fn parse_item_count(value: &str, line: usize) -> ToolResult<(String, u64)> {
    let (item, count) = value
        .split_once(" x ")
        .ok_or_else(|| format!("line {line}: expected 'namespace:item x count'"))?;
    let item = item.trim();
    if !(item.starts_with("minecraft:")
        || item.starts_with("create:")
        || item.starts_with("kubejs:"))
    {
        return Err(format!("line {line}: invalid item namespace prefix in '{item}'").into());
    }
    if item.len() <= item.find(':').unwrap_or(0) + 1 || item.chars().any(char::is_whitespace) {
        return Err(format!("line {line}: malformed item ID '{item}'").into());
    }
    let count = count.trim().parse::<u64>()?;
    if count == 0 {
        return Err(format!("line {line}: item count must be positive").into());
    }
    Ok((item.to_owned(), count))
}

fn parse_outline(source: &str) -> ToolResult<Vec<Quest>> {
    let mut quests = Vec::<Quest>::new();
    let mut current: Option<Quest> = None;
    let mut current_line = 0usize;
    let flush = |current: &mut Option<Quest>, quests: &mut Vec<Quest>| -> ToolResult<()> {
        if let Some(quest) = current.take() {
            if quest.tasks.is_empty() || quest.rewards.is_empty() {
                return Err(format!("{} is missing task or reward", quest.slug).into());
            }
            if quest.elevate_perms && quest.command.is_none() {
                return Err(format!(
                    "{} enables elevated permissions without a command reward",
                    quest.slug
                )
                .into());
            }
            quests.push(quest);
        }
        Ok(())
    };
    for (index, raw) in source.lines().enumerate() {
        let line_no = index + 1;
        let line = raw.trim();
        if line.starts_with("### @") {
            flush(&mut current, &mut quests)?;
            let rest = &line[4..];
            let close = rest
                .find(']')
                .ok_or_else(|| format!("line {line_no}: quest header missing [kind]"))?;
            let open = rest
                .find('[')
                .ok_or_else(|| format!("line {line_no}: quest header missing [kind]"))?;
            let slug = rest[..open].trim().to_owned();
            let (namespace, local) = slug
                .strip_prefix('@')
                .and_then(|value| value.split_once(':'))
                .ok_or_else(|| format!("line {line_no}: malformed permanent slug '{slug}'"))?;
            let local_valid = !local.is_empty()
                && local.chars().all(|character| {
                    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
                });
            let chapter = match namespace {
                "gov" if local_valid => 10,
                "corp" if local_valid => 11,
                value
                    if value.len() == 3
                        && value.starts_with("ch")
                        && matches!(value.as_bytes()[2], b'1'..=b'9')
                        && local_valid =>
                {
                    usize::from(value.as_bytes()[2] - b'0')
                }
                _ => {
                    return Err(format!("line {line_no}: malformed permanent slug '{slug}'").into())
                }
            };
            let kind = rest[open + 1..close].trim().to_lowercase();
            if !["gate", "permit", "standard"].contains(&kind.as_str()) {
                return Err(format!("line {line_no}: unknown quest kind '{kind}'").into());
            }
            let title = rest[close + 1..].trim().to_owned();
            if title.is_empty() || title.chars().any(char::is_control) {
                return Err(format!(
                    "line {line_no}: quest title is empty or contains control characters"
                )
                .into());
            }
            current_line = line_no;
            current = Some(Quest {
                slug,
                chapter,
                kind,
                title,
                requires: Vec::new(),
                tasks: Vec::new(),
                rewards: Vec::new(),
                command: None,
                command_seen: false,
                elevate_perms: false,
                elevate_perms_seen: false,
                repeatable: false,
                repeatable_seen: false,
                requires_seen: false,
                id: 0,
                depth: 0,
                x: 0.0,
                y: 0.0,
            });
        } else if let Some(quest) = current.as_mut() {
            if let Some(value) = line.strip_prefix("requires:") {
                if quest.requires_seen {
                    return Err(format!("line {line_no}: {} repeats requires:", quest.slug).into());
                }
                quest.requires_seen = true;
                let dependencies = value.split(',').map(str::trim).collect::<Vec<_>>();
                if dependencies.is_empty()
                    || dependencies.iter().any(|dependency| dependency.is_empty())
                {
                    return Err(
                        format!("line {line_no}: {} has an empty dependency", quest.slug).into(),
                    );
                }
                let mut unique = BTreeSet::new();
                for dependency in dependencies {
                    if !unique.insert(dependency.to_owned()) {
                        return Err(format!(
                            "line {line_no}: {} repeats dependency {dependency}",
                            quest.slug
                        )
                        .into());
                    }
                    quest.requires.push(dependency.to_owned());
                }
            } else if let Some(value) = line.strip_prefix("task:") {
                let (item, count) = parse_item_count(value.trim(), line_no)?;
                quest.tasks.push((item, count));
            } else if let Some(value) = line.strip_prefix("reward:") {
                let (item, count) = parse_item_count(value.trim(), line_no)?;
                quest.rewards.push((item, count));
            } else if let Some(value) = line.strip_prefix("command:") {
                if quest.command_seen {
                    return Err(format!("line {line_no}: {} repeats command:", quest.slug).into());
                }
                quest.command_seen = true;
                let command = value.trim();
                if command.is_empty()
                    || !command.starts_with('/')
                    || command.chars().any(char::is_control)
                {
                    return Err(format!(
                        "line {line_no}: {} has an empty, malformed, or non-slash command reward",
                        quest.slug
                    )
                    .into());
                }
                quest.command = Some(command.to_owned());
            } else if let Some(value) = line.strip_prefix("elevate_perms:") {
                if quest.elevate_perms_seen {
                    return Err(
                        format!("line {line_no}: {} repeats elevate_perms:", quest.slug).into(),
                    );
                }
                quest.elevate_perms_seen = true;
                quest.elevate_perms = value
                    .trim()
                    .parse::<bool>()
                    .map_err(|_| format!("line {line_no}: elevate_perms must be true or false"))?;
            } else if let Some(value) = line.strip_prefix("repeatable:") {
                if quest.repeatable_seen {
                    return Err(
                        format!("line {line_no}: {} repeats repeatable:", quest.slug).into(),
                    );
                }
                quest.repeatable_seen = true;
                quest.repeatable = value
                    .trim()
                    .parse::<bool>()
                    .map_err(|_| format!("line {line_no}: repeatable must be true or false"))?;
            }
        }
        let _ = current_line;
    }
    flush(&mut current, &mut quests)?;
    Ok(quests)
}

fn audit_and_layout(quests: &mut [Quest]) -> ToolResult<()> {
    let mut slug_index = BTreeMap::<String, usize>::new();
    let mut ids = BTreeMap::<u64, String>::new();
    for (index, quest) in quests.iter_mut().enumerate() {
        if slug_index.insert(quest.slug.clone(), index).is_some() {
            return Err(format!("duplicate permanent quest slug {}", quest.slug).into());
        }
        quest.id = fnv1a64(&quest.slug);
        if let Some(previous) = ids.insert(quest.id, quest.slug.clone()) {
            return Err(format!("FNV-1a quest ID collision: {previous} and {}", quest.slug).into());
        }
        for (index, _) in quest.tasks.iter().enumerate() {
            let suffix = if index == 0 {
                "#task".to_owned()
            } else {
                format!("#task#{index}")
            };
            let task_id = fnv1a64(&format!("{}{suffix}", quest.slug));
            if let Some(previous) = ids.insert(task_id, format!("{} task {index}", quest.slug)) {
                return Err(format!(
                    "FNV-1a structural ID collision: {previous} and {} task {index}",
                    quest.slug
                )
                .into());
            }
        }
        for (index, _) in quest.rewards.iter().enumerate() {
            let suffix = if index == 0 {
                "#reward".to_owned()
            } else {
                format!("#reward#{index}")
            };
            let id = fnv1a64(&format!("{}{suffix}", quest.slug));
            if let Some(previous) = ids.insert(id, format!("{} reward {index}", quest.slug)) {
                return Err(format!(
                    "FNV-1a structural ID collision: {previous} and {} reward {index}",
                    quest.slug
                )
                .into());
            }
        }
        if quest.command.is_some() {
            let id = fnv1a64(&format!("{}#command", quest.slug));
            if let Some(previous) = ids.insert(id, format!("{} command", quest.slug)) {
                return Err(format!(
                    "FNV-1a structural ID collision: {previous} and {} command",
                    quest.slug
                )
                .into());
            }
        }
    }
    for quest in quests.iter() {
        let mut unique_dependencies = BTreeSet::new();
        for dependency in &quest.requires {
            if dependency == &quest.slug {
                return Err(format!("{} cannot depend on itself", quest.slug).into());
            }
            if !unique_dependencies.insert(dependency) {
                return Err(format!("{} repeats dependency {}", quest.slug, dependency).into());
            }
            if !slug_index.contains_key(dependency) {
                return Err(format!("{} requires missing slug {}", quest.slug, dependency).into());
            }
        }
    }

    let mut indegree = vec![0usize; quests.len()];
    let mut children = vec![Vec::<usize>::new(); quests.len()];
    for (index, quest) in quests.iter().enumerate() {
        indegree[index] = quest.requires.len();
        for dependency in &quest.requires {
            children[*slug_index.get(dependency).unwrap()].push(index);
        }
    }
    let mut ready = VecDeque::new();
    for (index, degree) in indegree.iter().enumerate() {
        if *degree == 0 {
            ready.push_back(index);
        }
    }
    let mut order = Vec::new();
    while let Some(index) = ready.pop_front() {
        order.push(index);
        for child in &children[index] {
            quests[*child].depth = quests[*child].depth.max(quests[index].depth + 1);
            indegree[*child] -= 1;
            if indegree[*child] == 0 {
                ready.push_back(*child);
            }
        }
    }
    if order.len() != quests.len() {
        return Err("quest dependency graph contains a cycle".into());
    }

    let mut siblings = BTreeMap::<String, Vec<usize>>::new();
    for (index, quest) in quests.iter().enumerate() {
        let parent = quest
            .requires
            .first()
            .cloned()
            .unwrap_or_else(|| format!("root:{}", quest.chapter));
        siblings.entry(parent).or_default().push(index);
    }
    for indices in siblings.values_mut() {
        indices.sort_by_key(|index| quests[*index].slug.clone());
        let count = indices.len() as f64;
        for (slot, index) in indices.iter().enumerate() {
            let quest = &mut quests[*index];
            quest.x = quest.depth as f64 * 2.5;
            quest.y = (slot as f64 - (count - 1.0) / 2.0) * 1.75;
        }
    }
    Ok(())
}

fn retain_current_quest_subtitles(source: &str, current_ids: &BTreeSet<String>) -> String {
    source
        .lines()
        .filter(|line| {
            let trimmed = line.trim_start();
            if trimmed.starts_with("chapter.") && trimmed.contains(".title:") {
                return false;
            }
            if trimmed.starts_with("quest.") && trimmed.contains(".title:") {
                return false;
            }
            if trimmed.starts_with("quest.") && trimmed.contains(".quest_subtitle:") {
                let key = trimmed.split(':').next().unwrap_or_default();
                let id = key
                    .strip_prefix("quest.")
                    .and_then(|value| value.strip_suffix(".quest_subtitle"))
                    .unwrap_or_default();
                return current_ids.contains(id);
            }
            true
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_quest(quest: &Quest, slug_index: &BTreeMap<String, u64>) -> String {
    let mut out = String::from("  {\n");
    if !quest.requires.is_empty() {
        let dependencies = quest
            .requires
            .iter()
            .map(|slug| snbt_quote(&format!("{:016X}", slug_index[slug])))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!("    dependencies: [{dependencies}]\n"));
    }
    out.push_str(&format!("    id: \"{:016X}\"\n", quest.id));
    if quest.repeatable {
        out.push_str("    can_repeat: true\n");
    }
    match quest.kind.as_str() {
        "gate" => out.push_str("    shape: \"octagon\"\n    size: 1.5d\n"),
        "permit" => out.push_str("    shape: \"hexagon\"\n    size: 1.25d\n"),
        _ => out.push_str("    shape: \"rsquare\"\n"),
    }
    out.push_str(&format!("    x: {}d\n    y: {}d\n", quest.x, quest.y));
    out.push_str("    tasks: [\n");
    for (index, (item, count)) in quest.tasks.iter().enumerate() {
        let suffix = if index == 0 {
            "#task".to_owned()
        } else {
            format!("#task#{index}")
        };
        out.push_str(&format!("      {{\n        id: \"{:016X}\"\n        type: \"item\"\n        item: {{ count: 1, id: {} }}\n        count: {}L\n        consume_items: {}\n      }}\n",
            fnv1a64(&format!("{}{suffix}", quest.slug)), snbt_quote(item), count, if quest.repeatable { "false" } else { "true" }));
    }
    out.push_str("    ]\n    rewards: [\n");
    for (index, (item, count)) in quest.rewards.iter().enumerate() {
        let suffix = if index == 0 {
            "#reward".to_owned()
        } else {
            format!("#reward#{index}")
        };
        out.push_str(&format!("      {{\n        id: \"{:016X}\"\n        type: \"item\"\n        item: {{ count: {}, id: {} }}\n      }}\n",
            fnv1a64(&format!("{}{suffix}", quest.slug)), count, snbt_quote(item)));
    }
    if let Some(command) = &quest.command {
        out.push_str(&format!("      {{\n        id: \"{:016X}\"\n        type: \"command\"\n        command: {}\n        elevate_perms: {}\n      }}\n",
            fnv1a64(&format!("{}#command", quest.slug)), snbt_quote(command), quest.elevate_perms));
    }
    out.push_str("    ]\n  }\n");
    out
}

pub fn run(repo_root: &Path) -> ToolResult<()> {
    let outline_path = repo_root.join("config/bureaucracy/Quests.md");
    let source = fs::read_to_string(&outline_path)?;
    let mut quests = parse_outline(&source)?;
    if quests.len() != 227 {
        return Err(format!(
            "expected 227 quests (198 chapter + 15 governance + 14 corporate), found {}",
            quests.len()
        )
        .into());
    }
    let main_count = quests.iter().filter(|quest| quest.chapter <= 9).count();
    let governance_count = quests.iter().filter(|quest| quest.chapter == 10).count();
    let corporate_count = quests.iter().filter(|quest| quest.chapter == 11).count();
    if main_count != 198 || governance_count != 15 || corporate_count != 14 {
        return Err("quest chapter distribution must be 198 + 15 + 14".into());
    }
    audit_and_layout(&mut quests)?;

    let mut slug_ids = BTreeMap::new();
    for quest in &quests {
        slug_ids.insert(quest.slug.clone(), quest.id);
    }
    let chapter_paths = [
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
    for chapter in 1..=9 {
        let (filename, chapter_id, icon) = CHAPTERS[chapter - 1];
        let mut out = format!("{{\n  default_hide_dependency_lines: false\n  filename: {}\n  group: \"0000000000000001\"\n  icon: {{ id: {} }}\n  id: \"{}\"\n  images: [ ]\n  order_index: {}\n  quest_links: [ ]\n  quests: [\n",
            snbt_quote(filename), snbt_quote(icon), chapter_id, chapter - 1);
        for quest in quests.iter().filter(|quest| quest.chapter == chapter) {
            out.push_str(&render_quest(quest, &slug_ids));
        }
        out.push_str("  ]\n}\n");
        fs::write(
            repo_root.join(format!(
                "config/ftbquests/quests/chapters/{}.snbt",
                chapter_paths[chapter - 1]
            )),
            out,
        )?;
    }

    let mut governance = String::from("{\n  default_hide_dependency_lines: false\n  filename: \"governance_shop\"\n  group: \"0000000000000002\"\n  icon: { id: \"kubejs:overtime_edict\" }\n  id: \"E000000000000000\"\n  images: [ ]\n  order_index: 3\n  quest_links: [ ]\n  quests: [\n");
    for quest in quests.iter().filter(|quest| quest.chapter == 10) {
        governance.push_str(&render_quest(quest, &slug_ids));
    }
    governance.push_str("  ]\n}\n");
    fs::write(
        repo_root.join("config/ftbquests/quests/chapters/governance_shop.snbt"),
        governance,
    )?;

    let mut corporate = String::from("{\n  default_hide_dependency_lines: false\n  filename: \"corporate_hierarchy\"\n  group: \"0000000000000002\"\n  icon: { id: \"kubejs:sovereign_ceo_decree\" }\n  id: \"C000000000000000\"\n  images: [ ]\n  order_index: 4\n  quest_links: [ ]\n  quests: [\n");
    for quest in quests.iter().filter(|quest| quest.chapter == 11) {
        corporate.push_str(&render_quest(quest, &slug_ids));
    }
    corporate.push_str("  ]\n}\n");
    fs::write(
        repo_root.join("config/ftbquests/quests/chapters/corporate_hierarchy.snbt"),
        corporate,
    )?;

    // FTB Quests titles are localized in en_us.snbt, not embedded in quest compounds.
    let lang_path = repo_root.join("config/ftbquests/quests/lang/en_us.snbt");
    let existing_lang = fs::read_to_string(&lang_path)?;
    let current_quest_ids = quests
        .iter()
        .map(|quest| format!("{:016X}", quest.id))
        .collect::<BTreeSet<_>>();
    let retained = retain_current_quest_subtitles(&existing_lang, &current_quest_ids);
    let body = retained.trim().trim_end_matches('}').trim_end();
    let mut lang = String::from(body);
    lang.push_str("\n  chapter.E000000000000000.title: \"Governance & Lost-Permit Recovery\"\n");
    lang.push_str("  chapter.C000000000000000.title: \"Corporate Hierarchy — Founder to CEO\"\n");

    let chapter_titles = [
        "Chapter 1 — The Outpost",
        "Chapter 2 — The Hamlet",
        "Chapter 3 — The Town",
        "Chapter 4 — Factory District",
        "Chapter 5 — Railway Boom",
        "Chapter 6 — Bureaucracy",
        "Chapter 7 — Metropolis",
        "Chapter 8 — Megalopolis",
        "Chapter 9 — The Capital",
    ];
    for (index, title) in chapter_titles.iter().enumerate() {
        lang.push_str(&format!(
            "  chapter.{}.title: {}\n",
            CHAPTERS[index].1,
            snbt_quote(title)
        ));
    }
    for quest in &quests {
        lang.push_str(&format!(
            "  quest.{:016X}.title: {}\n",
            quest.id,
            snbt_quote(&quest.title)
        ));
    }
    lang.push_str("}\n");
    fs::write(lang_path, lang)?;

    let mut unique = BTreeSet::new();
    for quest in &quests {
        unique.insert(quest.id);
        for (index, _) in quest.tasks.iter().enumerate() {
            let suffix = if index == 0 {
                "#task".to_owned()
            } else {
                format!("#task#{index}")
            };
            unique.insert(fnv1a64(&format!("{}{suffix}", quest.slug)));
        }
        for (index, _) in quest.rewards.iter().enumerate() {
            let suffix = if index == 0 {
                "#reward".to_owned()
            } else {
                format!("#reward#{index}")
            };
            unique.insert(fnv1a64(&format!("{}{suffix}", quest.slug)));
        }
        if quest.command.is_some() {
            unique.insert(fnv1a64(&format!("{}#command", quest.slug)));
        }
    }
    println!("[Quest Compiler] Compiled {} quests ({} chapter + {} governance + {} corporate), {} unique FNV-1a IDs; DAG validated.",
        quests.len(), main_count, governance_count, corporate_count, unique.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{audit_and_layout, fnv1a64, parse_item_count, parse_outline, render_quest};
    use std::collections::BTreeMap;

    fn outline(slug: &str, title: &str, fields: &str) -> String {
        format!("### {slug} [standard] {title}\n{fields}\n")
    }

    fn minimal_fields() -> &'static str {
        "task: minecraft:paper x 1\nreward: minecraft:bread x 1"
    }
    #[test]
    fn removes_obsolete_quest_subtitles_but_keeps_current_ones() {
        use std::collections::BTreeSet;
        let source = concat!(
            "{\n",
            "  chapter.1000000000000000.title: \"Old chapter\"\n",
            "  quest.0000000000000001.title: \"Old title\"\n",
            "  quest.0000000000000001.quest_subtitle: \"Legacy subtitle\"\n",
            "  quest.AABBCCDDEEFF0011.quest_subtitle: \"Current subtitle\"\n",
            "  chapter_group.0000000000000001.title: \"Main Progression\"\n",
            "}\n"
        );
        let current = BTreeSet::from(["AABBCCDDEEFF0011".to_owned()]);
        let retained = super::retain_current_quest_subtitles(source, &current);
        assert!(!retained.contains("chapter.1000000000000000.title"));
        assert!(!retained.contains("quest.0000000000000001.title"));
        assert!(!retained.contains("Legacy subtitle"));
        assert!(retained.contains("Current subtitle"));
        assert!(retained.contains("chapter_group.0000000000000001.title"));
    }

    #[test]
    fn fnv1a_64_matches_reference_vector() {
        assert_eq!(fnv1a64("hello"), 0xA430D84680AABD0B);
    }

    #[test]
    fn canonical_markdown_contains_227_collision_free_dag_quests() {
        let source = include_str!("../../../config/bureaucracy/Quests.md");
        let mut quests = parse_outline(source).unwrap();
        assert_eq!(quests.len(), 227);
        assert_eq!(
            quests.iter().filter(|quest| quest.chapter <= 9).count(),
            198
        );
        assert_eq!(
            quests.iter().filter(|quest| quest.chapter == 10).count(),
            15
        );
        assert_eq!(
            quests.iter().filter(|quest| quest.chapter == 11).count(),
            14
        );
        let crew_boss = quests
            .iter()
            .find(|quest| quest.slug == "@corp:rung_2_crew_boss")
            .unwrap();
        assert_eq!(crew_boss.tasks.len(), 2);
        let emergency = quests
            .iter()
            .find(|quest| quest.slug == "@gov:emergency_starter_kit")
            .unwrap();
        assert_eq!(emergency.rewards.len(), 4);
        let governor = quests
            .iter()
            .find(|quest| quest.slug == "@corp:rung_5_regional_governor")
            .unwrap();
        assert!(governor.command.is_some() && governor.elevate_perms);
        audit_and_layout(&mut quests).unwrap();
    }
    #[test]
    fn accepts_all_three_canonical_slug_namespaces() {
        for (slug, chapter) in [
            ("@ch9:capital_22", 9),
            ("@gov:lost_charter", 10),
            ("@corp:rung_7_sovereign_ceo", 11),
        ] {
            let parsed = parse_outline(&outline(slug, "Valid quest", minimal_fields())).unwrap();
            assert_eq!(parsed[0].chapter, chapter);
        }
    }

    #[test]
    fn rejects_unknown_slug_namespace() {
        assert!(parse_outline(&outline("@other:quest", "Bad", minimal_fields())).is_err());
    }

    #[test]
    fn rejects_chapter_ten_slug() {
        assert!(parse_outline(&outline("@ch10:wrong_chapter", "Bad", minimal_fields())).is_err());
    }

    #[test]
    fn rejects_uppercase_slug_segments() {
        assert!(parse_outline(&outline("@ch1:BadSlug", "Bad", minimal_fields())).is_err());
    }

    #[test]
    fn rejects_non_identifier_slug_characters() {
        assert!(parse_outline(&outline("@ch1:bad-slug", "Bad", minimal_fields())).is_err());
    }

    #[test]
    fn rejects_blank_quest_titles() {
        let source = format!("### @ch1:test [standard] \\n{}\\n", minimal_fields());
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_control_characters_in_titles() {
        let source = outline("@ch1:test", "Bad\u{0007}Title", minimal_fields());
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_quests_without_tasks() {
        assert!(parse_outline(&outline(
            "@ch1:test",
            "No task",
            "reward: minecraft:bread x 1"
        ))
        .is_err());
    }

    #[test]
    fn rejects_quests_without_rewards() {
        assert!(parse_outline(&outline(
            "@ch1:test",
            "No reward",
            "task: minecraft:paper x 1"
        ))
        .is_err());
    }

    #[test]
    fn rejects_empty_dependency_lists() {
        let source = outline(
            "@ch1:test",
            "Empty dependency",
            "requires:\ntask: minecraft:paper x 1\nreward: minecraft:bread x 1",
        );
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_repeated_requires_fields() {
        let source = outline("@ch1:test", "Repeated dependency field", "requires: @ch1:base\nrequires: @ch1:other\ntask: minecraft:paper x 1\nreward: minecraft:bread x 1");
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_duplicate_dependencies_in_one_field() {
        let source = outline("@ch1:test", "Duplicate dependency", "requires: @ch1:base, @ch1:base\ntask: minecraft:paper x 1\nreward: minecraft:bread x 1");
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_self_dependencies() {
        let source = outline(
            "@ch1:test",
            "Self dependency",
            "requires: @ch1:test\ntask: minecraft:paper x 1\nreward: minecraft:bread x 1",
        );
        let mut quests = parse_outline(&source).unwrap();
        assert!(audit_and_layout(&mut quests).is_err());
    }

    #[test]
    fn rejects_unresolved_dependencies() {
        let source = outline(
            "@ch1:test",
            "Missing dependency",
            "requires: @ch1:missing\ntask: minecraft:paper x 1\nreward: minecraft:bread x 1",
        );
        let mut quests = parse_outline(&source).unwrap();
        assert!(audit_and_layout(&mut quests).is_err());
    }

    #[test]
    fn rejects_dependency_cycles() {
        let source = format!(
            "{}{}",
            outline(
                "@ch1:first",
                "First",
                "requires: @ch1:second\ntask: minecraft:paper x 1\nreward: minecraft:bread x 1",
            ),
            outline(
                "@ch1:second",
                "Second",
                "requires: @ch1:first\ntask: minecraft:paper x 1\nreward: minecraft:bread x 1",
            )
        );
        let mut quests = parse_outline(&source).unwrap();
        assert!(audit_and_layout(&mut quests).is_err());
    }

    #[test]
    fn accepts_valid_slash_command_rewards() {
        let source = outline("@corp:command_quest", "Command", "task: minecraft:paper x 1\nreward: minecraft:bread x 1\ncommand: /say accepted\nelevate_perms: true");
        let parsed = parse_outline(&source).unwrap();
        assert_eq!(parsed[0].command.as_deref(), Some("/say accepted"));
        assert!(parsed[0].elevate_perms);
    }

    #[test]
    fn rejects_empty_command_rewards() {
        let source = outline(
            "@corp:command_quest",
            "Command",
            "task: minecraft:paper x 1\nreward: minecraft:bread x 1\ncommand:",
        );
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_commands_without_a_leading_slash() {
        let source = outline(
            "@corp:command_quest",
            "Command",
            "task: minecraft:paper x 1\nreward: minecraft:bread x 1\ncommand: say no_slash",
        );
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_repeated_command_fields() {
        let source = outline("@corp:command_quest", "Command", "task: minecraft:paper x 1\nreward: minecraft:bread x 1\ncommand: /say first\ncommand: /say second");
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn elevated_permissions_require_a_command_reward() {
        let source = outline(
            "@corp:bad_permissions",
            "Bad permissions",
            "task: minecraft:paper x 1\nreward: minecraft:bread x 1\nelevate_perms: true",
        );
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_repeated_elevated_permission_fields() {
        let source = outline("@corp:command_quest", "Command", "task: minecraft:paper x 1\nreward: minecraft:bread x 1\ncommand: /say allowed\nelevate_perms: true\nelevate_perms: false");
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_invalid_repeatable_boolean_values() {
        let source = outline(
            "@ch1:test",
            "Bad repeatable",
            "task: minecraft:paper x 1\nreward: minecraft:bread x 1\nrepeatable: yes",
        );
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_repeated_repeatable_fields() {
        let source = outline("@ch1:test", "Repeated repeatable", "task: minecraft:paper x 1\nreward: minecraft:bread x 1\nrepeatable: true\nrepeatable: false");
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn explicit_false_flags_are_parsed_as_false() {
        let source = outline("@ch1:test", "Explicit false", "task: minecraft:paper x 1\nreward: minecraft:bread x 1\nrepeatable: false\nelevate_perms: false");
        let parsed = parse_outline(&source).unwrap();
        assert!(!parsed[0].repeatable);
        assert!(!parsed[0].elevate_perms);
    }

    #[test]
    fn parses_only_positive_nonzero_item_counts() {
        assert_eq!(
            parse_item_count("minecraft:paper x 2", 1).unwrap(),
            ("minecraft:paper".to_owned(), 2)
        );
        for value in [
            "minecraft:paper",
            "minecraft:paper x 0",
            "minecraft: x 1",
            "other:paper x 1",
        ] {
            assert!(
                parse_item_count(value, 1).is_err(),
                "unexpectedly accepted {value}"
            );
        }
    }

    #[test]
    fn repeatable_item_tasks_are_rendered_without_consumption() {
        let mut quest = parse_outline(&outline(
            "@gov:repeatable",
            "Repeatable",
            "task: minecraft:paper x 1\nreward: minecraft:bread x 1\nrepeatable: true",
        ))
        .unwrap()
        .remove(0);
        audit_and_layout(std::slice::from_mut(&mut quest)).unwrap();
        let rendered = render_quest(&quest, &BTreeMap::from([(quest.slug.clone(), quest.id)]));
        assert!(rendered.contains("can_repeat: true"));
        assert!(rendered.contains("consume_items: false"));
    }

    #[test]
    fn nonrepeatable_item_tasks_are_rendered_with_consumption() {
        let mut quest = parse_outline(&outline("@ch1:once", "One time", minimal_fields()))
            .unwrap()
            .remove(0);
        audit_and_layout(std::slice::from_mut(&mut quest)).unwrap();
        let rendered = render_quest(&quest, &BTreeMap::from([(quest.slug.clone(), quest.id)]));
        assert!(rendered.contains("consume_items: true"));
    }

    #[test]
    fn rejects_control_characters_in_command_rewards() {
        let source = outline(
            "@corp:command_quest",
            "Command",
            "task: minecraft:paper x 1\nreward: minecraft:bread x 1\ncommand: /say bad\u{0007}command",
        );
        assert!(parse_outline(&source).is_err());
    }

    #[test]
    fn rejects_duplicate_permanent_slugs() {
        let source = format!(
            "{}{}",
            outline("@ch1:duplicate", "First", minimal_fields()),
            outline("@ch1:duplicate", "Second", minimal_fields())
        );
        let mut quests = parse_outline(&source).unwrap();
        assert!(audit_and_layout(&mut quests).is_err());
    }
}
