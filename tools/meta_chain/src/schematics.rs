use flate2::write::GzEncoder;
use flate2::Compression;
use serde_json::Value;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

type ToolResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

const SMART_HALT_COMMISSIONING_STANDARD: &str = r#"## Smart Halt commissioning standard

Every printed factory template is a placement scaffold, not a live-certified contraption. After printing, commission the panel as follows:

1. Configure the Stockpile Switch against the output Item Vault to stop production at **95% capacity**.
2. Wire its signal to the Clutch so the production drive disengages when the stop threshold is reached.
3. Configure the restart threshold to **75% capacity** so production resumes only after sufficient space is available.
4. Pair the Display Link with the Display Board and configure the exact full-output warning text: **!! OUTPUT FULL !!**.
5. Test both transitions with a controlled fill/drain cycle. Verify the Clutch disengages at 95%, remains halted through the hysteresis band, and re-engages at 75%.

The generated NBT includes the Item Vault, Stockpile Switch, Clutch, Display Link and Display Board blocks as placement markers. It does not encode block-entity filters, threshold settings, text configuration, redstone connections or live machine state. Those remain manual commissioning and in-game acceptance work."#;

// Generates standard Minecraft structure-format NBT files named
// "Structural Layout Templates": 16x16 single-chunk or 32x32 2x2-chunk
// footprints with block palettes and machine-placement markers. These are
// layout templates, not pre-configured Create contraptions. After printing,
// builders must pair the Display Link with the intended Display Board and
// configure/test Stockpile Switch stop/resume thresholds at 95% / 75%.
// Redstone wiring and machine block-entity state are deliberately not encoded.

struct NbtWriter<W: Write> {
    out: W,
}
impl<W: Write> NbtWriter<W> {
    fn new(out: W) -> Self {
        Self { out }
    }
    fn byte(&mut self, value: u8) -> io::Result<()> {
        self.out.write_all(&[value])
    }
    fn short(&mut self, value: u16) -> io::Result<()> {
        self.out.write_all(&value.to_be_bytes())
    }
    fn int(&mut self, value: i32) -> io::Result<()> {
        self.out.write_all(&value.to_be_bytes())
    }
    fn string_raw(&mut self, value: &str) -> io::Result<()> {
        let bytes = value.as_bytes();
        self.short(
            u16::try_from(bytes.len())
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NBT string too long"))?,
        )?;
        self.out.write_all(bytes)
    }
    fn named(&mut self, tag: u8, name: &str) -> io::Result<()> {
        self.byte(tag)?;
        self.string_raw(name)
    }
    fn int_tag(&mut self, name: &str, value: i32) -> io::Result<()> {
        self.named(3, name)?;
        self.int(value)
    }
    fn string_tag(&mut self, name: &str, value: &str) -> io::Result<()> {
        self.named(8, name)?;
        self.string_raw(value)
    }
    fn int_array(&mut self, name: &str, values: &[i32]) -> io::Result<()> {
        self.named(11, name)?;
        self.int(
            i32::try_from(values.len())
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NBT array too long"))?,
        )?;
        for value in values {
            self.int(*value)?;
        }
        Ok(())
    }
    fn list_header(&mut self, name: &str, element_type: u8, length: usize) -> io::Result<()> {
        self.named(9, name)?;
        self.byte(element_type)?;
        self.int(
            i32::try_from(length)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NBT list too long"))?,
        )
    }
    fn end(&mut self) -> io::Result<()> {
        self.byte(0)
    }
}

#[derive(Clone)]
struct Block {
    name: String,
    pos: [i32; 3],
}

struct Blueprint {
    filename: &'static str,
    size: [i32; 3],
    machines: &'static [&'static str],
}

const BLUEPRINTS: [Blueprint; 9] = [
    Blueprint {
        filename: "ch1_kinetic_sawmill.nbt",
        size: [16, 6, 16],
        machines: &[
            "create:mechanical_saw",
            "create:andesite_casing",
            "create:shaft",
            "create:hand_crank",
        ],
    },
    Blueprint {
        filename: "ch2_smart_halt_bakery.nbt",
        size: [16, 6, 16],
        machines: &[
            "create:millstone",
            "create:encased_fan",
            "create:mechanical_press",
            "create:basin",
        ],
    },
    Blueprint {
        filename: "ch3_royal_mint.nbt",
        size: [16, 6, 16],
        machines: &[
            "create:mechanical_press",
            "create:deployer",
            "create:basin",
            "create:brass_casing",
        ],
    },
    Blueprint {
        filename: "ch4_steam_power_core.nbt",
        size: [16, 8, 16],
        machines: &[
            "create:steam_engine",
            "create:blaze_burner",
            "create:fluid_tank",
            "create:fluid_pipe",
        ],
    },
    Blueprint {
        filename: "ch5_automated_track_foundry.nbt",
        size: [16, 6, 16],
        machines: &[
            "create:mechanical_press",
            "create:deployer",
            "create:depot",
            "create:track",
        ],
    },
    Blueprint {
        filename: "ch6_freight_palletizer.nbt",
        size: [16, 6, 16],
        machines: &[
            "create:item_vault",
            "create:mechanical_press",
            "create:mechanical_crafter",
            "create:brass_casing",
        ],
    },
    Blueprint {
        filename: "ch7_alloy_pallet_plant.nbt",
        size: [16, 6, 16],
        machines: &[
            "create:item_vault",
            "create:mechanical_press",
            "create:basin",
            "create:brass_casing",
        ],
    },
    Blueprint {
        filename: "ch8_outpost_sleep_depot.nbt",
        size: [16, 6, 16],
        machines: &[
            "create:stockpile_switch",
            "create:redstone_link",
            "create:clutch",
            "create:item_vault",
        ],
    },
    Blueprint {
        filename: "ch9_capital_monument_array.nbt",
        size: [32, 10, 32],
        machines: &[
            "create:blaze_burner",
            "create:steam_engine",
            "create:item_vault",
            "create:mechanical_press",
        ],
    },
];

fn add(blocks: &mut Vec<Block>, name: &str, x: i32, y: i32, z: i32, size: [i32; 3]) {
    if x >= 0 && y >= 0 && z >= 0 && x < size[0] && y < size[1] && z < size[2] {
        blocks.push(Block {
            name: name.to_owned(),
            pos: [x, y, z],
        });
    }
}

fn build_blocks(blueprint: &Blueprint) -> Vec<Block> {
    let s = blueprint.size;
    let mut blocks = Vec::new();
    // Simple, chunk-aligned factory pad. Machine blocks are deliberately
    // arranged as a schematic Structural Layout Template; block-entity settings/wiring need
    // validation in the exact installed Create build before calling it live.
    for x in 0..s[0] {
        for z in 0..s[2] {
            add(&mut blocks, "minecraft:polished_andesite", x, 0, z, s);
        }
    }
    add(&mut blocks, "minecraft:brass_block", 0, 1, 0, s);
    add(&mut blocks, "minecraft:brass_block", s[0] - 1, 1, 0, s);
    add(&mut blocks, "minecraft:brass_block", 0, 1, s[2] - 1, s);
    add(
        &mut blocks,
        "minecraft:brass_block",
        s[0] - 1,
        1,
        s[2] - 1,
        s,
    );

    let machine_count = blueprint.machines.len().max(1);
    for (index, machine) in blueprint.machines.iter().enumerate() {
        let x = 2 + (index as i32 * 3).min(s[0] - 5);
        add(&mut blocks, machine, x, 1, 4, s);
    }

    // Standardized visible Smart Halt panel assembly: output vault, switch,
    // clutch, display link and board. This is a placement scaffold only.
    let hx = s[0] - 6;
    let hz = s[2] - 5;
    add(&mut blocks, "create:item_vault", hx, 1, hz, s);
    add(&mut blocks, "create:stockpile_switch", hx + 1, 1, hz, s);
    add(&mut blocks, "create:clutch", hx + 2, 1, hz, s);
    add(&mut blocks, "create:display_link", hx + 3, 1, hz, s);
    add(&mut blocks, "create:display_board", hx + 3, 2, hz, s);

    if blueprint.filename == "ch9_capital_monument_array.nbt" {
        for x in [4, 8, 12, 16, 20, 24, 28] {
            for z in [4, 8, 12, 16, 20, 24, 28] {
                add(&mut blocks, "create:blaze_burner", x, 1, z, s);
            }
        }
        add(&mut blocks, "create:steam_engine", 15, 2, 15, s);
    }
    let _ = machine_count;
    blocks
}

fn write_structure(path: &Path, blueprint: &Blueprint) -> ToolResult<()> {
    let blocks = build_blocks(blueprint);
    let mut palette = BTreeMap::<String, i32>::new();
    for block in &blocks {
        if !palette.contains_key(&block.name) {
            let next = i32::try_from(palette.len())?;
            palette.insert(block.name.clone(), next);
        }
    }
    let mut palette_entries: Vec<(String, i32)> = palette
        .iter()
        .map(|(name, id)| (name.clone(), *id))
        .collect();
    palette_entries.sort_by_key(|(_, id)| *id);

    let file = File::create(path)?;
    let gzip = GzEncoder::new(file, Compression::default());
    let mut nbt = NbtWriter::new(gzip);
    // Root TAG_Compound with an empty name (Minecraft structure NBT format).
    nbt.byte(10)?;
    nbt.string_raw("")?;
    nbt.int_tag("DataVersion", 3465)?;
    nbt.int_array("size", &blueprint.size)?;

    nbt.list_header("palette", 10, palette_entries.len())?;
    for (name, _) in &palette_entries {
        nbt.string_tag("Name", name)?;
        nbt.end()?;
    }

    nbt.list_header("blocks", 10, blocks.len())?;
    for block in &blocks {
        nbt.int_tag("state", palette[&block.name])?;
        nbt.int_array("pos", &block.pos)?;
        nbt.end()?;
    }
    nbt.list_header("entities", 10, 0)?;
    nbt.end()?;
    let gzip = nbt.out;
    gzip.finish()?;
    Ok(())
}

fn write_blueprint_manifest(repo_root: &Path, output: &Path) -> ToolResult<()> {
    let manifest_path = repo_root.join("config/bureaucracy/recipes_manifest.json");
    let manifest: Value = serde_json::from_str(&fs::read_to_string(manifest_path)?)?;
    let recipes = manifest
        .get("recipes")
        .and_then(Value::as_array)
        .ok_or("recipe manifest has no recipes array")?;
    let mut document = String::from("# Generated Blueprint Manifest\n\n");
    document.push_str("> Structural layout templates only. Create BlockEntity filters, stockpile thresholds, redstone wiring, and live physics are not encoded or certified by this generator. Footprints remain chunk-aligned per project rules.\n\n");
    document.push_str(SMART_HALT_COMMISSIONING_STANDARD);
    document.push_str("\n\n## Manifest recipes marked for schematic support\n\n");
    for recipe in recipes
        .iter()
        .filter(|recipe| recipe.get("build_schematic").and_then(Value::as_bool) == Some(true))
    {
        let id = recipe
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        let chapter = recipe.get("chapter").and_then(Value::as_u64).unwrap_or(0);
        let machine = recipe
            .get("machine")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        let inputs = recipe
            .get("inputs")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let outputs = recipe
            .get("outputs")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        document.push_str(&format!(
            "- **{id}** (Chapter {chapter}, {machine}) — Inputs: {inputs}; Outputs: {outputs}\n"
        ));
    }
    document.push_str("\n## Generated structural templates and block counts\n");
    for blueprint in &BLUEPRINTS {
        let blocks = build_blocks(blueprint);
        let mut counts = BTreeMap::<String, usize>::new();
        for block in &blocks {
            *counts.entry(block.name.clone()).or_default() += 1;
        }
        document.push_str(&format!(
            "\n### {} — {}x{}x{} ({} blocks)\n\n",
            blueprint.filename,
            blueprint.size[0],
            blueprint.size[1],
            blueprint.size[2],
            blocks.len()
        ));
        document.push_str("| Block | Count |\n|---|---:|\n");
        for (name, count) in counts {
            document.push_str(&format!("| {name} | {count} |\n"));
        }
    }
    fs::write(output.join("BLUEPRINT_MANIFEST.md"), document)?;
    Ok(())
}

pub fn generate_all(repo_root: &Path) -> ToolResult<PathBuf> {
    let output = repo_root.join("schematics");
    fs::create_dir_all(&output)?;
    for blueprint in &BLUEPRINTS {
        let path = output.join(blueprint.filename);
        write_structure(&path, blueprint)?;
        println!(
            "[Schematics] Generated {} ({}x{}x{} Structural Layout Template)",
            blueprint.filename, blueprint.size[0], blueprint.size[1], blueprint.size[2]
        );
    }
    write_blueprint_manifest(repo_root, &output)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::read::GzDecoder;
    use std::io::Read;

    #[test]
    fn emits_gzip_nbt_header_and_expected_version() {
        let dir =
            std::env::temp_dir().join(format!("bureaucracy_schematic_test_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.nbt");
        write_structure(&path, &BLUEPRINTS[0]).unwrap();
        let mut decoded = Vec::new();
        GzDecoder::new(File::open(&path).unwrap())
            .read_to_end(&mut decoded)
            .unwrap();
        assert_eq!(decoded[0], 10); // TAG_Compound
        assert!(decoded
            .windows(b"DataVersion".len())
            .any(|window| window == b"DataVersion"));
        assert!(decoded
            .windows(4)
            .any(|window| window == 3465i32.to_be_bytes()));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn all_blueprint_names_are_unique_and_chunk_aligned() {
        let mut names = std::collections::BTreeSet::new();
        for blueprint in &BLUEPRINTS {
            assert!(names.insert(blueprint.filename));
            assert!(blueprint.size[0] == 16 || blueprint.size[0] == 32);
            assert!(blueprint.size[2] == 16 || blueprint.size[2] == 32);
        }
        assert_eq!(BLUEPRINTS.len(), 9);
    }

    #[test]
    fn chapter_one_outpost_uses_a_single_chunk_footprint() {
        assert_eq!(BLUEPRINTS[0].filename, "ch1_kinetic_sawmill.nbt");
        assert_eq!(BLUEPRINTS[0].size, [16, 6, 16]);
    }

    #[test]
    fn every_blueprint_contains_the_smart_halt_placement_scaffold() {
        let required = [
            "create:item_vault",
            "create:stockpile_switch",
            "create:clutch",
            "create:display_link",
            "create:display_board",
        ];
        for blueprint in &BLUEPRINTS {
            let blocks = build_blocks(blueprint);
            for name in required {
                assert!(
                    blocks.iter().any(|block| block.name == name),
                    "{} is missing {name}",
                    blueprint.filename
                );
            }
        }
    }

    #[test]
    fn blueprint_blocks_are_in_bounds_and_have_unique_positions() {
        for blueprint in &BLUEPRINTS {
            let mut positions = std::collections::BTreeSet::new();
            for block in build_blocks(blueprint) {
                assert!(block.pos[0] >= 0 && block.pos[0] < blueprint.size[0]);
                assert!(block.pos[1] >= 0 && block.pos[1] < blueprint.size[1]);
                assert!(block.pos[2] >= 0 && block.pos[2] < blueprint.size[2]);
                assert!(
                    positions.insert(block.pos),
                    "{} contains duplicate block position {:?}",
                    blueprint.filename,
                    block.pos
                );
            }
        }
    }

    #[test]
    fn generated_blueprint_manifest_documents_exact_smart_halt_settings() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|path| path.parent())
            .unwrap();
        let dir = std::env::temp_dir().join(format!(
            "bureaucracy_blueprint_manifest_{}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();

        write_blueprint_manifest(repo_root, &dir).unwrap();
        let document = fs::read_to_string(dir.join("BLUEPRINT_MANIFEST.md")).unwrap();
        for required in [
            "95% capacity",
            "75% capacity",
            "!! OUTPUT FULL !!",
            "redstone connections",
            "manual commissioning",
        ] {
            assert!(
                document.contains(required),
                "manifest is missing {required}"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

}
