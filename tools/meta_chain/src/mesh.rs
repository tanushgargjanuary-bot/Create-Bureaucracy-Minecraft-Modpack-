use serde_json::Value;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

type ToolResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

const DIRECTIONS: [&str; 6] = ["up", "down", "north", "south", "east", "west"];

fn number_at(value: &Value, index: usize) -> Option<f64> {
    value.as_array()?.get(index)?.as_f64()
}

fn interior_face(direction: &str, from: &Value, to: &Value) -> bool {
    let (axis, plane_value) = match direction {
        "down" => (1, number_at(from, 1)),
        "up" => (1, number_at(to, 1)),
        "north" => (2, number_at(from, 2)),
        "south" => (2, number_at(to, 2)),
        "west" => (0, number_at(from, 0)),
        "east" => (0, number_at(to, 0)),
        _ => return false,
    };

    match plane_value {
        Some(value) if (1.0..=15.0).contains(&value) => {}
        _ => return false,
    }

    // The two in-plane coordinate ranges must remain wholly within [1, 15].
    let other_axes: [usize; 2] = match axis {
        0 => [1, 2],
        1 => [0, 2],
        _ => [0, 1],
    };

    other_axes.iter().all(|&coordinate| {
        match (number_at(from, coordinate), number_at(to, coordinate)) {
            (Some(a), Some(b)) => a.min(b) >= 1.0 && a.max(b) <= 15.0,
            _ => false,
        }
    })
}

fn cull_model(path: &Path) -> ToolResult<usize> {
    let source = fs::read_to_string(path)?;
    let mut model: Value = serde_json::from_str(&source)?;
    let mut removed = 0usize;

    if let Some(elements) = model.get_mut("elements").and_then(Value::as_array_mut) {
        for element in elements {
            let from = element.get("from").cloned().unwrap_or(Value::Null);
            let to = element.get("to").cloned().unwrap_or(Value::Null);
            let Some(faces) = element.get_mut("faces").and_then(Value::as_object_mut) else {
                continue;
            };

            for direction in DIRECTIONS {
                let should_remove = faces
                    .get(direction)
                    .map(|face| {
                        let missing_texture = face.get("texture").is_none();
                        let missing_cullface = face.get("cullface").is_none();
                        (missing_texture || missing_cullface)
                            && interior_face(direction, &from, &to)
                    })
                    .unwrap_or(false);

                if should_remove {
                    faces.remove(direction);
                    removed += 1;
                }
            }
        }
    }

    fs::write(path, serde_json::to_vec(&model)?)?;
    Ok(removed)
}

fn collect_models(root: &Path, files: &mut Vec<PathBuf>) -> ToolResult<()> {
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
                .map(|ext| ext.eq_ignore_ascii_case("json"))
                .unwrap_or(false)
        {
            files.push(entry.into_path());
        }
    }
    Ok(())
}

pub fn run(repo_root: &Path) -> ToolResult<()> {
    let model_root = repo_root.join("kubejs/assets/bureaucracy/models/block");
    let mut files = Vec::new();
    collect_models(&model_root, &mut files)?;

    let mut total_removed = 0usize;
    for path in &files {
        total_removed += cull_model(path)?;
    }
    println!(
        "[Mesh Culler] Processed {} block model(s); removed {} interior face(s)",
        files.len(),
        total_removed
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{cull_model, interior_face};
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

    fn fixture_path(label: &str) -> PathBuf {
        let id = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "bureaucracy-mesh-{label}-{}-{id}.json",
            std::process::id()
        ))
    }

    #[test]
    fn all_six_interior_faces_are_eligible() {
        let from = json!([1, 1, 1]);
        let to = json!([15, 15, 15]);
        for direction in ["up", "down", "north", "south", "east", "west"] {
            assert!(interior_face(direction, &from, &to), "{direction}");
        }
    }

    #[test]
    fn faces_touching_outer_border_are_preserved() {
        let from = json!([0, 0, 0]);
        let to = json!([16, 16, 16]);
        assert!(!interior_face("up", &from, &to));
        assert!(!interior_face("down", &from, &to));
        assert!(!interior_face("north", &from, &to));
        assert!(!interior_face("south", &from, &to));
        assert!(!interior_face("east", &from, &to));
        assert!(!interior_face("west", &from, &to));
    }

    #[test]
    fn culler_removes_unconfigured_interior_faces_in_all_six_directions() {
        let path = fixture_path("six-faces");
        let model = json!({
            "elements": [{
                "from": [1, 1, 1],
                "to": [15, 15, 15],
                "faces": {
                    "up": {}, "down": {}, "north": {},
                    "south": {}, "east": {}, "west": {}
                }
            }]
        });
        fs::write(&path, serde_json::to_vec(&model).unwrap()).unwrap();

        assert_eq!(cull_model(&path).unwrap(), 6);
        let result: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(result["elements"][0]["faces"].as_object().unwrap().len(), 0);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn culler_preserves_fully_configured_interior_faces() {
        let path = fixture_path("configured");
        let model = json!({
            "elements": [{
                "from": [1, 1, 1],
                "to": [15, 15, 15],
                "faces": {
                    "up": {
                        "texture": "#all",
                        "cullface": "up",
                        "uv": [0, 0, 16, 16]
                    }
                }
            }]
        });
        fs::write(&path, serde_json::to_vec(&model).unwrap()).unwrap();

        assert_eq!(cull_model(&path).unwrap(), 0);
        let result: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(result["elements"][0]["faces"]["up"]["texture"], "#all");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn culler_preserves_unconfigured_faces_that_touch_the_outer_border() {
        let path = fixture_path("border");
        let model = json!({
            "elements": [{
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "faces": { "up": {} }
            }]
        });
        fs::write(&path, serde_json::to_vec(&model).unwrap()).unwrap();

        assert_eq!(cull_model(&path).unwrap(), 0);
        let result: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert!(result["elements"][0]["faces"]["up"].is_object());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn malformed_model_json_is_rejected_without_overwriting_the_source() {
        let path = fixture_path("malformed");
        let source = br#"{"elements":[{"from":[0,0,0],"faces":{"up":{}}}"#;
        fs::write(&path, source).unwrap();

        assert!(cull_model(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), source);
        fs::remove_file(path).unwrap();
    }

}
