use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

type ToolResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

const BULK_ITEMS: [&str; 4] = [
    "kubejs:sealed_ore_crate",
    "kubejs:sealed_ration_crate",
    "kubejs:city_coin",
    "kubejs:blank_scrip",
];

// Keep recipe definitions declarative. The generated runtime table contains
// integer IDs only; it never constructs string keys during lookup.
#[cfg(test)]
const RECIPES: [([&str; 3], &str); 2] = [
    (
        [
            "minecraft:copper_ingot",
            "create:zinc_ingot",
            "kubejs:brass_permit",
        ],
        "create:brass_ingot",
    ),
    (
        ["minecraft:paper", "minecraft:black_dye", ""],
        "kubejs:blank_scrip",
    ),
];

/// Mask JavaScript comments without changing byte offsets or line numbers.
///
/// Template literal raw text is masked as non-executable text, while `${...}`
/// expressions are scanned as code. This keeps code examples in UI strings
/// from looking like runtime NBT construction and still audits interpolations.
#[derive(Clone, Copy)]
enum ScanMode {
    Code,
    SingleQuoted,
    DoubleQuoted,
    TemplateRaw,
    TemplateExpression(usize),
}

fn mask_comments(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut masked = bytes.to_vec();
    let mut modes = vec![ScanMode::Code];
    let mut index = 0;

    while index < bytes.len() {
        let mode = *modes.last().unwrap_or(&ScanMode::Code);
        match mode {
            ScanMode::SingleQuoted | ScanMode::DoubleQuoted => {
                let delimiter = if matches!(mode, ScanMode::SingleQuoted) {
                    b'\x27'
                } else {
                    b'"'
                };
                if bytes[index] == b'\x5c' {
                    index = (index + 2).min(bytes.len());
                    continue;
                }
                if bytes[index] == delimiter {
                    modes.pop();
                }
                index += 1;
            }
            ScanMode::TemplateRaw => {
                if bytes[index] == b'\x5c' {
                    masked[index] = b' ';
                    index += 1;
                    if index < bytes.len() {
                        if bytes[index] != b'\n' && bytes[index] != b'\r' {
                            masked[index] = b' ';
                        }
                        index += 1;
                    }
                    continue;
                }
                if bytes[index] == b'`' {
                    masked[index] = b' ';
                    modes.pop();
                    index += 1;
                    continue;
                }
                if bytes[index] == b'$' && bytes.get(index + 1) == Some(&b'{') {
                    masked[index] = b' ';
                    masked[index + 1] = b' ';
                    modes.push(ScanMode::TemplateExpression(1));
                    index += 2;
                    continue;
                }
                if bytes[index] != b'\n' && bytes[index] != b'\r' {
                    masked[index] = b' ';
                }
                index += 1;
            }
            ScanMode::Code | ScanMode::TemplateExpression(_) => {
                if bytes[index] == b'\x27' {
                    modes.push(ScanMode::SingleQuoted);
                    index += 1;
                    continue;
                }
                if bytes[index] == b'"' {
                    modes.push(ScanMode::DoubleQuoted);
                    index += 1;
                    continue;
                }
                if bytes[index] == b'`' {
                    modes.push(ScanMode::TemplateRaw);
                    index += 1;
                    continue;
                }

                if let ScanMode::TemplateExpression(depth) = mode {
                    if bytes[index] == b'{' {
                        if let Some(ScanMode::TemplateExpression(current)) = modes.last_mut() {
                            *current = current.saturating_add(1);
                        }
                        index += 1;
                        continue;
                    }
                    if bytes[index] == b'}' {
                        if depth == 1 {
                            modes.pop();
                        } else if let Some(ScanMode::TemplateExpression(current)) = modes.last_mut()
                        {
                            *current -= 1;
                        }
                        index += 1;
                        continue;
                    }
                }

                if bytes[index] == b'/' && index + 1 < bytes.len() {
                    if bytes[index + 1] == b'/' {
                        while index < bytes.len() && bytes[index] != b'\n' {
                            if bytes[index] != b'\r' {
                                masked[index] = b' ';
                            }
                            index += 1;
                        }
                        continue;
                    }
                    if bytes[index + 1] == b'*' {
                        masked[index] = b' ';
                        masked[index + 1] = b' ';
                        index += 2;
                        while index < bytes.len() {
                            if bytes[index] == b'*'
                                && index + 1 < bytes.len()
                                && bytes[index + 1] == b'/'
                            {
                                masked[index] = b' ';
                                masked[index + 1] = b' ';
                                index += 2;
                                break;
                            }
                            if bytes[index] != b'\n' && bytes[index] != b'\r' {
                                masked[index] = b' ';
                            }
                            index += 1;
                        }
                        continue;
                    }
                }
                index += 1;
            }
        }
    }

    String::from_utf8(masked).expect("comment masking preserves UTF-8 bytes")
}

fn skip_whitespace(bytes: &[u8], mut index: usize) -> usize {
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    index
}

fn has_inline_nbt_after_item(source: &str, item_end: usize) -> bool {
    let bytes = source.as_bytes();
    let mut index = item_end;
    // The search match excludes the quote delimiting the item ID literal.
    if index < bytes.len() && (bytes[index] == 39 || bytes[index] == b'"') {
        index += 1;
    }
    index = skip_whitespace(bytes, index);
    if index >= bytes.len() || bytes[index] != b',' {
        return false;
    }
    index = skip_whitespace(bytes, index + 1);
    if index < bytes.len() && (bytes[index] == 39 || bytes[index] == b'"') {
        let quote = bytes[index];
        index += 1;
        while index < bytes.len() {
            if bytes[index] == b'\x5c' {
                index = (index + 2).min(bytes.len());
                continue;
            }
            if bytes[index] == quote {
                index += 1;
                break;
            }
            index += 1;
        }
        index = skip_whitespace(bytes, index);
    }
    index < bytes.len() && bytes[index] == b'{'
}

fn statement_uses_with_nbt(source: &str, item_start: usize, item_end: usize) -> bool {
    let statement_start = source[..item_start].rfind(';').map_or(0, |index| index + 1);
    let statement_end = source[item_end..]
        .find(';')
        .map_or(source.len(), |index| item_end + index);
    source[statement_start..statement_end].contains(".withNBT(")
}

fn line_number(source: &str, offset: usize) -> usize {
    source.as_bytes()[..offset]
        .iter()
        .filter(|&&byte| byte == b'\n')
        .count()
        + 1
}

fn audit_source(source: &str) -> Vec<(usize, &'static str, &'static str)> {
    let code = mask_comments(source);
    let mut findings = Vec::new();
    for item in BULK_ITEMS {
        let mut search_from = 0;
        while let Some(relative) = code[search_from..].find(item) {
            let start = search_from + relative;
            let end = start + item.len();
            let inline_nbt = has_inline_nbt_after_item(&code, end);
            let with_nbt = statement_uses_with_nbt(&code, start, end);
            if inline_nbt || with_nbt {
                let reason = if with_nbt {
                    ".withNBT("
                } else {
                    "inline { ... } NBT payload"
                };
                findings.push((line_number(&code, start), item, reason));
            }
            search_from = end;
        }
    }
    findings.sort_by_key(|finding| finding.0);
    findings
}

fn collect_js_files(root: &Path, files: &mut Vec<PathBuf>) -> ToolResult<()> {
    if !root.exists() {
        return Ok(());
    }
    for entry in WalkDir::new(root) {
        let entry = entry?;
        if entry.file_type().is_file()
            && entry
                .path()
                .extension()
                .and_then(|extension| extension.to_str())
                .map(|extension| extension.eq_ignore_ascii_case("js"))
                .unwrap_or(false)
        {
            files.push(entry.into_path());
        }
    }
    Ok(())
}

fn audit_kubejs(repo_root: &Path) -> ToolResult<()> {
    let mut files = Vec::new();
    collect_js_files(&repo_root.join("kubejs/server_scripts"), &mut files)?;
    collect_js_files(&repo_root.join("kubejs/startup_scripts"), &mut files)?;
    files.sort();

    let mut warning_count = 0usize;
    for path in &files {
        let source = fs::read_to_string(path)?;
        for (line, item, reason) in audit_source(&source) {
            warning_count += 1;
            let relative = path.strip_prefix(repo_root).unwrap_or(path);
            println!(
                "[TPS WARNING] {}:{} — {} uses custom runtime NBT ({}); use a stateless item ID for bulk transport.",
                relative.display(), line, item, reason
            );
        }
    }
    println!(
        "[NBT Hygiene] Scanned {} KubeJS JavaScript file(s); {} bulk-item NBT warning(s).",
        files.len(),
        warning_count
    );
    Ok(())
}

#[derive(serde::Deserialize)]
struct RecipeManifest {
    recipes: Vec<ManifestRecipe>,
}

#[derive(serde::Deserialize)]
struct ManifestRecipe {
    id: String,
    inputs: Vec<String>,
    catalyst: Option<String>,
    outputs: Vec<String>,
}

fn normalize_manifest_item(value: &str) -> String {
    let value = value.trim();
    if let Some((count, item)) = value.split_once('x') {
        if count.trim().parse::<u32>().is_ok() {
            return item.trim().to_owned();
        }
    }
    value.to_owned()
}

fn pack_lut_key(id_a: i32, id_b: i32, id_c: i32) -> ToolResult<i32> {
    if !(1..=1023).contains(&id_a) || !(0..=1023).contains(&id_b) || !(0..=1023).contains(&id_c) {
        return Err(
            "Recipe LUT item IDs must use one required and two optional 10-bit slots".into(),
        );
    }
    let key = (id_a << 20) | (id_b << 10) | id_c;
    if key == 0 {
        return Err("zero is reserved as the empty LUT key".into());
    }
    Ok(key)
}

// The runtime manifest loader remains authoritative for full recipes; this helper intentionally skips inputs beyond the fixed three-slot LUT.
fn build_lut_from_manifest(repo_root: &Path) -> ToolResult<String> {
    let path = repo_root.join("config/bureaucracy/recipes_manifest.json");
    let manifest: RecipeManifest = serde_json::from_str(&fs::read_to_string(path)?)?;
    let mut recipes = Vec::<([String; 3], String)>::new();
    for recipe in manifest.recipes {
        if recipe.inputs.is_empty() || recipe.outputs.is_empty() {
            return Err(format!("manifest recipe {} has no inputs or outputs", recipe.id).into());
        }
        let mut inputs = recipe
            .inputs
            .iter()
            .map(|item| normalize_manifest_item(item))
            .collect::<Vec<_>>();
        if let Some(catalyst) = recipe.catalyst {
            let catalyst = normalize_manifest_item(&catalyst);
            if !inputs.iter().any(|input| input == &catalyst) {
                inputs.push(catalyst);
            }
        }
        if inputs.len() > 3 {
            println!(
                "[Recipe LUT] Skipping {}: integer LUT currently supports at most three inputs",
                recipe.id
            );
            continue;
        }
        let mut packed = [String::new(), String::new(), String::new()];
        for (index, item) in inputs.into_iter().enumerate() {
            packed[index] = item;
        }
        recipes.push((packed, normalize_manifest_item(&recipe.outputs[0])));
    }
    if recipes.is_empty() {
        return Err("manifest produced no LUT-compatible recipes".into());
    }

    let mut item_ids = BTreeSet::new();
    for (inputs, output) in &recipes {
        for item in inputs.iter().chain(std::iter::once(output)) {
            if !item.is_empty() {
                item_ids.insert(item.clone());
            }
        }
    }
    let mut map = std::collections::BTreeMap::new();
    for (index, item) in item_ids.into_iter().enumerate() {
        let id = i32::try_from(index + 1)?;
        if id > 1023 {
            return Err("Recipe LUT exceeds the 10-bit item ID capacity".into());
        }
        map.insert(item, id);
    }

    let table_size = (recipes.len() * 2).max(16).next_power_of_two();
    let mut keys = vec![0i32; table_size];
    let mut values = vec![0i32; table_size];
    for (inputs, output) in &recipes {
        let id_a = *map.get(&inputs[0]).ok_or("missing LUT input A")?;
        let id_b = if inputs[1].is_empty() {
            0
        } else {
            *map.get(&inputs[1]).ok_or("missing LUT input B")?
        };
        let id_c = if inputs[2].is_empty() {
            0
        } else {
            *map.get(&inputs[2]).ok_or("missing LUT input C")?
        };
        let key = pack_lut_key(id_a, id_b, id_c)?;
        let value = *map.get(output).ok_or("missing LUT output")?;
        let mut slot = (key as u32 as usize) % table_size;
        let mut inserted = false;
        for _ in 0..table_size {
            if keys[slot] == 0 || keys[slot] == key {
                keys[slot] = key;
                values[slot] = value;
                inserted = true;
                break;
            }
            slot = (slot + 1) % table_size;
        }
        if !inserted {
            return Err("Recipe LUT hash table is full".into());
        }
    }

    let mut output =
        String::from("// AUTO-GENERATED BY META-CHAIN FROM recipes_manifest.json. DO NOT EDIT.\n");
    output.push_str("const ITEM_ID_MAP = Object.freeze({\n");
    for (item, id) in &map {
        output.push_str(&format!("  {:?}: {},\n", item, id));
    }
    output.push_str("});\n\n");
    output.push_str(&format!("const LUT_KEYS = new Int32Array({:?});\n", keys));
    output.push_str(&format!(
        "const LUT_VALUES = new Int32Array({:?});\n\n",
        values
    ));
    output.push_str("function getO1Recipe(idA, idB = 0, idC = 0) {\n");
    output.push_str("  if (!Number.isInteger(idA) || idA < 1 || idA > 1023 || ");
    output.push_str("!Number.isInteger(idB) || idB < 0 || idB > 1023 || ");
    output.push_str("!Number.isInteger(idC) || idC < 0 || idC > 1023) return 0;\n");
    output.push_str("  const key = (idA << 20) | (idB << 10) | idC;\n");
    output.push_str("  let slot = (key >>> 0) % LUT_KEYS.length;\n");
    output.push_str("  for (let probes = 0; probes < LUT_KEYS.length; probes++) {\n");
    output.push_str("    const storedKey = LUT_KEYS[slot];\n");
    output.push_str("    if (storedKey === 0) return 0;\n");
    output.push_str("    if (storedKey === key) return LUT_VALUES[slot];\n");
    output.push_str("    slot = (slot + 1) % LUT_KEYS.length;\n");
    output.push_str("  }\n  return 0;\n}\n");
    output.push_str("// Recipes with more than three independent inputs are intentionally excluded from this helper LUT.\n");
    output.push_str(
        "// TODO: AI_RESUME - Connect the integer LUT to a verified recipe integration.\n",
    );
    Ok(output)
}

#[cfg(test)]
fn build_lut() -> ToolResult<String> {
    let mut item_ids = BTreeSet::new();
    for (inputs, output) in RECIPES {
        for item in inputs.into_iter().chain(std::iter::once(output)) {
            if !item.is_empty() {
                item_ids.insert(item);
            }
        }
    }

    let mut map = std::collections::BTreeMap::new();
    for (index, item) in item_ids.into_iter().enumerate() {
        let id = i32::try_from(index + 1)?;
        if id > 1023 {
            return Err("Recipe LUT exceeds the 10-bit item ID capacity".into());
        }
        map.insert(item, id);
    }

    // Fixed-capacity open addressing: average O(1), no per-lookup allocations.
    // Empty slots use key 0; valid recipe keys are non-zero.
    const TABLE_SIZE: usize = 16;
    let mut keys = [0i32; TABLE_SIZE];
    let mut values = [0i32; TABLE_SIZE];
    for (inputs, output) in RECIPES {
        let id_a = *map.get(inputs[0]).ok_or("missing LUT input A")?;
        let id_b = *map.get(inputs[1]).ok_or("missing LUT input B")?;
        let id_c = if inputs[2].is_empty() {
            0
        } else {
            *map.get(inputs[2]).ok_or("missing LUT input C")?
        };
        let key = pack_lut_key(id_a, id_b, id_c)?;
        let value = *map.get(output).ok_or("missing LUT output")?;
        let mut slot = (key as u32 as usize) % TABLE_SIZE;
        let mut inserted = false;
        for _ in 0..TABLE_SIZE {
            if keys[slot] == 0 || keys[slot] == key {
                keys[slot] = key;
                values[slot] = value;
                inserted = true;
                break;
            }
            slot = (slot + 1) % TABLE_SIZE;
        }
        if !inserted {
            return Err("Recipe LUT hash table is full".into());
        }
    }

    let mut output = String::from("// AUTO-GENERATED BY META-CHAIN. DO NOT EDIT.\n");
    output.push_str("const ITEM_ID_MAP = Object.freeze({\n");
    for (item, id) in &map {
        output.push_str(&format!("  {:?}: {},\n", item, id));
    }
    output.push_str("});\n\n");
    output.push_str(&format!("const LUT_KEYS = new Int32Array({:?});\n", keys));
    output.push_str(&format!(
        "const LUT_VALUES = new Int32Array({:?});\n\n",
        values
    ));
    output.push_str("function getO1Recipe(idA, idB, idC = 0) {\n");
    output.push_str("  if (!Number.isInteger(idA) || idA < 1 || idA > 1023 || ");
    output.push_str("!Number.isInteger(idB) || idB < 0 || idB > 1023 || ");
    output.push_str("!Number.isInteger(idC) || idC < 0 || idC > 1023) return 0;\n");
    output.push_str("  const key = (idA << 20) | (idB << 10) | idC;\n");
    output.push_str("  let slot = (key >>> 0) % LUT_KEYS.length;\n");
    output.push_str("  for (let probes = 0; probes < LUT_KEYS.length; probes++) {\n");
    output.push_str("    const storedKey = LUT_KEYS[slot];\n");
    output.push_str("    if (storedKey === 0) return 0;\n");
    output.push_str("    if (storedKey === key) return LUT_VALUES[slot];\n");
    output.push_str("    slot = (slot + 1) % LUT_KEYS.length;\n");
    output.push_str("  }\n");
    output.push_str("  return 0;\n}\n");
    output
        .push_str("\n// IDs are dense integers; callers resolve item IDs once, not per lookup.\n");
    output.push_str(
        "// TODO: AI_RESUME - Connect the integer LUT to a verified recipe integration.\n",
    );
    Ok(output)
}

pub fn run(repo_root: &Path) -> ToolResult<()> {
    let output = repo_root.join("kubejs/server_scripts/generated_recipe_lut.js");
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output, build_lut_from_manifest(repo_root)?)?;
    println!("[Recipe LUT] Generated integer-indexed Int32Array lookup helper");
    audit_kubejs(repo_root)
}

#[cfg(test)]
mod tests {
    use super::{audit_source, build_lut, pack_lut_key};
    use std::path::Path;

    #[test]
    fn recipe_lut_uses_three_bounded_10_bit_item_slots() {
        assert_eq!(pack_lut_key(1, 0, 0).unwrap(), 1 << 20);
        assert_eq!(pack_lut_key(1, 2, 3).unwrap(), (1 << 20) | (2 << 10) | 3);
        assert_eq!(pack_lut_key(1023, 1023, 1023).unwrap(), 0x3fff_ffff);
        assert!(pack_lut_key(0, 0, 0).is_err());
        assert!(pack_lut_key(1, 1024, 0).is_err());
        assert!(pack_lut_key(1, 0, 1024).is_err());
    }

    #[test]
    fn flags_with_nbt_on_bulk_transport_item() {
        let findings = audit_source("Item.of('kubejs:sealed_ore_crate').withNBT({ grade: 1 })");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].1, "kubejs:sealed_ore_crate");
    }

    #[test]
    fn flags_inline_nbt_payload_after_bulk_item() {
        let findings = audit_source("Item.of('kubejs:city_coin', { serial: 42 })");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].1, "kubejs:city_coin");
    }

    #[test]
    fn flags_multiline_item_construction_with_inline_nbt() {
        let source = "Item.of(\n    'kubejs:city_coin',\n    {\n        serial: 42\n    }\n)";
        let findings = audit_source(source);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].1, "kubejs:city_coin");
    }

    #[test]
    fn flags_bulk_item_nbt_inside_template_interpolation() {
        let source = "const item = `${Item.of('kubejs:blank_scrip', { serial: 42 })}`;";
        let findings = audit_source(source);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].1, "kubejs:blank_scrip");
    }

    #[test]
    fn ignores_bulk_item_examples_in_template_literal_text() {
        let source = "const docs = `Item.of('kubejs:city_coin', { serial: 42 })`;";
        assert!(audit_source(source).is_empty());
    }

    #[test]
    fn flags_multiline_with_nbt_helper_chain() {
        let source =
            "Item.of('kubejs:sealed_ration_crate')\n    .withNBT(\n        { batch: 7 }\n    )";
        let findings = audit_source(source);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].1, "kubejs:sealed_ration_crate");
    }

    #[test]
    fn ignores_stateless_items_and_comments() {
        let source =
            "event.create('blank_scrip'); // Item.of('kubejs:blank_scrip', { serial: 1 })\n";
        assert!(audit_source(source).is_empty());
    }

    #[test]
    fn ignores_nbt_on_unlisted_items() {
        let source = "Item.of('minecraft:diamond', { display: 'rare' }).withNBT({ foo: 1 })";
        assert!(audit_source(source).is_empty());
    }

    #[test]
    fn reports_each_bulk_item_and_correct_line() {
        let source = "Item.of('kubejs:city_coin', { id: 1 });\nItem.of('kubejs:blank_scrip').withNBT({ id: 2 });";
        let findings = audit_source(source);
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].0, 1);
        assert_eq!(findings[1].0, 2);
    }

    #[test]
    fn canonical_manifest_builds_a_manifest_driven_lut() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|path| path.parent())
            .unwrap();
        let generated = super::build_lut_from_manifest(root).unwrap();
        assert!(generated.contains("FROM recipes_manifest.json"));
        assert!(generated.contains("const ITEM_ID_MAP"));
        assert!(generated.contains("new Int32Array"));
    }

    #[test]
    fn generated_lut_is_integer_indexed_and_frozen() {
        let generated = build_lut().unwrap();
        assert!(generated.contains("Object.freeze"));
        assert!(generated.contains("new Int32Array"));
        assert!(generated.contains("const LUT_KEYS"));
        assert!(generated.contains("const LUT_VALUES"));
        assert!(!generated.contains("inputKey +"));
        assert!(generated.contains("idA < 1 || idA > 1023"));
        assert!(generated.contains("idB < 0 || idB > 1023"));
        assert!(generated.contains("idC < 0 || idC > 1023"));
        assert!(!generated.contains("return 0;\\n  const key ="));
        assert!(generated.contains("return 0;\n  const key ="));
    }

    #[test]
    fn does_not_append_a_catalyst_twice_when_it_is_already_an_input() {
        let root = std::env::temp_dir().join(format!(
            "bureaucracy_lut_catalyst_dedup_{}",
            std::process::id()
        ));
        let manifest_dir = root.join("config/bureaucracy");
        std::fs::create_dir_all(&manifest_dir).unwrap();
        let manifest = r#"{
            "schema_version": 1,
            "recipes": [{
                "id": "executive_fuel",
                "inputs": [
                    "kubejs:provincial_tribute",
                    "kubejs:sovereign_ceo_decree",
                    "kubejs:city_coin"
                ],
                "catalyst": "kubejs:sovereign_ceo_decree",
                "outputs": ["kubejs:solid_fuel_pallet"]
            }]
        }"#;
        std::fs::write(manifest_dir.join("recipes_manifest.json"), manifest).unwrap();

        let generated = super::build_lut_from_manifest(&root).unwrap();
        assert!(generated.contains("kubejs:provincial_tribute"));
        assert!(generated.contains("kubejs:sovereign_ceo_decree"));
        assert!(generated.contains("kubejs:city_coin"));
        assert!(generated.contains("kubejs:solid_fuel_pallet"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn appends_a_distinct_catalyst_to_the_lut_inputs() {
        let root = std::env::temp_dir().join(format!(
            "bureaucracy_lut_catalyst_append_{}",
            std::process::id()
        ));
        let manifest_dir = root.join("config/bureaucracy");
        std::fs::create_dir_all(&manifest_dir).unwrap();
        let manifest = r#"{
            "schema_version": 1,
            "recipes": [{
                "id": "permitted_brass",
                "inputs": ["minecraft:copper_ingot", "create:zinc_ingot"],
                "catalyst": "kubejs:brass_permit",
                "outputs": ["2x create:brass_ingot", "kubejs:brass_permit"]
            }]
        }"#;
        std::fs::write(manifest_dir.join("recipes_manifest.json"), manifest).unwrap();

        let generated = super::build_lut_from_manifest(&root).unwrap();
        assert!(generated.contains("minecraft:copper_ingot"));
        assert!(generated.contains("create:zinc_ingot"));
        assert!(generated.contains("kubejs:brass_permit"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
