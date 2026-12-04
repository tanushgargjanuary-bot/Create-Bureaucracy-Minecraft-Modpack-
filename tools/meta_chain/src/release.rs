use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use sha2::Sha512;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

type ToolResult<T> = Result<T, Box<dyn Error + Send + Sync>>;
const RELEASE_DIRS: [&str; 4] = ["config", "kubejs", "resourcepacks", "schematics"];
const PACK_VERSION: &str = "1.0.0-rc2";

#[derive(Clone)]
pub(crate) struct LocalMod {
    filename: String,
    sha1: String,
    sha512: String,
    size: u64,
    source: PathBuf,
}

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

fn stage_overrides(repo_root: &Path, destination: &Path) -> ToolResult<()> {
    fs::create_dir_all(destination)?;
    for directory in RELEASE_DIRS {
        copy_tree(&repo_root.join(directory), &destination.join(directory))?;
    }
    Ok(())
}

fn replace_directory(staging: &Path, final_path: &Path) -> ToolResult<()> {
    let backup = final_path.with_extension("previous");
    if backup.exists() {
        fs::remove_dir_all(&backup)?;
    }
    if final_path.exists() {
        fs::rename(final_path, &backup)?;
    }
    if let Err(error) = fs::rename(staging, final_path) {
        if backup.exists() {
            let _ = fs::rename(&backup, final_path);
        }
        return Err(error.into());
    }
    if backup.exists() {
        fs::remove_dir_all(backup)?;
    }
    Ok(())
}

fn hash_file(path: &Path) -> ToolResult<LocalMod> {
    let mut file = File::open(path)?;
    let mut sha1 = Sha1::new();
    let mut sha512 = Sha512::new();
    let mut size = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        sha1.update(&buffer[..read]);
        sha512.update(&buffer[..read]);
        size = size.checked_add(read as u64).ok_or("JAR size overflow")?;
    }
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("non-UTF8 JAR filename: {}", path.display()))?
        .to_owned();
    Ok(LocalMod {
        filename,
        sha1: format!("{:x}", sha1.finalize()),
        sha512: format!("{:x}", sha512.finalize()),
        size,
        source: path.to_path_buf(),
    })
}

pub(crate) fn require_installed_mods(mods_dir: Option<&Path>) -> ToolResult<Vec<LocalMod>> {
    let directory = mods_dir.ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "release staging requires an explicit installed mods directory containing at least one JAR",
        )
    })?;
    if !directory.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "installed mods path is not a directory: {}",
                directory.display()
            ),
        )
        .into());
    }
    let mods = collect_mods(Some(directory))?;
    if mods.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "release staging refused: no installed mod JARs found in {}",
                directory.display()
            ),
        )
        .into());
    }
    Ok(mods)
}

fn collect_mods(mods_dir: Option<&Path>) -> ToolResult<Vec<LocalMod>> {
    let Some(directory) = mods_dir else {
        return Ok(Vec::new());
    };
    if !directory.exists() {
        return Ok(Vec::new());
    }
    if !directory.is_dir() {
        return Err(format!("mods path is not a directory: {}", directory.display()).into());
    }
    let mut jars = Vec::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("jar"))
                .unwrap_or(false)
        {
            jars.push(path);
        }
    }
    jars.sort();
    jars.iter().map(|path| hash_file(path)).collect()
}

fn resolve_modrinth_files(mods: &[LocalMod]) -> ToolResult<HashMap<String, Value>> {
    if mods.is_empty() {
        return Ok(HashMap::new());
    }

    let hashes: Vec<String> = mods.iter().map(|item| item.sha512.clone()).collect();
    let request = json!({ "hashes": hashes, "algorithm": "sha512" });
    let response = ureq::post("https://api.modrinth.com/v2/version_files")
        .set("Content-Type", "application/json")
        .set(
            "User-Agent",
            "Create-Bureaucracy/1.0.0-rc2 (release-packager)",
        )
        .send_json(request)
        .map_err(|error| format!("Modrinth hash lookup failed: {error}"))?;
    let payload: Value = response.into_json()?;
    index_remote_files(&payload)
}

fn index_remote_files(payload: &Value) -> ToolResult<HashMap<String, Value>> {
    let versions = payload
        .as_object()
        .ok_or("Modrinth /version_files response was not a JSON object")?;
    let mut by_hash = HashMap::new();
    for version in versions.values() {
        let Some(files) = version.get("files").and_then(Value::as_array) else {
            continue;
        };
        for remote_file in files {
            let Some(hash) = remote_file
                .get("hashes")
                .and_then(|v| v.get("sha512"))
                .and_then(Value::as_str)
            else {
                continue;
            };
            by_hash.insert(hash.to_ascii_lowercase(), remote_file.clone());
        }
    }
    Ok(by_hash)
}

fn is_safe_modrinth_jar_filename(filename: &str) -> bool {
    if filename.is_empty()
        || filename.trim() != filename
        || filename.ends_with('.')
        || filename.ends_with(' ')
        || !filename.to_ascii_lowercase().ends_with(".jar")
        || filename.chars().any(|character| {
            character.is_control()
                || matches!(
                    character,
                    '/' | '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*'
                )
        })
    {
        return false;
    }

    let stem = filename
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    !(matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9')))
}

fn stage_modrinth_mods(mods: &[LocalMod], overrides: &Path) -> ToolResult<Vec<Value>> {
    let resolved = resolve_modrinth_files(mods)?;
    stage_modrinth_mods_with_index(mods, overrides, &resolved)
}

fn stage_modrinth_mods_with_index(
    mods: &[LocalMod],
    overrides: &Path,
    resolved: &HashMap<String, Value>,
) -> ToolResult<Vec<Value>> {
    let mods_override = overrides.join("mods");
    let mut index_files = Vec::new();
    let mut output_names = HashSet::new();

    for local in mods {
        if let Some(remote) = resolved.get(&local.sha512) {
            let remote_name = remote
                .get("filename")
                .and_then(Value::as_str)
                .unwrap_or(&local.filename);
            if !is_safe_modrinth_jar_filename(remote_name) {
                return Err(format!(
                    "unsafe Modrinth filename returned for {}: {}",
                    local.filename, remote_name
                )
                .into());
            }
            if !output_names.insert(remote_name.to_ascii_lowercase()) {
                return Err(format!("duplicate Modrinth output filename: {}", remote_name).into());
            }
            let url = remote.get("url").and_then(Value::as_str).ok_or_else(|| {
                format!(
                    "Modrinth hash match for {} has no download URL",
                    local.filename
                )
            })?;
            let size = remote
                .get("size")
                .and_then(Value::as_u64)
                .unwrap_or(local.size);
            index_files.push(json!({
                "path": format!("mods/{}", remote_name),
                "hashes": { "sha1": local.sha1, "sha512": local.sha512 },
                "downloads": [url],
                "fileSize": size
            }));
            println!("[Modrinth] Resolved {} via SHA-512", local.filename);
        } else {
            if !is_safe_modrinth_jar_filename(&local.filename) {
                return Err(format!(
                    "unsafe local mod filename for cross-platform packaging: {}",
                    local.filename
                )
                .into());
            }
            if !output_names.insert(local.filename.to_ascii_lowercase()) {
                return Err(format!("duplicate fallback mod filename: {}", local.filename).into());
            }
            fs::create_dir_all(&mods_override)?;
            fs::copy(&local.source, mods_override.join(&local.filename))?;
            println!(
                "[Modrinth] No hash match; bundled {} in overrides/mods/",
                local.filename
            );
        }
    }
    Ok(index_files)
}

pub(crate) fn run_with_mods(repo_root: &Path, mods: Vec<LocalMod>) -> ToolResult<PathBuf> {
    println!(
        "[Release] Found {} local mod JAR(s) for Modrinth resolution.",
        mods.len()
    );

    let dist_root = repo_root.join("dist");
    fs::create_dir_all(&dist_root)?;
    for directory in RELEASE_DIRS {
        let source = repo_root.join(directory);
        if !source.is_dir() {
            return Err(format!(
                "required release directory is missing: {}",
                source.display()
            )
            .into());
        }
    }

    for (name, platform) in [("curseforge", "curseforge"), ("modrinth", "modrinth")] {
        let final_path = dist_root.join(name);
        let staging = dist_root.join(format!(".{name}.tmp"));
        if staging.exists() {
            fs::remove_dir_all(&staging)?;
        }
        fs::create_dir_all(&staging)?;
        let overrides = staging.join("overrides");
        stage_overrides(repo_root, &overrides)?;

        if platform == "curseforge" {
            // CurseForge requires projectID/fileID pairs. They cannot be
            // inferred from Modrinth hashes, so the manifest remains explicit
            // about unresolved dependencies rather than inventing identifiers.
            let manifest = json!({
                "minecraft": {
                    "version": "1.20.1",
                    "modLoaders": [{ "id": "forge-47.3.0", "primary": true }]
                },
                "manifestType": "minecraftModpack",
                "manifestVersion": 1,
                "name": "Create: Bureaucracy",
                "version": PACK_VERSION,
                "author": "Create: Bureaucracy",
                "files": [],
                "overrides": "overrides"
            });
            fs::write(
                staging.join("manifest.json"),
                serde_json::to_vec_pretty(&manifest)?,
            )?;
        } else {
            let index_files = stage_modrinth_mods(&mods, &overrides)?;
            let index = json!({
                "formatVersion": 1,
                "game": "minecraft",
                "versionId": PACK_VERSION,
                "name": "Create: Bureaucracy",
                "summary": "Forge 1.20.1 Create automation and bureaucracy progression modpack.",
                "files": index_files,
                "dependencies": {
                    "minecraft": "1.20.1",
                    "forge": "47.3.0"
                }
            });
            fs::write(
                staging.join("modrinth.index.json"),
                serde_json::to_vec_pretty(&index)?,
            )?;
        }
        replace_directory(&staging, &final_path)?;
    }

    let release_root = dist_root.join("Create-Bureaucracy-release");
    let staging_root = dist_root.join(".Create-Bureaucracy-release.tmp");
    if staging_root.exists() {
        fs::remove_dir_all(&staging_root)?;
    }
    fs::create_dir_all(&staging_root)?;
    stage_overrides(repo_root, &staging_root)?;
    let metadata = json!({
        "pack_name": "Create: Bureaucracy",
        "version": PACK_VERSION,
        "minecraft": "1.20.1",
        "forge_loader_spec": "Forge 47.3.0",
        "included_directories": RELEASE_DIRS,
        "mod_jars_scanned": mods.len(),
        "excluded_dev_world_directories": [".git", "build", "dist", "tools", "target", "world", "world_nether", "world_the_end", "saves", "logs", "crash-reports", "screenshots"],
        "packaging_note": "Generic staging contains config, KubeJS scripts/assets, resource packs and generated structural layout templates. Mod binaries are handled by platform-specific export logic."
    });
    fs::write(
        staging_root.join("modpack_release_manifest.json"),
        serde_json::to_vec_pretty(&metadata)?,
    )?;
    replace_directory(&staging_root, &release_root)?;

    println!(
        "[Release] CurseForge package: {}",
        dist_root.join("curseforge").display()
    );
    println!(
        "[Release] Modrinth package: {}",
        dist_root.join("modrinth").display()
    );
    Ok(dist_root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn failed_release_directory_activation_restores_previous_package() {
        let root = std::env::temp_dir().join(format!(
            "bureaucracy_replace_failure_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let final_path = root.join("package");
        fs::create_dir_all(&final_path).unwrap();
        fs::write(final_path.join("marker.txt"), b"previous-package").unwrap();

        // A missing staging directory forces the activation rename to fail
        // after the current package has been moved to its rollback location.
        let error = replace_directory(&root.join("missing-staging"), &final_path)
            .expect_err("activation must fail when staging is absent");
        assert!(!error.to_string().is_empty());
        assert_eq!(
            fs::read(final_path.join("marker.txt")).unwrap(),
            b"previous-package"
        );
        assert!(!final_path.with_extension("previous").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn successful_release_directory_activation_replaces_previous_package() {
        let root = std::env::temp_dir().join(format!(
            "bureaucracy_replace_success_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let final_path = root.join("package");
        let staging = root.join("staging");
        fs::create_dir_all(&final_path).unwrap();
        fs::create_dir_all(&staging).unwrap();
        fs::write(final_path.join("marker.txt"), b"old-package").unwrap();
        fs::write(staging.join("marker.txt"), b"new-package").unwrap();

        replace_directory(&staging, &final_path).unwrap();

        assert_eq!(
            fs::read(final_path.join("marker.txt")).unwrap(),
            b"new-package"
        );
        assert!(!final_path.with_extension("previous").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn release_tree_copy_refuses_to_follow_symlinks() {
        use std::os::unix::fs::symlink;

        let root = std::env::temp_dir().join(format!(
            "bureaucracy_symlink_copy_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let source = root.join("source");
        let external = root.join("external");
        let destination = root.join("destination");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&external).unwrap();
        fs::write(external.join("secret.txt"), b"outside-tree").unwrap();
        symlink(&external, source.join("external-link")).unwrap();

        let result = copy_tree(&source, &destination);
        assert!(result.is_err());
        assert!(!destination.join("external-link/secret.txt").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn release_staging_requires_an_explicit_mods_directory() {
        let error = require_installed_mods(None)
            .err()
            .expect("missing mods directory must be rejected")
            .to_string();
        assert!(error.contains("requires an explicit installed mods directory"));
    }

    #[test]
    fn release_staging_rejects_an_empty_mods_directory() {
        let directory = std::env::temp_dir().join(format!(
            "bureaucracy_empty_mods_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let error = require_installed_mods(Some(&directory))
            .err()
            .expect("empty mods directory must be rejected")
            .to_string();
        assert!(error.contains("no installed mod JARs found"));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn hashes_local_jar_bytes_with_sha1_and_sha512() {
        let path =
            std::env::temp_dir().join(format!("bureaucracy_hash_test_{}.jar", std::process::id()));
        fs::write(&path, b"abc").unwrap();
        let hashed = hash_file(&path).unwrap();
        assert_eq!(hashed.sha1, "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(hashed.sha512, "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_unsafe_cross_platform_modrinth_jar_filenames() {
        let unsafe_names = [
            "../escape.jar",
            "..\\escape.jar",
            "C:escape.jar",
            "folder:stream.jar",
            "CON.jar",
            "nul.JAR",
            "COM1.jar",
            "LPT9.jar",
            "payload.txt",
            "trailing-dot.jar.",
            "trailing-space.jar ",
            "line\nfeed.jar",
            "question?.jar",
            "pipe|name.jar",
            "quote\"name.jar",
            "angle<name.jar",
            "star*name.jar",
        ];
        for name in unsafe_names {
            assert!(
                !is_safe_modrinth_jar_filename(name),
                "unsafe remote filename was accepted: {name:?}"
            );
        }
        assert!(is_safe_modrinth_jar_filename(
            "create-6.0.8-forge-1.20.1.jar"
        ));
        assert!(is_safe_modrinth_jar_filename("mod with spaces.jar"));
    }

    #[test]
    fn remote_filename_traversal_is_rejected_before_copy() {
        let local = LocalMod {
            filename: "local-mod.jar".to_owned(),
            sha1: "sha1".to_owned(),
            sha512: "sha512".to_owned(),
            size: 10,
            source: PathBuf::new(),
        };
        let resolved = HashMap::from([(
            "sha512".to_owned(),
            json!({
                "filename": "../outside.jar",
                "url": "https://cdn.modrinth.com/outside.jar",
                "size": 10
            }),
        )]);
        let root = std::env::temp_dir().join(format!(
            "bureaucracy_modrinth_path_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let result = stage_modrinth_mods_with_index(&[local], &root.join("overrides"), &resolved);
        assert!(result.is_err());
        assert!(!root.join("outside.jar").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn case_insensitive_duplicate_remote_filenames_are_rejected() {
        let mods = vec![
            LocalMod {
                filename: "first.jar".to_owned(),
                sha1: "sha1-a".to_owned(),
                sha512: "sha512-a".to_owned(),
                size: 1,
                source: PathBuf::new(),
            },
            LocalMod {
                filename: "second.jar".to_owned(),
                sha1: "sha1-b".to_owned(),
                sha512: "sha512-b".to_owned(),
                size: 1,
                source: PathBuf::new(),
            },
        ];
        let resolved = HashMap::from([
            (
                "sha512-a".to_owned(),
                json!({
                    "filename": "same-mod.jar",
                    "url": "https://cdn.modrinth.com/a.jar",
                    "size": 1
                }),
            ),
            (
                "sha512-b".to_owned(),
                json!({
                    "filename": "SAME-MOD.JAR",
                    "url": "https://cdn.modrinth.com/b.jar",
                    "size": 1
                }),
            ),
        ]);
        let root = std::env::temp_dir().join(format!(
            "bureaucracy_modrinth_duplicate_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let result = stage_modrinth_mods_with_index(&mods, &root.join("overrides"), &resolved);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("duplicate Modrinth output filename"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn unresolved_modrinth_hashes_are_copied_to_local_overrides() {
        let root = std::env::temp_dir().join(format!(
            "bureaucracy_modrinth_fallback_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let source = root.join("source.jar");
        fs::write(&source, b"local-jar-bytes").unwrap();
        let local = hash_file(&source).unwrap();
        let overrides = root.join("overrides");
        let index_files =
            stage_modrinth_mods_with_index(&[local], &overrides, &HashMap::new()).unwrap();
        assert!(index_files.is_empty());
        assert_eq!(
            fs::read(overrides.join("mods/source.jar")).unwrap(),
            b"local-jar-bytes"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn unsafe_local_fallback_filename_is_rejected() {
        let root = std::env::temp_dir().join(format!(
            "bureaucracy_modrinth_unsafe_local_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let source = root.join("CON.jar");
        fs::write(&source, b"local-jar-bytes").unwrap();
        let mut local = hash_file(&source).unwrap();
        local.filename = "CON.jar".to_owned();
        let result =
            stage_modrinth_mods_with_index(&[local], &root.join("overrides"), &HashMap::new());
        assert!(result.is_err());
        assert!(!root.join("overrides/mods/CON.jar").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn indexes_modrinth_version_files_by_case_insensitive_sha512() {
        let payload = json!({
            "requested-sha512": {
                "files": [{
                    "filename": "example-mod.jar",
                    "hashes": { "sha512": "ABCD1234" },
                    "url": "https://cdn.modrinth.com/example-mod.jar",
                    "size": 1234
                }]
            }
        });
        let indexed = index_remote_files(&payload).unwrap();
        assert_eq!(indexed["abcd1234"]["filename"], "example-mod.jar");
        assert_eq!(indexed["abcd1234"]["size"], 1234);
    }

    #[test]
    fn empty_modrinth_hash_response_is_a_valid_empty_object() {
        let indexed = index_remote_files(&json!({})).unwrap();
        assert!(indexed.is_empty());
    }

    #[test]
    fn non_object_modrinth_hash_response_is_rejected() {
        assert!(index_remote_files(&json!([])).is_err());
    }
}
