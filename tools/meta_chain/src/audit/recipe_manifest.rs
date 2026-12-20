use super::items::normalize_item;
use super::ToolResult;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub(super) fn validate_manifest_item(
    value: &str,
    recipe_id: &str,
    field: &str,
) -> ToolResult<String> {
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

pub(super) fn check_manifest(repo_root: &Path, registry: &BTreeSet<String>) -> ToolResult<()> {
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

#[cfg(test)]
mod tests {
    use super::{check_manifest, validate_manifest_item};
    use crate::audit::test_support::temp_dir;
    use std::collections::BTreeSet;
    use std::fs;

    fn write_loader(root: &std::path::Path) {
        let scripts = root.join("kubejs/server_scripts");
        fs::create_dir_all(&scripts).unwrap();
        fs::write(
            scripts.join("manifest_loader.js"),
            "'cutting' 'splashing' 'smoking' 'pressing' 'mixing' 'compacting' 'sequenced_assembly' case 'deploying' case 'pressing' case 'cutting'",
        )
        .unwrap();
    }

    #[test]
    fn validate_manifest_item_rejects_empty_zero_count_and_unknown_namespace() {
        assert_eq!(
            validate_manifest_item("2x minecraft:stick", "r1", "outputs").unwrap(),
            "minecraft:stick"
        );
        assert_eq!(
            validate_manifest_item("#minecraft:planks", "r1", "inputs").unwrap(),
            "#minecraft:planks"
        );
        assert!(validate_manifest_item("   ", "r1", "inputs").is_err());
        assert!(validate_manifest_item("0x minecraft:stick", "r1", "outputs").is_err());
        assert!(validate_manifest_item("modded:widget", "r1", "inputs").is_err());
    }

    #[test]
    fn check_manifest_rejects_invalid_recipes_and_accepts_valid_catalyst_mix() {
        let root = temp_dir("bureaucracy_recipe_manifest_test");
        write_loader(&root);
        let cfg = root.join("config/bureaucracy");
        fs::create_dir_all(&cfg).unwrap();
        let manifest_path = cfg.join("recipes_manifest.json");
        let registry = BTreeSet::from(["kubejs:brass_permit".to_owned()]);

        let valid = r#"{
            "recipes": [{
                "id": "r_mix",
                "chapter": 3,
                "machine": "mixing",
                "inputs": ["minecraft:copper_ingot", "create:zinc_ingot"],
                "outputs": ["2x create:brass_ingot", "kubejs:brass_permit"],
                "catalyst": "kubejs:brass_permit",
                "heated": true,
                "build_schematic": false
            }]
        }"#;
        fs::write(&manifest_path, valid).unwrap();
        assert!(check_manifest(&root, &registry).is_ok());

        let invalid_cases = [
            valid.replace(r#""chapter": 3"#, r#""chapter": 10"#),
            valid.replace(r#""machine": "mixing""#, r#""machine": "compacting""#),
            valid.replace(r#", "kubejs:brass_permit""#, ""),
            valid.replace(r#""build_schematic": false"#, r#""build_schematic": "no""#),
            valid.replace(r#""machine": "mixing""#, r#""machine": "cutting""#),
            valid.replace(r#""heated": true"#, r#""heated": true, "sequence": []"#),
        ];
        for (idx, body) in invalid_cases.iter().enumerate() {
            fs::write(&manifest_path, body).unwrap();
            assert!(
                check_manifest(&root, &registry).is_err(),
                "expected invalid manifest case {idx} to fail"
            );
        }

        let _ = fs::remove_dir_all(root);
    }
}
