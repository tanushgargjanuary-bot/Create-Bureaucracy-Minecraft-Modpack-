use image::{Rgba, RgbaImage};
use std::error::Error;
use std::fs;
use std::path::Path;

type ToolResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

fn registered_item_ids(source: &str) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    let mut rest = source;
    let needle = "event.create('";
    while let Some(index) = rest.find(needle) {
        rest = &rest[index + needle.len()..];
        let Some(end) = rest.find('\'') else { break };
        let id = rest[..end].trim();
        if !id.is_empty() && !ids.iter().any(|existing| existing.as_str() == id) {
            ids.push(id.to_owned());
        }
        rest = &rest[end + 1..];
    }
    ids
}

fn colors(id: &str) -> (Rgba<u8>, Rgba<u8>) {
    let lower = id.to_ascii_lowercase();
    let base = if lower.contains("sovereign_ceo") || lower.contains("capital_monument") {
        [112, 116, 132, 255] // netherite / endgame steel
    } else if lower.contains("vp_council") || lower.contains("megalopolis") {
        [70, 145, 220, 255] // diamond
    } else if lower.contains("regional_governor") || lower.contains("metropolis") {
        [50, 160, 95, 255] // emerald
    } else if lower.contains("plant_director")
        || lower.contains("city_coin")
        || lower.contains("industrial_alloy")
    {
        [218, 166, 54, 255] // gold
    } else if lower.contains("dept_manager")
        || lower.contains("boiler_license")
        || lower.contains("railway_charter")
    {
        [166, 174, 184, 255] // iron
    } else {
        [190, 112, 62, 255] // copper
    };
    let dark = [
        (base[0] as f32 * 0.48) as u8,
        (base[1] as f32 * 0.48) as u8,
        (base[2] as f32 * 0.48) as u8,
        255,
    ];
    (Rgba(base), Rgba(dark))
}

fn put(image: &mut RgbaImage, x: i32, y: i32, color: Rgba<u8>) {
    if (0..16).contains(&x) && (0..16).contains(&y) {
        image.put_pixel(x as u32, y as u32, color);
    }
}

fn rect(image: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgba<u8>) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            put(image, x, y, color);
        }
    }
}

fn draw_icon(id: &str) -> RgbaImage {
    let mut image = RgbaImage::new(16, 16);
    let (base, dark) = colors(id);
    let lower = id.to_ascii_lowercase();

    if lower.contains("coin") {
        for y in 2..14 {
            for x in 2..14 {
                let dx = x - 7;
                let dy = y - 7;
                let distance = dx * dx + dy * dy;
                if distance <= 34 {
                    put(&mut image, x, y, if distance >= 25 { dark } else { base });
                }
            }
        }
        rect(&mut image, 7, 4, 8, 11, dark);
        rect(&mut image, 5, 6, 10, 7, dark);
    } else if lower.contains("crate") {
        rect(&mut image, 2, 3, 13, 12, dark);
        rect(&mut image, 3, 4, 12, 11, base);
        rect(&mut image, 7, 4, 8, 11, dark);
        rect(&mut image, 3, 7, 12, 8, dark);
    } else if lower.contains("pallet") {
        rect(&mut image, 2, 5, 13, 10, dark);
        rect(&mut image, 3, 5, 12, 8, base);
        rect(&mut image, 3, 10, 5, 12, dark);
        rect(&mut image, 7, 10, 8, 12, dark);
        rect(&mut image, 11, 10, 12, 12, dark);
    } else if lower.contains("badge") || lower.contains("seal") || lower.contains("core") {
        for y in 2i32..14 {
            for x in 2i32..14 {
                let distance = (x - 7).abs() + (y - 7).abs();
                if distance <= 6 {
                    put(&mut image, x, y, if distance == 6 { dark } else { base });
                }
            }
        }
        rect(&mut image, 7, 4, 8, 10, dark);
        rect(&mut image, 5, 6, 10, 7, dark);
    } else {
        // Charter, permit, license, warrant, commission, mandate, decree and edict
        // use a folded-document silhouette with a deterministic per-item seal mark.
        rect(&mut image, 3, 1, 12, 14, dark);
        rect(&mut image, 4, 2, 11, 13, base);
        rect(&mut image, 5, 4, 10, 4, dark);
        rect(&mut image, 5, 6, 10, 6, dark);
        rect(&mut image, 5, 8, 8, 8, dark);
        let hash = id
            .bytes()
            .fold(0x9E37_79B9u32, |acc, byte| acc.rotate_left(5) ^ byte as u32);
        for y in 0..3 {
            for x in 0..3 {
                if (hash >> (y * 3 + x)) & 1 == 1 {
                    put(&mut image, 8 + x, 9 + y, dark);
                }
            }
        }
    }

    image
}

pub fn generate_all(repo_root: &Path) -> ToolResult<usize> {
    let registry = fs::read_to_string(repo_root.join("kubejs/startup_scripts/01_custom_items.js"))?;
    let ids = registered_item_ids(&registry);
    let output = repo_root.join("kubejs/assets/kubejs/textures/item");
    fs::create_dir_all(&output)?;

    let mut generated = 0usize;
    for id in ids {
        let path = output.join(format!("{id}.png"));
        if path.exists() {
            continue;
        }
        draw_icon(&id).save(&path)?;
        generated += 1;
    }
    println!("[Assets] Generated {generated} missing 16x16 custom item icon(s).");
    Ok(generated)
}

#[cfg(test)]
mod tests {
    use super::{draw_icon, generate_all, registered_item_ids};
    use image::{Rgba, RgbaImage};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

    fn fixture_root(label: &str) -> PathBuf {
        let id = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "bureaucracy-assets-{label}-{}-{id}",
            std::process::id()
        ))
    }

    #[test]
    fn registry_parser_reads_each_item_once() {
        let source = "event.create('city_coin')\nevent.create('badge')\nevent.create('city_coin')";
        assert_eq!(
            registered_item_ids(source),
            vec!["city_coin".to_owned(), "badge".to_owned()]
        );
    }

    #[test]
    fn generator_writes_icons_for_registered_items() {
        let root = fixture_root("generate");
        let registry = root.join("kubejs/startup_scripts/01_custom_items.js");
        fs::create_dir_all(registry.parent().unwrap()).unwrap();
        fs::write(
            &registry,
            "event.create('fresh_charter')\nevent.create('fresh_coin')",
        )
        .unwrap();

        assert_eq!(generate_all(&root).unwrap(), 2);
        let output = root.join("kubejs/assets/kubejs/textures/item");
        for id in ["fresh_charter", "fresh_coin"] {
            let image = image::open(output.join(format!("{id}.png"))).unwrap();
            assert_eq!((image.width(), image.height()), (16, 16));
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn generator_preserves_authored_textures_and_fills_only_missing_icons() {
        let root = fixture_root("preserve");
        let registry = root.join("kubejs/startup_scripts/01_custom_items.js");
        let output = root.join("kubejs/assets/kubejs/textures/item");
        fs::create_dir_all(registry.parent().unwrap()).unwrap();
        fs::create_dir_all(&output).unwrap();
        fs::write(
            &registry,
            "event.create('authored_permit')\nevent.create('generated_permit')",
        )
        .unwrap();

        let authored = output.join("authored_permit.png");
        RgbaImage::from_pixel(16, 16, Rgba([12, 34, 56, 255]))
            .save(&authored)
            .unwrap();
        let original_bytes = fs::read(&authored).unwrap();

        assert_eq!(generate_all(&root).unwrap(), 1);
        assert_eq!(fs::read(&authored).unwrap(), original_bytes);
        assert!(output.join("generated_permit.png").is_file());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn generated_icons_are_transparent_16_by_16_png_sources() {
        let image = draw_icon("sovereign_ceo_decree");
        assert_eq!((image.width(), image.height()), (16, 16));
        assert_eq!(image.get_pixel(0, 0).0[3], 0);
        assert!(image.pixels().any(|pixel| pixel.0[3] == 255));
    }
}
