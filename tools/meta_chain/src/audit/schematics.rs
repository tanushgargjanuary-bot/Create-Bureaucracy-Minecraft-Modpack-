use super::ToolResult;
use flate2::read::GzDecoder;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::Path;
use walkdir::WalkDir;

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

pub(super) fn check_schematic_footprints(repo_root: &Path) -> ToolResult<usize> {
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

#[cfg(test)]
mod tests {
    use super::{parse_nbt_document, validate_structure_nbt};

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
    fn structure_nbt_rejects_oversized_footprint() {
        let bytes = structure_nbt_fixture([33, 1, 1], &[([0, 0, 0], 0)], 3465, 0);
        assert!(validate_structure_nbt(&bytes).is_err());
    }

    #[test]
    fn nbt_parser_rejects_malformed_root_trailing_bytes_and_truncation() {
        assert!(parse_nbt_document(&[]).is_err());
        assert!(parse_nbt_document(&[1, 0, 0, 0]).is_err());

        let mut with_trailing = vec![10, 0, 0, 0, 0xFF];
        assert!(parse_nbt_document(&with_trailing).is_err());
        with_trailing.pop();
        assert!(parse_nbt_document(&with_trailing).is_ok());

        // Unsupported tag type 99 inside root compound
        let bad_tag = [10, 0, 0, 99, 0, 0, 0];
        assert!(parse_nbt_document(&bad_tag).is_err());

        // Duplicate key inside root compound
        let dup_key = [10, 0, 0, 1, 0, 1, b'a', 1, 1, 0, 1, b'a', 2, 0];
        assert!(parse_nbt_document(&dup_key).is_err());

        // Non-empty TAG_End list
        let bad_list = [10, 0, 0, 9, 0, 1, b'l', 0, 0, 0, 0, 1, 0];
        assert!(parse_nbt_document(&bad_list).is_err());

        // Negative collection length in IntArray
        let neg_len = [10, 0, 0, 11, 0, 1, b'i', 0xFF, 0xFF, 0xFF, 0xFF, 0];
        assert!(parse_nbt_document(&neg_len).is_err());
    }

    #[test]
    fn nbt_parser_rejects_nesting_depth_above_64() {
        let mut deep = vec![10, 0, 0];
        for _ in 0..65 {
            deep.extend_from_slice(&[10, 0, 1, b'x']);
        }
        deep.extend(std::iter::repeat_n(0, 66));
        assert!(parse_nbt_document(&deep).is_err());
    }
}
