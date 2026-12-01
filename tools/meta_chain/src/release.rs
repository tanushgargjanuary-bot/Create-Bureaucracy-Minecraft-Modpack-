use serde_json::json;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

type ToolResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

const RELEASE_DIRS: [&str; 4] = ["config", "kubejs", "resourcepacks", "schematics"];

fn copy_tree(source: &Path, destination: &Path) -> ToolResult<()> {
    let metadata = fs::symlink_metadata(source)?;
    if metadata.file_type().is_symlink() {
        return Err(format!("refusing to package symlink: {}", source.display()).into());
    }
    if metadata.is_dir() {
        fs::create_dir_all(destination)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_tree(&entry.path(), &destination.join(entry.file_name()))?;
        }
    } else if metadata.is_file() {
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(source, destination)?;
    } else {
        return Err(format!("unsupported filesystem entry: {}", source.display()).into());
    }
    Ok(())
}

pub fn run(repo_root: &Path) -> ToolResult<PathBuf> {
    let dist_root = repo_root.join("dist");
    let release_root = dist_root.join("Create-Bureaucracy-release");
    let staging_root = dist_root.join(".Create-Bureaucracy-release.tmp");

    // Validate inputs before touching an existing package, then stage atomically.
    for directory in RELEASE_DIRS {
        let source = repo_root.join(directory);
        if !source.is_dir() {
            return Err(format!("required release directory is missing: {}", source.display()).into());
        }
    }
    if staging_root.exists() {
        fs::remove_dir_all(&staging_root)?;
    }
    fs::create_dir_all(&staging_root)?;

    for directory in RELEASE_DIRS {
        let source = repo_root.join(directory);
        copy_tree(&source, &staging_root.join(directory))?;
    }

    let manifest = json!({
        "pack_name": "Create: Bureaucracy",
        "version": "0.6.0-beta",
        "minecraft": "1.20.1",
        "forge_loader_spec": "Forge 47.x for Minecraft 1.20.1",
        "included_directories": RELEASE_DIRS,
        "excluded_dev_world_directories": [
            ".git",
            "build",
            "dist",
            "tools",
            "target",
            "world",
            "world_nether",
            "world_the_end",
            "saves",
            "logs",
            "crash-reports",
            "screenshots"
        ],
        "packaging_note": "Release staging contains config, KubeJS scripts/assets, resource packs, and schematics. Mod binaries and launcher metadata are distributed separately."
    });
    let manifest_path = staging_root.join("modpack_release_manifest.json");
    fs::write(manifest_path, serde_json::to_vec_pretty(&manifest)?)?;

    if release_root.exists() {
        fs::remove_dir_all(&release_root)?;
    }
    fs::rename(&staging_root, &release_root)?;
    println!("[Release] Staged clean release directory: {}", release_root.display());
    Ok(release_root)
}
