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
