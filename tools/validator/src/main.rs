use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Default)]
struct Stats {
    snbt_files: usize,
    js_files: usize,
    ids: usize,
    errors: usize,
    vram_warnings: usize,
}

fn report_error(stats: &mut Stats, path: &Path, message: impl AsRef<str>) {
    eprintln!("ERROR [{}]: {}", path.display(), message.as_ref());
    stats.errors += 1;
}

fn collect_files(root: &Path, extension: &str, output: &mut Vec<PathBuf>, stats: &mut Stats) {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(err) => {
            report_error(stats, root, format!("cannot read directory: {err}"));
            return;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                report_error(stats, root, format!("cannot read directory entry: {err}"));
                continue;
            }
        };
        let path = entry.path();
        let kind = match entry.file_type() {
            Ok(kind) => kind,
            Err(err) => {
                report_error(stats, &path, format!("cannot inspect entry: {err}"));
                continue;
            }
        };
        if kind.is_dir() {
            collect_files(&path, extension, output, stats);
        } else if kind.is_file()
            && path.extension().and_then(|value| value.to_str()) == Some(extension)
        {
            output.push(path);
        }
    }
}

fn skip_whitespace(bytes: &[u8], mut index: usize) -> usize {
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    index
}

fn read_string(bytes: &[u8], start: usize) -> Option<(String, usize)> {
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut index = start + 1;
    let mut value = String::new();
    while index < bytes.len() {
        match bytes[index] {
            b'\\' if index + 1 < bytes.len() => {
                value.push(bytes[index + 1] as char);
                index += 2;
            }
            b'"' => return Some((value, index + 1)),
            byte => {
                value.push(byte as char);
                index += 1;
            }
        }
    }
    None
}

fn key_at(bytes: &[u8], index: usize, key: &[u8]) -> bool {
    if index + key.len() > bytes.len() || &bytes[index..index + key.len()] != key {
        return false;
    }
    let before_ok =
        index == 0 || !(bytes[index - 1].is_ascii_alphanumeric() || bytes[index - 1] == b'_');
    let after = index + key.len();
    let after_ok =
        after == bytes.len() || !(bytes[after].is_ascii_alphanumeric() || bytes[after] == b'_');
    before_ok && after_ok
}

#[derive(Clone, Copy)]
enum JavaScriptMode {
    Code,
    SingleQuoted,
    DoubleQuoted,
    TemplateRaw,
    TemplateExpression(usize),
    LineComment,
    BlockComment,
}

/// Replace JavaScript strings, template raw text, and comments with spaces,
/// retaining newlines and leaving executable template interpolations visible.
fn mask_javascript_non_code(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut masked = bytes.to_vec();
    let mut modes = vec![JavaScriptMode::Code];
    let mut index = 0;

    while index < bytes.len() {
        let mode = *modes.last().unwrap_or(&JavaScriptMode::Code);
        match mode {
            JavaScriptMode::LineComment => {
                if bytes[index] == b'\n' {
                    modes.pop();
                } else if bytes[index] != b'\r' {
                    masked[index] = b' ';
                }
                index += 1;
            }
            JavaScriptMode::BlockComment => {
                if bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/') {
                    masked[index] = b' ';
                    masked[index + 1] = b' ';
                    modes.pop();
                    index += 2;
                } else {
                    if bytes[index] != b'\n' && bytes[index] != b'\r' {
                        masked[index] = b' ';
                    }
                    index += 1;
                }
            }
            JavaScriptMode::SingleQuoted | JavaScriptMode::DoubleQuoted => {
                let delimiter = if matches!(mode, JavaScriptMode::SingleQuoted) {
                    b'\''
                } else {
                    b'"'
                };
                if bytes[index] == b'\\' {
                    masked[index] = b' ';
                    index += 1;
                    if index < bytes.len() {
                        if bytes[index] != b'\n' && bytes[index] != b'\r' {
                            masked[index] = b' ';
                        }
                        index += 1;
                    }
                } else if bytes[index] == delimiter {
                    masked[index] = b' ';
                    modes.pop();
                    index += 1;
                } else {
                    if bytes[index] != b'\n' && bytes[index] != b'\r' {
                        masked[index] = b' ';
                    }
                    index += 1;
                }
            }
            JavaScriptMode::TemplateRaw => {
                if bytes[index] == b'\\' {
                    masked[index] = b' ';
                    index += 1;
                    if index < bytes.len() {
                        if bytes[index] != b'\n' && bytes[index] != b'\r' {
                            masked[index] = b' ';
                        }
                        index += 1;
                    }
                } else if bytes[index] == 0x60 {
                    masked[index] = b' ';
                    modes.pop();
                    index += 1;
                } else if bytes[index] == b'
    stats.snbt_files += 1;
    let bytes = content.as_bytes();

    // Bracket validation ignores all characters inside quoted string literals.
    let mut stack: Vec<(u8, usize)> = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'"' {
            if let Some((_, next)) = read_string(bytes, index) {
                index = next;
                continue;
            }
            report_error(
                stats,
                path,
                format!("unterminated string literal near byte {index}"),
            );
            break;
        }
        match bytes[index] {
            b'{' | b'[' => stack.push((bytes[index], index)),
            b'}' | b']' => {
                let expected = if bytes[index] == b'}' { b'{' } else { b'[' };
                match stack.pop() {
                    Some((open, _)) if open == expected => {}
                    Some((open, at)) => report_error(
                        stats,
                        path,
                        format!(
                            "mismatched bracket at byte {index}; opener '{}' at byte {at}",
                            open as char
                        ),
                    ),
                    None => report_error(
                        stats,
                        path,
                        format!(
                            "unmatched closing bracket '{}' at byte {index}",
                            bytes[index] as char
                        ),
                    ),
                }
            }
            _ => {}
        }
        index += 1;
    }
    for (open, at) in stack {
        report_error(
            stats,
            path,
            format!("unclosed bracket '{}' at byte {at}", open as char),
        );
    }

    // FTB Quests also uses id for nested registry items. Ignore namespaced
    // values such as create:wrench; validate structural object IDs only.
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'"' {
            if let Some((_, next)) = read_string(bytes, index) {
                index = next;
            } else {
                break;
            }
            continue;
        }

        if key_at(bytes, index, b"id") {
            let colon = skip_whitespace(bytes, index + 2);
            if bytes.get(colon) == Some(&b':') {
                let value_start = skip_whitespace(bytes, colon + 1);
                if let Some((value, next)) = read_string(bytes, value_start) {
                    if !value.contains(':') {
                        if value.len() != 16
                            || !value
                                .bytes()
                                .all(|byte| byte.is_ascii_digit() || (b'A'..=b'F').contains(&byte))
                        {
                            report_error(
                                stats, path,
                                format!("invalid object ID '{value}': expected exactly 16 uppercase hexadecimal characters"),
                            );
                        } else if let Some(first_path) = ids.get(&value) {
                            report_error(
                                stats,
                                path,
                                format!("duplicate ID '{value}' (first seen in {first_path})"),
                            );
                        } else {
                            ids.insert(value, path.display().to_string());
                            stats.ids += 1;
                        }
                    }
                    index = next;
                    continue;
                }
            }
        }

        if key_at(bytes, index, b"dependencies") {
            let colon = skip_whitespace(bytes, index + b"dependencies".len());
            if bytes.get(colon) == Some(&b':') {
                let array_start = skip_whitespace(bytes, colon + 1);
                if bytes.get(array_start) == Some(&b'[') {
                    let mut cursor = array_start + 1;
                    while cursor < bytes.len() && bytes[cursor] != b']' {
                        if bytes[cursor] == b'"' {
                            if let Some((dependency, next)) = read_string(bytes, cursor) {
                                dependencies.push((dependency, path.display().to_string()));
                                cursor = next;
                                continue;
                            }
                            break;
                        }
                        cursor += 1;
                    }
                }
            }
        }
        index += 1;
    }
}

fn scan_large_assets(root: &Path, stats: &mut Stats) {
    if !root.exists() {
        return;
    }
    let mut png_files = Vec::new();
    collect_files(root, "png", &mut png_files, stats);
    for path in png_files {
        match fs::metadata(&path) {
            Ok(metadata) if metadata.len() > 65_536 => {
                println!(
                    "[VRAM WARNING] {} is {} bytes (> 65536-byte / 64 KiB threshold)",
                    path.display(),
                    metadata.len()
                );
                stats.vram_warnings += 1;
            }
            Ok(_) => {}
            Err(err) => report_error(stats, &path, format!("cannot inspect asset size: {err}")),
        }
    }
}

fn validate_create_config(path: &Path, stats: &mut Stats) {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            report_error(
                stats,
                path,
                format!("cannot read Create server config: {err}"),
            );
            return;
        }
    };
    let mut in_contraptions = false;
    let mut found_limit = false;
    for raw_line in content.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_contraptions = line == "[kinetics.contraptions]";
            continue;
        }
        if in_contraptions {
            if let Some((key, value)) = line.split_once('=') {
                if key.trim() == "maxBlocksMoved" {
                    found_limit = true;
                    match value.trim().parse::<u64>() {
                        Ok(limit) if limit <= 256 => {}
                        Ok(limit) => report_error(
                            stats,
                            path,
                            format!("maxBlocksMoved is {limit}; required maximum is 256"),
                        ),
                        Err(_) => report_error(
                            stats,
                            path,
                            "maxBlocksMoved must be a non-negative integer",
                        ),
                    }
                }
            }
        }
    }
    if !found_limit {
        report_error(
            stats,
            path,
            "missing maxBlocksMoved under [kinetics.contraptions]",
        );
    }
}

fn validate_dependencies(
    ids: &HashMap<String, String>,
    dependencies: &[(String, String)],
    stats: &mut Stats,
) {
    for (dependency, source) in dependencies {
        if !ids.contains_key(dependency) {
            report_error(
                stats,
                Path::new(source),
                format!("dependency '{dependency}' does not match any collected object ID"),
            );
        }
    }
}

fn main() {
    let root = env::current_dir().unwrap_or_else(|err| {
        eprintln!("ERROR: cannot determine working directory: {err}");
        std::process::exit(1);
    });
    let mut stats = Stats::default();
    let mut snbt_files = Vec::new();
    let mut js_files = Vec::new();
    collect_files(
        &root.join("config/ftbquests/quests"),
        "snbt",
        &mut snbt_files,
        &mut stats,
    );
    collect_files(&root.join("kubejs"), "js", &mut js_files, &mut stats);
    scan_large_assets(&root.join("kubejs/assets"), &mut stats);
    validate_create_config(&root.join("config/create-server.toml"), &mut stats);

    let mut ids: HashMap<String, String> = HashMap::new();
    let mut dependencies: Vec<(String, String)> = Vec::new();
    for path in snbt_files {
        match fs::read_to_string(&path) {
            Ok(content) => validate_snbt(&path, &content, &mut ids, &mut dependencies, &mut stats),
            Err(err) => report_error(&mut stats, &path, format!("cannot read file: {err}")),
        }
    }

    validate_dependencies(&ids, &dependencies, &mut stats);

    let server_scripts = root.join("kubejs/server_scripts");
    let mut has_server_todo = false;
    for path in js_files {
        stats.js_files += 1;
        match fs::read_to_string(&path) {
            Ok(content) => {
                if validate_javascript_file(&path, &content, &server_scripts, &mut stats) {
                    has_server_todo = true;
                }
            }
            Err(err) => report_error(&mut stats, &path, format!("cannot read file: {err}")),
        }
    }

    if !has_server_todo {
        report_error(
            &mut stats,
            &server_scripts,
            "no server_scripts file contains the // TODO: AI_RESUME marker",
        );
    }

    println!(
        "Bureaucracy Validator: {} SNBT files, {} JavaScript files, {} object IDs checked, {} VRAM warning(s)",
        stats.snbt_files, stats.js_files, stats.ids, stats.vram_warnings
    );
    if stats.errors == 0 {
        println!("PASS: repository validation clean");
        std::process::exit(0);
    }
    eprintln!("FAIL: {} validation error(s)", stats.errors);
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

    fn fixture_path(label: &str, extension: &str) -> PathBuf {
        let id = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "bureaucracy-validator-{label}-{}-{id}.{extension}",
            std::process::id()
        ))
    }

    #[test]
    fn snbt_brackets_inside_quoted_strings_are_ignored() {
        let path = Path::new("quoted.snbt");
        let source =
            r#"{id: "0123456789ABCDEF", title: "brackets ] } [ { are text", dependencies: []}"#;
        let mut ids = HashMap::new();
        let mut dependencies = Vec::new();
        let mut stats = Stats::default();

        validate_snbt(path, source, &mut ids, &mut dependencies, &mut stats);

        assert_eq!(stats.errors, 0);
        assert_eq!(stats.ids, 1);
    }

    #[test]
    fn malformed_mismatched_snbt_brackets_are_reported() {
        let mut ids = HashMap::new();
        let mut dependencies = Vec::new();
        let mut stats = Stats::default();

        validate_snbt(
            Path::new("mismatched.snbt"),
            r#"{id: "0123456789ABCDEF", tasks: [}}"#,
            &mut ids,
            &mut dependencies,
            &mut stats,
        );

        assert!(stats.errors > 0);
    }

    #[test]
    fn unmatched_snbt_closing_bracket_is_reported() {
        let mut ids = HashMap::new();
        let mut dependencies = Vec::new();
        let mut stats = Stats::default();

        validate_snbt(
            Path::new("extra-close.snbt"),
            r#"{id: "0123456789ABCDEF", tasks: []}}"#,
            &mut ids,
            &mut dependencies,
            &mut stats,
        );

        assert!(stats.errors > 0);
    }

    #[test]
    fn javascript_tick_hooks_in_comments_and_strings_are_ignored() {
        let source = r#"
            // ServerEvents.tick(() => {});
            /* LevelEvents.tick(() => {}); TickEvents */
            const quoted = "PlayerEvents.tick(() => {})";
            const templateText = `PathNavigation MoveControl TickEvents`;
        "#;
        let mut stats = Stats::default();
        let has_todo = validate_javascript_file(
            Path::new("kubejs/server_scripts/documentation.js"),
            source,
            Path::new("kubejs/server_scripts"),
            &mut stats,
        );

        assert_eq!(stats.errors, 0);
        assert!(!has_todo);
    }

    #[test]
    fn javascript_tick_hook_is_caught_after_whitespace_normalization() {
        let source = "ServerEvents \n    . tick(() => {}); // TODO: AI_RESUME";
        let mut stats = Stats::default();
        let has_todo = validate_javascript_file(
            Path::new("kubejs/server_scripts/renamed_gameplay.js"),
            source,
            Path::new("kubejs/server_scripts"),
            &mut stats,
        );

        assert_eq!(stats.errors, 1);
        assert!(has_todo);
    }

    #[test]
    fn javascript_tick_hook_inside_template_interpolation_is_detected() {
        let template = 0x60 as char;
        let source = format!(
            "const report = {template}$\\{{ServerEvents.tick(() => {{}})}}{template}; // TODO: AI_RESUME"
        );
        let mut stats = Stats::default();
        let has_todo = validate_javascript_file(
            Path::new("kubejs/server_scripts/template_hook.js"),
            &source,
            Path::new("kubejs/server_scripts"),
            &mut stats,
        );

        assert_eq!(stats.errors, 1);
        assert!(has_todo);
    }

    #[test]
    fn entity_sweeper_filename_is_rejected_even_without_tick_hook() {
        let mut stats = Stats::default();
        validate_javascript_file(
            Path::new("kubejs/server_scripts/entity_sweeper.js"),
            "console.log('not a real sweeper'); // TODO: AI_RESUME",
            Path::new("kubejs/server_scripts"),
            &mut stats,
        );

        assert_eq!(stats.errors, 1);
    }

    #[test]
    fn malformed_unterminated_snbt_string_is_reported() {
        let mut ids = HashMap::new();
        let mut dependencies = Vec::new();
        let mut stats = Stats::default();

        validate_snbt(
            Path::new("broken.snbt"),
            r#"{"title":"unterminated}"#,
            &mut ids,
            &mut dependencies,
            &mut stats,
        );

        assert!(stats.errors > 0);
    }

    #[test]
    fn duplicate_structural_ids_are_reported_across_files() {
        let mut ids = HashMap::new();
        let mut dependencies = Vec::new();
        let mut stats = Stats::default();
        let source = r#"{id: "0123456789ABCDEF"}"#;

        validate_snbt(
            Path::new("first.snbt"),
            source,
            &mut ids,
            &mut dependencies,
            &mut stats,
        );
        validate_snbt(
            Path::new("second.snbt"),
            source,
            &mut ids,
            &mut dependencies,
            &mut stats,
        );

        assert_eq!(stats.errors, 1);
    }

    #[test]
    fn unresolved_snbt_dependencies_are_reported() {
        let ids = HashMap::new();
        let dependencies = vec![("FFFFFFFFFFFFFFFF".to_owned(), "chapter.snbt".to_owned())];
        let mut stats = Stats::default();

        validate_dependencies(&ids, &dependencies, &mut stats);

        assert_eq!(stats.errors, 1);
    }

    #[test]
    fn create_block_limit_accepts_256_and_rejects_257() {
        let path = fixture_path("create-limit", "toml");
        let mut stats = Stats::default();

        fs::write(&path, "[kinetics.contraptions]\nmaxBlocksMoved = 256\n").unwrap();
        validate_create_config(&path, &mut stats);
        assert_eq!(stats.errors, 0);

        fs::write(&path, "[kinetics.contraptions]\nmaxBlocksMoved = 257\n").unwrap();
        validate_create_config(&path, &mut stats);
        assert_eq!(stats.errors, 1);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn oversized_png_assets_emit_a_vram_warning() {
        let root = fixture_path("asset-root", "dir");
        fs::create_dir_all(&root).unwrap();
        let image = root.join("oversized.png");
        fs::write(&image, vec![0u8; 65_537]).unwrap();
        let mut stats = Stats::default();

        scan_large_assets(&root, &mut stats);

        assert_eq!(stats.vram_warnings, 1);
        assert_eq!(stats.errors, 0);
        fs::remove_dir_all(root).unwrap();
    }
}
 && bytes.get(index + 1) == Some(&b'{') {
                    masked[index] = b' ';
                    masked[index + 1] = b' ';
                    modes.push(JavaScriptMode::TemplateExpression(1));
                    index += 2;
                } else {
                    if bytes[index] != b'\n' && bytes[index] != b'\r' {
                        masked[index] = b' ';
                    }
                    index += 1;
                }
            }
            JavaScriptMode::Code | JavaScriptMode::TemplateExpression(_) => {
                if bytes[index] == b'\'' {
                    masked[index] = b' ';
                    modes.push(JavaScriptMode::SingleQuoted);
                    index += 1;
                    continue;
                }
                if bytes[index] == b'"' {
                    masked[index] = b' ';
                    modes.push(JavaScriptMode::DoubleQuoted);
                    index += 1;
                    continue;
                }
                if bytes[index] == 0x60 {
                    masked[index] = b' ';
                    modes.push(JavaScriptMode::TemplateRaw);
                    index += 1;
                    continue;
                }
                if bytes[index] == b'/' && bytes.get(index + 1) == Some(&b'/') {
                    masked[index] = b' ';
                    masked[index + 1] = b' ';
                    modes.push(JavaScriptMode::LineComment);
                    index += 2;
                    continue;
                }
                if bytes[index] == b'/' && bytes.get(index + 1) == Some(&b'*') {
                    masked[index] = b' ';
                    masked[index + 1] = b' ';
                    modes.push(JavaScriptMode::BlockComment);
                    index += 2;
                    continue;
                }

                if let JavaScriptMode::TemplateExpression(depth) = mode {
                    if bytes[index] == b'{' {
                        if let Some(JavaScriptMode::TemplateExpression(current)) = modes.last_mut() {
                            *current = current.saturating_add(1);
                        }
                    } else if bytes[index] == b'}' {
                        if depth == 1 {
                            modes.pop();
                        } else if let Some(JavaScriptMode::TemplateExpression(current)) = modes.last_mut() {
                            *current -= 1;
                        }
                    }
                }
                index += 1;
            }
        }
    }

    String::from_utf8(masked).expect("JavaScript masking preserves UTF-8 bytes")
}

fn validate_javascript_file(
    path: &Path,
    content: &str,
    server_scripts: &Path,
    stats: &mut Stats,
) -> bool {
    if path.file_name().and_then(|name| name.to_str()) == Some("entity_sweeper.js") {
        report_error(
            stats,
            path,
            "global entity/item sweeper scripts are prohibited by _RULES.md",
        );
    }

    if path.file_name().and_then(|name| name.to_str()) != Some("00_syntax_reference.js") {
        let executable = mask_javascript_non_code(content);
        let compact = executable
            .chars()
            .filter(|character| !character.is_ascii_whitespace())
            .collect::<String>();

        for pattern in [
            "LevelEvents.tick",
            "PlayerEvents.tick",
            "ServerEvents.tick",
            "TickEvents",
        ] {
            if compact.contains(pattern) {
                report_error(
                    stats,
                    path,
                    format!("banned per-tick polling pattern '{pattern}' found"),
                );
            }
        }
        for pattern in [
            "PathNavigation",
            "PathfinderMob",
            "MoveControl",
            "navigation.moveTo",
        ] {
            if compact.contains(pattern) {
                report_error(
                    stats,
                    path,
                    format!("custom pathfinding NPC logic is prohibited ('{pattern}')"),
                );
            }
        }
    }

    path.starts_with(server_scripts) && content.contains("// TODO: AI_RESUME")
}

fn validate_snbt(
    path: &Path,
    content: &str,
    ids: &mut HashMap<String, String>,
    dependencies: &mut Vec<(String, String)>,
    stats: &mut Stats,
) {
    stats.snbt_files += 1;
    let bytes = content.as_bytes();

    // Bracket validation ignores all characters inside quoted string literals.
    let mut stack: Vec<(u8, usize)> = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'"' {
            if let Some((_, next)) = read_string(bytes, index) {
                index = next;
                continue;
            }
            report_error(
                stats,
                path,
                format!("unterminated string literal near byte {index}"),
            );
            break;
        }
        match bytes[index] {
            b'{' | b'[' => stack.push((bytes[index], index)),
            b'}' | b']' => {
                let expected = if bytes[index] == b'}' { b'{' } else { b'[' };
                match stack.pop() {
                    Some((open, _)) if open == expected => {}
                    Some((open, at)) => report_error(
                        stats,
                        path,
                        format!(
                            "mismatched bracket at byte {index}; opener '{}' at byte {at}",
                            open as char
                        ),
                    ),
                    None => report_error(
                        stats,
                        path,
                        format!(
                            "unmatched closing bracket '{}' at byte {index}",
                            bytes[index] as char
                        ),
                    ),
                }
            }
            _ => {}
        }
        index += 1;
    }
    for (open, at) in stack {
        report_error(
            stats,
            path,
            format!("unclosed bracket '{}' at byte {at}", open as char),
        );
    }

    // FTB Quests also uses id for nested registry items. Ignore namespaced
    // values such as create:wrench; validate structural object IDs only.
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'"' {
            if let Some((_, next)) = read_string(bytes, index) {
                index = next;
            } else {
                break;
            }
            continue;
        }

        if key_at(bytes, index, b"id") {
            let colon = skip_whitespace(bytes, index + 2);
            if bytes.get(colon) == Some(&b':') {
                let value_start = skip_whitespace(bytes, colon + 1);
                if let Some((value, next)) = read_string(bytes, value_start) {
                    if !value.contains(':') {
                        if value.len() != 16
                            || !value
                                .bytes()
                                .all(|byte| byte.is_ascii_digit() || (b'A'..=b'F').contains(&byte))
                        {
                            report_error(
                                stats, path,
                                format!("invalid object ID '{value}': expected exactly 16 uppercase hexadecimal characters"),
                            );
                        } else if let Some(first_path) = ids.get(&value) {
                            report_error(
                                stats,
                                path,
                                format!("duplicate ID '{value}' (first seen in {first_path})"),
                            );
                        } else {
                            ids.insert(value, path.display().to_string());
                            stats.ids += 1;
                        }
                    }
                    index = next;
                    continue;
                }
            }
        }

        if key_at(bytes, index, b"dependencies") {
            let colon = skip_whitespace(bytes, index + b"dependencies".len());
            if bytes.get(colon) == Some(&b':') {
                let array_start = skip_whitespace(bytes, colon + 1);
                if bytes.get(array_start) == Some(&b'[') {
                    let mut cursor = array_start + 1;
                    while cursor < bytes.len() && bytes[cursor] != b']' {
                        if bytes[cursor] == b'"' {
                            if let Some((dependency, next)) = read_string(bytes, cursor) {
                                dependencies.push((dependency, path.display().to_string()));
                                cursor = next;
                                continue;
                            }
                            break;
                        }
                        cursor += 1;
                    }
                }
            }
        }
        index += 1;
    }
}

fn scan_large_assets(root: &Path, stats: &mut Stats) {
    if !root.exists() {
        return;
    }
    let mut png_files = Vec::new();
    collect_files(root, "png", &mut png_files, stats);
    for path in png_files {
        match fs::metadata(&path) {
            Ok(metadata) if metadata.len() > 65_536 => {
                println!(
                    "[VRAM WARNING] {} is {} bytes (> 65536-byte / 64 KiB threshold)",
                    path.display(),
                    metadata.len()
                );
                stats.vram_warnings += 1;
            }
            Ok(_) => {}
            Err(err) => report_error(stats, &path, format!("cannot inspect asset size: {err}")),
        }
    }
}

fn validate_create_config(path: &Path, stats: &mut Stats) {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            report_error(
                stats,
                path,
                format!("cannot read Create server config: {err}"),
            );
            return;
        }
    };
    let mut in_contraptions = false;
    let mut found_limit = false;
    for raw_line in content.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_contraptions = line == "[kinetics.contraptions]";
            continue;
        }
        if in_contraptions {
            if let Some((key, value)) = line.split_once('=') {
                if key.trim() == "maxBlocksMoved" {
                    found_limit = true;
                    match value.trim().parse::<u64>() {
                        Ok(limit) if limit <= 256 => {}
                        Ok(limit) => report_error(
                            stats,
                            path,
                            format!("maxBlocksMoved is {limit}; required maximum is 256"),
                        ),
                        Err(_) => report_error(
                            stats,
                            path,
                            "maxBlocksMoved must be a non-negative integer",
                        ),
                    }
                }
            }
        }
    }
    if !found_limit {
        report_error(
            stats,
            path,
            "missing maxBlocksMoved under [kinetics.contraptions]",
        );
    }
}

fn validate_dependencies(
    ids: &HashMap<String, String>,
    dependencies: &[(String, String)],
    stats: &mut Stats,
) {
    for (dependency, source) in dependencies {
        if !ids.contains_key(dependency) {
            report_error(
                stats,
                Path::new(source),
                format!("dependency '{dependency}' does not match any collected object ID"),
            );
        }
    }
}

fn main() {
    let root = env::current_dir().unwrap_or_else(|err| {
        eprintln!("ERROR: cannot determine working directory: {err}");
        std::process::exit(1);
    });
    let mut stats = Stats::default();
    let mut snbt_files = Vec::new();
    let mut js_files = Vec::new();
    collect_files(
        &root.join("config/ftbquests/quests"),
        "snbt",
        &mut snbt_files,
        &mut stats,
    );
    collect_files(&root.join("kubejs"), "js", &mut js_files, &mut stats);
    scan_large_assets(&root.join("kubejs/assets"), &mut stats);
    validate_create_config(&root.join("config/create-server.toml"), &mut stats);

    let mut ids: HashMap<String, String> = HashMap::new();
    let mut dependencies: Vec<(String, String)> = Vec::new();
    for path in snbt_files {
        match fs::read_to_string(&path) {
            Ok(content) => validate_snbt(&path, &content, &mut ids, &mut dependencies, &mut stats),
            Err(err) => report_error(&mut stats, &path, format!("cannot read file: {err}")),
        }
    }

    validate_dependencies(&ids, &dependencies, &mut stats);

    let server_scripts = root.join("kubejs/server_scripts");
    let mut has_server_todo = false;
    for path in js_files {
        stats.js_files += 1;
        match fs::read_to_string(&path) {
            Ok(content) => {
                if path.file_name().and_then(|name| name.to_str()) == Some("entity_sweeper.js") {
                    report_error(
                        &mut stats,
                        &path,
                        "global entity/item sweeper scripts are prohibited by _RULES.md",
                    );
                }
                if path.file_name().and_then(|name| name.to_str()) != Some("00_syntax_reference.js")
                {
                    for pattern in [
                        "LevelEvents.tick",
                        "PlayerEvents.tick",
                        "ServerEvents.tick",
                        "TickEvents",
                    ] {
                        if content.contains(pattern) {
                            report_error(
                                &mut stats,
                                &path,
                                format!("banned per-tick polling pattern '{pattern}' found"),
                            );
                        }
                    }
                    for pattern in [
                        "PathNavigation",
                        "PathfinderMob",
                        "MoveControl",
                        "navigation.moveTo",
                    ] {
                        if content.contains(pattern) {
                            report_error(
                                &mut stats,
                                &path,
                                format!("custom pathfinding NPC logic is prohibited ('{pattern}')"),
                            );
                        }
                    }
                }
                if path.starts_with(&server_scripts) && content.contains("// TODO: AI_RESUME") {
                    has_server_todo = true;
                }
            }
            Err(err) => report_error(&mut stats, &path, format!("cannot read file: {err}")),
        }
    }

    if !has_server_todo {
        report_error(
            &mut stats,
            &server_scripts,
            "no server_scripts file contains the // TODO: AI_RESUME marker",
        );
    }

    println!(
        "Bureaucracy Validator: {} SNBT files, {} JavaScript files, {} object IDs checked, {} VRAM warning(s)",
        stats.snbt_files, stats.js_files, stats.ids, stats.vram_warnings
    );
    if stats.errors == 0 {
        println!("PASS: repository validation clean");
        std::process::exit(0);
    }
    eprintln!("FAIL: {} validation error(s)", stats.errors);
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

    fn fixture_path(label: &str, extension: &str) -> PathBuf {
        let id = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "bureaucracy-validator-{label}-{}-{id}.{extension}",
            std::process::id()
        ))
    }

    #[test]
    fn snbt_brackets_inside_quoted_strings_are_ignored() {
        let path = Path::new("quoted.snbt");
        let source =
            r#"{id: "0123456789ABCDEF", title: "brackets ] } [ { are text", dependencies: []}"#;
        let mut ids = HashMap::new();
        let mut dependencies = Vec::new();
        let mut stats = Stats::default();

        validate_snbt(path, source, &mut ids, &mut dependencies, &mut stats);

        assert_eq!(stats.errors, 0);
        assert_eq!(stats.ids, 1);
    }

    #[test]
    fn malformed_unterminated_snbt_string_is_reported() {
        let mut ids = HashMap::new();
        let mut dependencies = Vec::new();
        let mut stats = Stats::default();

        validate_snbt(
            Path::new("broken.snbt"),
            r#"{"title":"unterminated}"#,
            &mut ids,
            &mut dependencies,
            &mut stats,
        );

        assert!(stats.errors > 0);
    }

    #[test]
    fn duplicate_structural_ids_are_reported_across_files() {
        let mut ids = HashMap::new();
        let mut dependencies = Vec::new();
        let mut stats = Stats::default();
        let source = r#"{id: "0123456789ABCDEF"}"#;

        validate_snbt(
            Path::new("first.snbt"),
            source,
            &mut ids,
            &mut dependencies,
            &mut stats,
        );
        validate_snbt(
            Path::new("second.snbt"),
            source,
            &mut ids,
            &mut dependencies,
            &mut stats,
        );

        assert_eq!(stats.errors, 1);
    }

    #[test]
    fn unresolved_snbt_dependencies_are_reported() {
        let ids = HashMap::new();
        let dependencies = vec![("FFFFFFFFFFFFFFFF".to_owned(), "chapter.snbt".to_owned())];
        let mut stats = Stats::default();

        validate_dependencies(&ids, &dependencies, &mut stats);

        assert_eq!(stats.errors, 1);
    }

    #[test]
    fn create_block_limit_accepts_256_and_rejects_257() {
        let path = fixture_path("create-limit", "toml");
        let mut stats = Stats::default();

        fs::write(&path, "[kinetics.contraptions]\nmaxBlocksMoved = 256\n").unwrap();
        validate_create_config(&path, &mut stats);
        assert_eq!(stats.errors, 0);

        fs::write(&path, "[kinetics.contraptions]\nmaxBlocksMoved = 257\n").unwrap();
        validate_create_config(&path, &mut stats);
        assert_eq!(stats.errors, 1);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn oversized_png_assets_emit_a_vram_warning() {
        let root = fixture_path("asset-root", "dir");
        fs::create_dir_all(&root).unwrap();
        let image = root.join("oversized.png");
        fs::write(&image, vec![0u8; 65_537]).unwrap();
        let mut stats = Stats::default();

        scan_large_assets(&root, &mut stats);

        assert_eq!(stats.vram_warnings, 1);
        assert_eq!(stats.errors, 0);
        fs::remove_dir_all(root).unwrap();
    }
}
