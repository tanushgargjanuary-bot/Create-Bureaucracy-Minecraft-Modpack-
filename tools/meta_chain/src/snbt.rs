use rayon::prelude::*;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

type ToolResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// Compact whitespace and remove // comments outside quoted SNBT strings.
/// A single separator is retained between adjacent bare tokens to avoid
/// accidentally merging values such as "1b 2b" into "1b2b".
pub fn minify_snbt(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut output = String::with_capacity(source.len());
    let mut index = 0usize;
    let mut quoted = false;
    let mut escaped = false;
    let mut previous_output: Option<char> = None;

    while index < chars.len() {
        let current = chars[index];

        if quoted {
            output.push(current);
            previous_output = Some(current);
            if escaped {
                escaped = false;
            } else if current == '\\' {
                escaped = true;
            } else if current == '"' {
                quoted = false;
            }
            index += 1;
            continue;
        }

        if current == '"' {
            quoted = true;
            output.push(current);
            previous_output = Some(current);
            index += 1;
            continue;
        }

        if current == '/' && chars.get(index + 1) == Some(&'/') {
            while index < chars.len() && chars[index] != '\n' && chars[index] != '\r' {
                index += 1;
            }
            continue;
        }

        if current.is_whitespace() {
            let previous = previous_output;
            let mut next_index = index + 1;
            while next_index < chars.len() && chars[next_index].is_whitespace() {
                next_index += 1;
            }
            let next = chars.get(next_index).copied();
            if previous.map(is_bare_token_char).unwrap_or(false)
                && next.map(is_bare_token_char).unwrap_or(false)
            {
                output.push(' ');
                previous_output = Some(' ');
            }
            index = next_index;
            continue;
        }

        output.push(current);
        previous_output = Some(current);
        index += 1;
    }

    output.trim().to_owned()
}

fn is_bare_token_char(value: char) -> bool {
    value.is_ascii_alphanumeric() || matches!(value, '_' | '+' | '-' | '.')
}

fn collect_snbt(root: &Path) -> ToolResult<Vec<PathBuf>> {
    let mut files = Vec::new();
    if !root.exists() {
        return Ok(files);
    }
    for entry in WalkDir::new(root) {
        let entry = entry?;
        if entry.file_type().is_file()
            && entry
                .path()
                .extension()
                .and_then(|extension| extension.to_str())
                .map(|extension| extension.eq_ignore_ascii_case("snbt"))
                .unwrap_or(false)
        {
            files.push(entry.into_path());
        }
    }
    files.sort();
    Ok(files)
}

fn minify_file(source_path: &Path, source_root: &Path, output_root: &Path) -> ToolResult<usize> {
    let source = fs::read_to_string(source_path)?;
    let compact = minify_snbt(&source);
    let relative = source_path.strip_prefix(source_root)?;
    let output_path = output_root.join(relative);
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, compact.as_bytes())?;
    Ok(source.len().saturating_sub(compact.len()))
}

pub fn run(repo_root: &Path) -> ToolResult<()> {
    let source_root = repo_root.join("config/ftbquests/quests");
    let output_root = repo_root.join("build/meta_chain/snbt_minified");
    let files = collect_snbt(&source_root)?;

    // Repository hygiene: keep source FTB Quests SNBT files untouched. Write a
    // path-preserving compact mirror for inspection and deliberate promotion.
    let results: Vec<ToolResult<usize>> = files
        .par_iter()
        .map(|path| minify_file(path, &source_root, &output_root))
        .collect();

    let mut bytes_saved = 0usize;
    for result in results {
        bytes_saved += result?;
    }
    println!(
        "[SNBT Minifier] Processed {} file(s) into build/meta_chain/snbt_minified; compacted {} source byte(s). Source quest files were not overwritten.",
        files.len(), bytes_saved
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::minify_snbt;

    #[test]
    fn strips_outer_whitespace_and_comments() {
        let source = "  { // remove me\n a: 1b, b: 2b // tail\n }  ";
        assert_eq!(minify_snbt(source), "{a:1b,b:2b}");
    }

    #[test]
    fn preserves_comment_markers_inside_quoted_strings() {
        let source = r#"{title:"https://example.test/a//b",value:1b}"#;
        assert_eq!(minify_snbt(source), source);
    }

    #[test]
    fn preserves_necessary_bare_token_separators() {
        assert_eq!(minify_snbt("{x:1b 2b}"), "{x:1b 2b}");
    }

    #[test]
    fn handles_escaped_quotes() {
        let source = r#"{text:"a\"//b",x:1b}// outside"#;
        assert_eq!(minify_snbt(source), r#"{text:"a\"//b",x:1b}"#);
    }
}
