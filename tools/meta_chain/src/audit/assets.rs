use super::ToolResult;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

pub(super) fn check_png_textures(repo_root: &Path) -> ToolResult<usize> {
    let mut checked = 0usize;
    for root in [
        repo_root.join("kubejs/assets"),
        repo_root.join("resourcepacks"),
    ] {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
            let path = entry.path();
            if !entry.file_type().is_file()
                || path
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("png"))
                    != Some(true)
            {
                continue;
            }
            let (width, height) = image::image_dimensions(path)?;
            if width > 64 || height > 64 {
                return Err(format!(
                    "{}: texture is {}x{}; maximum is 64x64",
                    path.display(),
                    width,
                    height
                )
                .into());
            }
            checked += 1;
        }
    }
    Ok(checked)
}

pub(super) fn check_numeric_limits(repo_root: &Path) -> ToolResult<()> {
    for root in [repo_root.join("config"), repo_root.join("schematics")] {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
            let path = entry.path();
            if !entry.file_type().is_file() {
                continue;
            }
            let extension = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if !["json", "snbt", "toml", "md", "txt"].contains(&extension) {
                continue;
            }
            let source = fs::read_to_string(path)?;
            for line in source.lines() {
                for (key, limit) in [("maxBlocksMoved", 256u64), ("maxBogeyCount", 12u64)] {
                    if let Some((_, value)) = line.split_once(key) {
                        let digits = value.trim_start_matches(|c: char| !c.is_ascii_digit());
                        if let Some(number) = digits
                            .split(|c: char| !c.is_ascii_digit())
                            .next()
                            .filter(|s| !s.is_empty())
                        {
                            let parsed = number.parse::<u64>()?;
                            if parsed > limit {
                                return Err(format!(
                                    "{}: {key} value {parsed} exceeds {limit}",
                                    path.display()
                                )
                                .into());
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{check_numeric_limits, check_png_textures};
    use crate::audit::test_support::temp_dir;
    use image::{Rgba, RgbaImage};
    use std::fs;

    #[test]
    fn png_texture_check_enforces_64x64_boundary() {
        let root = temp_dir("bureaucracy_png_bounds_test");
        let textures = root.join("kubejs/assets/kubejs/textures/item");
        fs::create_dir_all(&textures).unwrap();

        let exact = textures.join("ok_64.png");
        RgbaImage::from_pixel(64, 64, Rgba([255, 255, 255, 255]))
            .save(&exact)
            .unwrap();
        assert_eq!(check_png_textures(&root).unwrap(), 1);

        let oversized = textures.join("too_big.png");
        RgbaImage::from_pixel(65, 16, Rgba([255, 255, 255, 255]))
            .save(&oversized)
            .unwrap();
        assert!(check_png_textures(&root).is_err());

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn numeric_limits_accepts_exact_bounds_and_rejects_excess() {
        let root = temp_dir("bureaucracy_numeric_limits_test");
        let config = root.join("config");
        fs::create_dir_all(&config).unwrap();

        fs::write(
            config.join("ok.toml"),
            "maxBlocksMoved = 256\nmaxBogeyCount = 12\n",
        )
        .unwrap();
        assert!(check_numeric_limits(&root).is_ok());

        fs::write(config.join("bad_blocks.json"), r#"{"maxBlocksMoved": 257}"#).unwrap();
        assert!(check_numeric_limits(&root).is_err());

        fs::remove_file(config.join("bad_blocks.json")).unwrap();
        fs::write(config.join("bad_bogey.md"), "maxBogeyCount: 13").unwrap();
        assert!(check_numeric_limits(&root).is_err());

        let _ = fs::remove_dir_all(root);
    }
}
