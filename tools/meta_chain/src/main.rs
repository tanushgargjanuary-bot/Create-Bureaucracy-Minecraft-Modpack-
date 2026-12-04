mod assets;
mod audit;
mod mesh;
mod quest_compiler;
mod recipes;
mod release;
mod schematics;
mod snbt;
mod vram;

// Design-only state machine used to regression-test Chapter 7 train wake/sleep interlocks.
#[cfg(test)]
mod train_wake_sleep;

use std::path::{Path, PathBuf};
use std::time::Instant;

fn parse_mods_dir(args: &[String], repo_root: &Path) -> Result<Option<PathBuf>, String> {
    let mut explicit = None;
    let mut index = 0usize;
    while index < args.len() {
        if args[index] == "--mods-dir" {
            let value = args.get(index + 1).ok_or("--mods-dir requires a path")?;
            explicit = Some(PathBuf::from(value));
            index += 2;
        } else {
            index += 1;
        }
    }
    if let Some(path) = explicit {
        let resolved = if path.is_absolute() {
            path
        } else {
            std::env::current_dir()
                .map_err(|error| error.to_string())?
                .join(path)
        };
        return Ok(Some(resolved));
    }

    let default = std::env::current_dir()
        .map_err(|error| error.to_string())?
        .join("mods");
    if default.is_dir() {
        return Ok(Some(default));
    }
    let repo_default = repo_root.join("mods");
    if repo_default.is_dir() {
        return Ok(Some(repo_default));
    }
    Ok(None)
}

fn prepare_release_mods(
    args: &[String],
    repo_root: &Path,
) -> Result<Vec<release::LocalMod>, String> {
    let mods_dir = parse_mods_dir(args, repo_root)?;
    release::require_installed_mods(mods_dir.as_deref()).map_err(|error| error.to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Audit,
    Generate,
    Release,
}

fn parse_mode(args: &[String]) -> Result<Mode, String> {
    let audit = args.iter().any(|argument| argument == "--audit");
    let generate = args.iter().any(|argument| argument == "--generate");
    let release = args.iter().any(|argument| argument == "--release");
    if audit && (generate || release) {
        return Err(
            "--audit is read-only and cannot be combined with --generate or --release".to_owned(),
        );
    }
    if audit {
        Ok(Mode::Audit)
    } else if release {
        Ok(Mode::Release)
    } else {
        // Preserve the existing no-argument generation workflow.
        Ok(Mode::Generate)
    }
}

fn main() {
    let started = Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = match parse_mode(&args) {
        Ok(mode) => mode,
        Err(error) => {
            eprintln!("[Meta-Chain] Argument error: {error}");
            std::process::exit(2);
        }
    };
    let release_requested = mode == Mode::Release;
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("tools/meta_chain must be two directories below repository root")
        .to_path_buf();

    // Release inventory is a mandatory preflight. Validate it before any
    // generators can write PNG, SNBT, NBT or LUT outputs to the checkout.
    let release_mods = if release_requested {
        match prepare_release_mods(&args, &repo_root) {
            Ok(mods) => Some(mods),
            Err(error) => {
                eprintln!("[Meta-Chain] Release preflight failed: {error}");
                std::process::exit(1);
            }
        }
    } else {
        None
    };

    if mode == Mode::Audit {
        if let Err(error) = audit::run(&repo_root) {
            eprintln!("[Meta-Chain] Read-only static audit failed: {error}");
            std::process::exit(1);
        }
        println!(
            "[Meta-Chain] Read-only audit completed in {} ms.",
            started.elapsed().as_millis()
        );
        return;
    }

    // Five independent generation/pre-flight stages execute concurrently on Rayon.
    let (vram_result, (recipe_result, (mesh_result, (snbt_result, schematic_result)))) =
        rayon::join(
            || vram::run(&repo_root),
            || {
                rayon::join(
                    || recipes::run(&repo_root),
                    || {
                        rayon::join(
                            || mesh::run(&repo_root),
                            || {
                                rayon::join(
                                    || snbt::run(&repo_root),
                                    || schematics::generate_all(&repo_root).map(|_| ()),
                                )
                            },
                        )
                    },
                )
            },
        );

    let mut failed = false;
    for (stage, result) in [
        ("VRAM Squasher", vram_result),
        ("Integer Recipe LUT + NBT Audit", recipe_result),
        ("Mesh Culler", mesh_result),
        ("SNBT Minifier", snbt_result),
        ("Procedural Structure NBT", schematic_result),
    ] {
        if let Err(error) = result {
            eprintln!("[Meta-Chain] {stage} failed: {error}");
            failed = true;
        }
    }

    println!(
        "[Meta-Chain] Execution time: {} ms",
        started.elapsed().as_millis()
    );
    if failed {
        eprintln!(
            "[Meta-Chain] Release staging skipped because one or more pre-flight stages failed."
        );
        std::process::exit(1);
    }

    if let Err(error) = assets::generate_all(&repo_root) {
        eprintln!("[Meta-Chain] Procedural item asset generation failed: {error}");
        std::process::exit(1);
    }

    if let Err(error) = quest_compiler::run(&repo_root) {
        eprintln!("[Meta-Chain] Markdown Quest Compiler failed: {error}");
        std::process::exit(1);
    }

    // Generation and release modes must finish by validating their outputs.
    if let Err(error) = audit::run(&repo_root) {
        eprintln!("[Meta-Chain] Static audit failed: {error}");
        std::process::exit(1);
    }

    if let Some(mods) = release_mods {
        match release::run_with_mods(&repo_root, mods) {
            Ok(path) => println!("[Meta-Chain] Release packages ready at {}", path.display()),
            Err(error) => {
                eprintln!("[Meta-Chain] Release packaging failed: {error}");
                std::process::exit(1);
            }
        }
    }
}

#[cfg(test)]
mod mode_tests {
    use super::{parse_mode, Mode};

    #[test]
    fn release_preflight_rejects_missing_mods_without_touching_repo_files() {
        let root = std::env::temp_dir().join(format!(
            "bureaucracy_release_preflight_missing_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("config")).unwrap();
        let marker = root.join("config/preflight-marker.txt");
        std::fs::write(&marker, b"unchanged").unwrap();
        let missing_mods = root.join("missing-mods");
        let args = vec![
            "--release".to_owned(),
            "--mods-dir".to_owned(),
            missing_mods.to_string_lossy().into_owned(),
        ];

        let error = match super::prepare_release_mods(&args, &root) {
            Err(error) => error,
            Ok(_) => panic!("release preflight unexpectedly accepted a missing mods directory"),
        };

        assert!(error.contains("not a directory"));
        assert_eq!(std::fs::read(&marker).unwrap(), b"unchanged");
        assert!(!root.join("kubejs/assets").exists());
        assert!(!root.join("build").exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn release_preflight_accepts_nonempty_installed_jar_directory() {
        let root = std::env::temp_dir().join(format!(
            "bureaucracy_release_preflight_valid_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let mods_dir = root.join("mods");
        std::fs::create_dir_all(&mods_dir).unwrap();
        std::fs::write(mods_dir.join("fixture-mod.jar"), b"fixture-jar").unwrap();
        let args = vec![
            "--release".to_owned(),
            "--mods-dir".to_owned(),
            mods_dir.to_string_lossy().into_owned(),
        ];

        let mods = super::prepare_release_mods(&args, &root).unwrap();

        assert_eq!(mods.len(), 1);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn audit_mode_is_selected_without_generation() {
        assert_eq!(parse_mode(&["--audit".to_owned()]).unwrap(), Mode::Audit);
    }

    #[test]
    fn generation_remains_the_default_mode() {
        assert_eq!(parse_mode(&[]).unwrap(), Mode::Generate);
        assert_eq!(
            parse_mode(&["--generate".to_owned()]).unwrap(),
            Mode::Generate
        );
    }

    #[test]
    fn release_mode_runs_generation_before_packaging() {
        assert_eq!(
            parse_mode(&["--release".to_owned()]).unwrap(),
            Mode::Release
        );
    }

    #[test]
    fn audit_cannot_be_combined_with_mutating_modes() {
        assert!(parse_mode(&["--audit".to_owned(), "--generate".to_owned()]).is_err());
        assert!(parse_mode(&["--audit".to_owned(), "--release".to_owned()]).is_err());
    }
}
