use image::{imageops::FilterType, GenericImageView};
use std::error::Error;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

type ToolResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

fn collect_pngs(root: &Path, files: &mut Vec<PathBuf>) -> ToolResult<()> {
    if !root.exists() {
        return Ok(());
    }

    for entry in WalkDir::new(root) {
        let entry = entry?;
        if entry.file_type().is_file()
            && entry
                .path()
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("png"))
                .unwrap_or(false)
        {
            files.push(entry.into_path());
        }
    }
    Ok(())
}

fn downscale(path: &Path) -> ToolResult<bool> {
    let image = image::open(path)?;
    let (width, height) = image.dimensions();
    if width <= 64 && height <= 64 {
        return Ok(false);
    }

    // Preserve aspect ratio while ensuring neither dimension exceeds 64px.
    let (new_width, new_height) = if width >= height {
        (64, ((height as u64 * 64) / width as u64).max(1) as u32)
    } else {
        (((width as u64 * 64) / height as u64).max(1) as u32, 64)
    };

    let resized = image::imageops::resize(&image, new_width, new_height, FilterType::Nearest);
    resized.save(path)?;
    println!("[VRAM Squasher] Downscaled: {}", path.display());
    Ok(true)
}

pub fn run(repo_root: &Path) -> ToolResult<()> {
    let mut files = Vec::new();
    collect_pngs(&repo_root.join("kubejs/assets"), &mut files)?;
    collect_pngs(&repo_root.join("resourcepacks"), &mut files)?;

    for path in files {
        downscale(&path)?;
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::downscale;
    use image::{GenericImageView, Rgba, RgbaImage};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

    fn fixture_path(label: &str) -> PathBuf {
        let id = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "bureaucracy-vram-{label}-{}-{id}.png",
            std::process::id()
        ))
    }

    #[test]
    fn landscape_resize_preserves_aspect_ratio() {
        let path = fixture_path("landscape");
        RgbaImage::from_pixel(128, 32, Rgba([10, 20, 30, 255]))
            .save(&path)
            .unwrap();

        assert!(downscale(&path).unwrap());
        let resized = image::open(&path).unwrap();
        assert_eq!(resized.dimensions(), (64, 16));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn portrait_resize_preserves_aspect_ratio() {
        let path = fixture_path("portrait");
        RgbaImage::from_pixel(32, 128, Rgba([10, 20, 30, 255]))
            .save(&path)
            .unwrap();

        assert!(downscale(&path).unwrap());
        let resized = image::open(&path).unwrap();
        assert_eq!(resized.dimensions(), (16, 64));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn resize_uses_nearest_neighbor_without_blending_source_colors() {
        let path = fixture_path("nearest");
        let mut source = RgbaImage::new(128, 64);
        for y in 0..64 {
            for x in 0..128 {
                let color = if x < 64 {
                    Rgba([255, 0, 0, 255])
                } else {
                    Rgba([0, 0, 255, 255])
                };
                source.put_pixel(x, y, color);
            }
        }
        source.save(&path).unwrap();

        assert!(downscale(&path).unwrap());
        let resized = image::open(&path).unwrap().to_rgba8();
        assert_eq!(resized.get_pixel(0, 0), &Rgba([255, 0, 0, 255]));
        assert_eq!(resized.get_pixel(63, 0), &Rgba([0, 0, 255, 255]));
        assert!(resized
            .pixels()
            .all(|pixel| *pixel == Rgba([255, 0, 0, 255])
                || *pixel == Rgba([0, 0, 255, 255])));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn images_already_within_bounds_are_not_rewritten() {
        let path = fixture_path("small");
        RgbaImage::from_pixel(48, 32, Rgba([1, 2, 3, 4]))
            .save(&path)
            .unwrap();
        let before = fs::read(&path).unwrap();

        assert!(!downscale(&path).unwrap());
        assert_eq!(fs::read(&path).unwrap(), before);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn extreme_aspect_ratios_never_exceed_the_64_pixel_limit() {
        for (width, height, expected) in [
            (10_000, 1, (64, 1)),
            (1, 10_000, (1, 64)),
        ] {
            let path = fixture_path("extreme");
            RgbaImage::from_pixel(width, height, Rgba([5, 6, 7, 255]))
                .save(&path)
                .unwrap();

            assert!(downscale(&path).unwrap());
            let dimensions = image::open(&path).unwrap().dimensions();
            assert_eq!(dimensions, expected);
            assert!(dimensions.0 <= 64 && dimensions.1 <= 64);
            fs::remove_file(path).unwrap();
        }
    }
}
