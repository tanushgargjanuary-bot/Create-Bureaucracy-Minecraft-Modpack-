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
        if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
        fs::copy(source, destination)?;
    } else {
        return Err(format!("unsupported filesystem entry: {}", source.display()).into());
    }
    Ok(())
}

fn stage_overrides(repo_root: &Path, destination: &Path) -> ToolResult<()> {
    fs::create_dir_all(destination)?;
    for directory in RELEASE_DIRS {
        copy_tree(&repo_root.join(directory), &destination.join(directory))?;
    }
    Ok(())
}

fn replace_directory(staging: &Path, final_path: &Path) -> ToolResult<()> {
    let backup = final_path.with_extension("previous");
    if backup.exists() { fs::remove_dir_all(&backup)?; }
    if final_path.exists() { fs::rename(final_path, &backup)?; }
    if let Err(error) = fs::rename(staging, final_path) {
        if backup.exists() { let _ = fs::rename(&backup, final_path); }
        return Err(error.into());
    }
    if backup.exists() { fs::remove_dir_all(backup)?; }
    Ok(())
}

pub fn run(repo_root: &Path) -> ToolResult<PathBuf> {
    let dist_root = repo_root.join("dist");
    fs::create_dir_all(&dist_root)?;
    for directory in RELEASE_DIRS {
        let source = repo_root.join(directory);
        if !source.is_dir() {
            return Err(format!("required release directory is missing: {}", source.display()).into());
        }
    }

    // Build both launcher-specific layouts in temporary directories, then swap.
    for (name, platform) in [("curseforge", "curseforge"), ("modrinth", "modrinth")] {
        let final_path = dist_root.join(name);
        let staging = dist_root.join(format!(".{name}.tmp"));
        if staging.exists() { fs::remove_dir_all(&staging)?; }
        fs::create_dir_all(&staging)?;
        stage_overrides(repo_root, &staging.join("overrides"))?;

        if platform == "curseforge" {
            let manifest = json!({
                "minecraft": {
                    "version": "1.20.1",
                    " modLoaders": [],
                    "modLoaders": [{ "id": "forge-47.3.0", "primary": true }]
                },
                "manifestType": "minecraftModpack",
                "manifestVersion": 1,
                "name": "Create: Bureaucracy",
                "version": "1.0.0-rc1",
                "author": "Create: Bureaucracy",
                "files": [],
                "overrides": "overrides"
            });
            fs::write(staging.join("manifest.json"), serde_json::to_vec_pretty(&manifest)?)?;
        } else {
            let index = json!({
                "formatVersion": 1,
                "game": "minecraft",
                "versionId": "1.0.0-rc1",
                "name": "Create: Bureaucracy",
                "summary": "Forge 1.20.1 Create automation and bureaucracy progression modpack.",
                "files": [],
                "dependencies": {
                    "minecraft": "1.20.1",
                    "forge": "47.3.0"
                }
            });
            fs::write(staging.join("modrinth.index.json"), serde_json::to_vec_pretty(&index)?)?;
        }
        replace_directory(&staging, &final_path)?;
    }

    // Keep the original generic staging layout for existing developer workflows.
    let release_root = dist_root.join("Create-Bureaucracy-release");
    let staging_root = dist_root.join(".Create-Bureaucracy-release.tmp");
    if staging_root.exists() { fs::remove_dir_all(&staging_root)?; }
    fs::create_dir_all(&staging_root)?;
    stage_overrides(repo_root, &staging_root)?;
    let metadata = json!({
        "pack_name": "Create: Bureaucracy",
        "version": "1.0.0-rc1",
        "minecraft": "1.20.1",
        "forge_loader_spec": "Forge 47.3.0",
        "included_directories": RELEASE_DIRS,
        "excluded_dev_world_directories": [".git", "build", "dist", "tools", "target", "world", "world_nether", "world_the_end", "saves", "logs", "crash-reports", "screenshots"],
        "packaging_note": "Staging contains config, KubeJS scripts/assets, resource packs and generated schematics. Mod binaries and launcher metadata are distributed separately."
    });
    fs::write(staging_root.join("modpack_release_manifest.json"), serde_json::to_vec_pretty(&metadata)?)?;
    replace_directory(&staging_root, &release_root)?;

    println!("[Release] CurseForge package: {}", dist_root.join("curseforge").display());
    println!("[Release] Modrinth package: {}", dist_root.join("modrinth").display());
    Ok(dist_root)
}
