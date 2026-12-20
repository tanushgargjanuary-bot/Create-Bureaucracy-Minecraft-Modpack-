use super::items::item_tokens;
use super::{ToolResult, BULK_ITEMS};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

pub(super) fn is_repository_script(repo_root: &Path, path: &Path, relative: &str) -> bool {
    path == repo_root.join(relative)
}

pub(super) fn check_starter_kit_migration_contract(source: &str) -> ToolResult<()> {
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

pub(super) fn check_starting_factory_claim_contract(script: &str) -> ToolResult<()> {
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

pub(super) fn scan_scripts(repo_root: &Path, registry: &BTreeSet<String>) -> ToolResult<()> {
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

#[cfg(test)]
mod tests {
    use super::{
        check_starter_kit_migration_contract, check_starting_factory_claim_contract,
        is_repository_script, scan_scripts,
    };
    use crate::audit::test_support::temp_dir;
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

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
        let script = include_str!("../../../../kubejs/server_scripts/auto_setup.js");
        assert!(check_starter_kit_migration_contract(script).is_ok());
        let changed = script.replace(
            "if (!data.getBoolean('bureaucracy_starter_given') && data.getBoolean('bureaucracy_started'))",
            "if (false)",
        );
        assert!(check_starter_kit_migration_contract(&changed).is_err());
    }

    #[test]
    fn starter_kit_migration_rejects_migration_after_grant_gate() {
        let out_of_order = "if (!data.getBoolean('bureaucracy_starter_given')) { data.putBoolean('bureaucracy_started', true); }\nif (!data.getBoolean('bureaucracy_starter_given') && data.getBoolean('bureaucracy_started')) { data.putBoolean('bureaucracy_starter_given', true); }";
        assert!(check_starter_kit_migration_contract(out_of_order).is_err());
    }

    #[test]
    fn starting_factory_claim_has_exactly_four_one_chunk_anchors() {
        let script = include_str!("../../../../kubejs/server_scripts/auto_setup.js");
        assert!(check_starting_factory_claim_contract(script).is_ok());
    }

    #[test]
    fn starting_factory_claim_rejects_the_old_25_chunk_radius() {
        let script = include_str!("../../../../kubejs/server_scripts/auto_setup.js");
        let old_radius = script.replace(
            "ftbchunks admin claim_as ' + username + ' 0 ' + chunk.x + ' ' + chunk.z",
            "ftbchunks admin claim_as ' + username + ' 32",
        );
        assert!(check_starting_factory_claim_contract(&old_radius).is_err());
    }

    #[test]
    fn scan_scripts_rejects_banned_patterns_and_missing_todo_marker() {
        let root = temp_dir("bureaucracy_scan_scripts_test");
        let scripts = root.join("kubejs/server_scripts");
        fs::create_dir_all(&scripts).unwrap();
        let registry = BTreeSet::from(["kubejs:city_coin".to_owned()]);

        let sweeper = scripts.join("entity_sweeper.js");
        fs::write(&sweeper, "// TODO: AI_RESUME\n").unwrap();
        assert!(scan_scripts(&root, &registry).is_err());
        fs::remove_file(&sweeper).unwrap();

        let bad_cases = [
            ("missing_marker.js", "const x = 1;\n"),
            (
                "unregistered.js",
                "'kubejs:missing_item'\n// TODO: AI_RESUME\n",
            ),
            (
                "recipe_leak.js",
                "event.recipes.create.mixing([], [])\n// TODO: AI_RESUME\n",
            ),
            ("minecolonies.js", "// MineColonies\n// TODO: AI_RESUME\n"),
            (
                "client_login.js",
                "ClientEvents.loggedIn(() => {})\n// TODO: AI_RESUME\n",
            ),
            ("age_sweep.js", "Age:600s\n// TODO: AI_RESUME\n"),
            (
                "bulk_nbt.js",
                "Item.of('kubejs:city_coin').withNBT({})\n// TODO: AI_RESUME\n",
            ),
            (
                "tick_poll.js",
                "ServerEvents.tick(() => {})\n// TODO: AI_RESUME\n",
            ),
            ("npc_nav.js", "PathNavigation.move()\n// TODO: AI_RESUME\n"),
            (
                "keep_ing.js",
                "recipes.create.mixing().keepIngredient('x')\n// TODO: AI_RESUME\n",
            ),
        ];
        for (name, body) in bad_cases {
            let path = scripts.join(name);
            fs::write(&path, body).unwrap();
            assert!(
                scan_scripts(&root, &registry).is_err(),
                "expected {name} to fail scan_scripts"
            );
            fs::remove_file(&path).unwrap();
        }

        fs::write(
            scripts.join("manifest_loader.js"),
            "event.recipes.create.mixing([], [])\n// TODO: AI_RESUME\n",
        )
        .unwrap();
        fs::write(
            scripts.join("00_syntax_reference.js"),
            "ServerEvents.tick(() => {}) // kubejs:example_only\n",
        )
        .unwrap();
        assert!(scan_scripts(&root, &registry).is_ok());

        let _ = fs::remove_dir_all(root);
    }
}
